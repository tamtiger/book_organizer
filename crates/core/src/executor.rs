//! Executor: applies a plan with a write-ahead journal, and can reconcile after a crash or undo.
//!
//! Every delete goes through a [`Recycler`] (the Windows Recycle Bin in production); nothing
//! here deletes permanently. The journal (`batches`/`ops`) is committed before the first file is
//! touched, and each operation is `in_progress` (committed) before the Recycler is called, so
//! after a crash [`recover`] can tell what happened by looking at the disk and the bin.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::control::ScanControl;
use crate::planner::{OpStatus, Plan};
use crate::scanner::{file_identity, long_path, mtime_nanos};
use crate::store::{Result, Store};

/// One item found in the Recycle Bin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BinEntry {
    pub original_path: String,
    pub size: u64,
    /// The stored data (`$R...` file).
    pub data_path: PathBuf,
    /// The metadata file (`$I...`), if the bin has one.
    pub info_path: Option<PathBuf>,
}

/// When an op's file may have entered the bin, in Unix seconds. `to` is `None` while the op has
/// not finished (a crash), so only the start bounds the lookup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BinWindow {
    pub from: u64,
    pub to: Option<u64>,
}

/// Slack either side of an op's recorded times: the shell stamps bin entries from a coarser clock.
pub const BIN_WINDOW_SLACK_SECS: u64 = 2;

impl BinWindow {
    pub fn contains(&self, deleted_unix_secs: u64) -> bool {
        deleted_unix_secs + BIN_WINDOW_SLACK_SECS >= self.from
            && self.to.is_none_or(|t| deleted_unix_secs <= t + BIN_WINDOW_SLACK_SECS)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestoreError {
    Occupied,
    NotInBin,
    Io(String),
}

/// Sends files to the Recycle Bin, finds them there and restores them. Implemented by
/// `recycle::WinRecycler`; tests use a fake.
pub trait Recycler {
    fn recycle(&self, path: &Path) -> io::Result<()>;
    /// Newest bin entry with this original path and size.
    fn locate(&self, original_path: &str, size: u64) -> Option<BinEntry>;
    /// Like [`Recycler::locate`], but only entries deleted inside `window`, so an entry with the
    /// same path and size that was deleted outside this operation is never mistaken for it.
    /// The default ignores the window; real recyclers override it.
    fn locate_in(&self, original_path: &str, size: u64, window: Option<BinWindow>) -> Option<BinEntry> {
        let _ = window;
        self.locate(original_path, size)
    }
    /// Move the entry back to `to`. Must never overwrite an existing file.
    fn restore(&self, entry: &BinEntry, to: &Path) -> std::result::Result<(), RestoreError>;
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ApplySummary {
    pub batch_id: i64,
    pub done: u64,
    pub skipped: u64,
    pub failed: u64,
    pub blocked: u64,
    pub cancelled: bool,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct RecoverSummary {
    pub done: u64,
    pub failed: u64,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct UndoSummary {
    pub restored: u64,
    pub skipped: u64,
}

pub(crate) fn unix_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub(crate) fn now_secs() -> String {
    unix_secs().to_string()
}

pub(crate) fn set_state(store: &Store, op_id: i64, state: &str, reason: Option<&str>) -> Result<()> {
    store.conn().execute(
        "UPDATE ops SET state = ?1, reason = ?2 WHERE id = ?3",
        rusqlite::params![state, reason, op_id],
    )?;
    Ok(())
}

pub(crate) struct OpRow {
    pub(crate) id: i64,
    pub(crate) path: String,
    pub(crate) dest: Option<String>,
    group_hash: Option<Vec<u8>>,
    pub(crate) pre_size: i64,
    pub(crate) pre_mtime: i64,
    started_at: Option<i64>,
    ended_at: Option<i64>,
}

impl OpRow {
    /// The time window in which this op's file was sent to the bin; `None` for ops journalled
    /// before windows were recorded.
    fn bin_window(&self) -> Option<BinWindow> {
        Some(BinWindow {
            from: u64::try_from(self.started_at?).ok()?,
            to: self.ended_at.and_then(|t| u64::try_from(t).ok()),
        })
    }
}

pub(crate) fn ops_in_state(store: &Store, batch: Option<i64>, kind: &str, states: &[&str]) -> Result<Vec<OpRow>> {
    let list = states.iter().map(|s| format!("'{s}'")).collect::<Vec<_>>().join(",");
    let mut stmt = store.conn().prepare(&format!(
        "SELECT id, path, group_hash, pre_size, pre_mtime, dest, started_at, ended_at FROM ops WHERE state IN ({list}) AND kind = ?2 AND (?1 IS NULL OR batch_id = ?1) ORDER BY batch_id, seq"
    ))?;
    let rows = stmt.query_map(rusqlite::params![batch, kind], |r| {
        Ok(OpRow {
            id: r.get(0)?,
            path: r.get(1)?,
            dest: r.get(5)?,
            group_hash: r.get(2)?,
            pre_size: r.get(3)?,
            pre_mtime: r.get(4)?,
            started_at: r.get(6)?,
            ended_at: r.get(7)?,
        })
    })?;
    Ok(rows.collect::<std::result::Result<_, _>>()?)
}

pub(crate) fn exists(path: &str) -> bool {
    fs::symlink_metadata(long_path(Path::new(path))).is_ok()
}

/// Decide the final state of an operation whose recycle call may have happened.
fn settle(store: &Store, op: &OpRow, rec: &dyn Recycler, call_failed: bool, window: Option<BinWindow>) -> Result<bool> {
    if exists(&op.path) {
        let reason = if call_failed { "recycle_failed" } else { "still_exists" };
        set_state(store, op.id, "failed", Some(reason))?;
        return Ok(false);
    }
    if rec.locate_in(&op.path, op.pre_size as u64, window).is_some() {
        set_state(store, op.id, "done", None)?;
        Ok(true)
    } else {
        // Gone from disk but not in the bin: possibly deleted permanently. Never report done.
        set_state(store, op.id, "failed", Some("not_recycled"))?;
        Ok(false)
    }
}

pub(crate) fn refresh_batch_status(store: &Store, batch: i64) -> Result<()> {
    settle_batch_status(store, batch, false)
}

/// When no op is left to run: `done`, `done_with_issues` (something done, something failed,
/// skipped or blocked) or `nothing_done` (nothing done and something not). Otherwise `cancelled`
/// if the user stopped the apply (`user_cancelled`), or `interrupted` for unfinished work left by
/// a crash.
pub(crate) fn settle_batch_status(store: &Store, batch: i64, user_cancelled: bool) -> Result<()> {
    let count = |cond: &str| -> Result<i64> {
        Ok(store.conn().query_row(
            &format!("SELECT COUNT(*) FROM ops WHERE batch_id = ?1 AND ({cond})"),
            [batch],
            |r| r.get(0),
        )?)
    };
    let status = if count("state IN ('pending','in_progress')")? > 0 {
        if user_cancelled { "cancelled" } else { "interrupted" }
    } else {
        // A verified copy whose source could not be recycled is work undo can still clean up.
        let work = count("state = 'done' OR (state = 'failed' AND reason = 'source_not_removed')")? > 0;
        match (work, count("state IN ('failed','skipped','blocked')")? > 0) {
            (true, true) => "done_with_issues",
            (false, true) => "nothing_done",
            _ => "done",
        }
    };
    store.conn().execute(
        "UPDATE batches SET status = ?1 WHERE id = ?2",
        rusqlite::params![status, batch],
    )?;
    Ok(())
}

/// The status of a batch (`None` when unknown).
pub(crate) fn batch_status(store: &Store, batch: i64) -> Result<Option<String>> {
    use rusqlite::OptionalExtension;
    Ok(store
        .conn()
        .query_row("SELECT status FROM batches WHERE id = ?1", [batch], |r| r.get(0))
        .optional()?)
}

/// After an undo of a batch that was `interrupted` or `cancelled`: ops that never ran will never
/// run, so they are recorded as skipped instead of staying `pending` for good.
pub(crate) fn skip_unrun_ops(store: &Store, batch: i64, status_before_undo: Option<&str>) -> Result<()> {
    if matches!(status_before_undo, Some("interrupted" | "cancelled")) {
        store.conn().execute(
            "UPDATE ops SET state = 'skipped', reason = 'not_run' WHERE batch_id = ?1 AND state = 'pending'",
            [batch],
        )?;
    }
    Ok(())
}

/// True when another file with the same full hash is still on disk, unchanged since the scan,
/// a plain local file, a *different physical file* (or a hardlink with link count >= 2), and not
/// itself going to be deleted by any batch. Fails closed: no group hash, no copy.
/// Each keeper is hashed in full at most once per apply (`checked` caches path -> matches).
fn has_surviving_copy(
    store: &Store,
    op: &OpRow,
    checked: &mut HashMap<String, bool>,
    ctl: &ScanControl,
) -> Result<bool> {
    let Some(hash) = &op.group_hash else { return Ok(false) };
    let Ok(victim) = file_identity(Path::new(&op.path)) else {
        return Ok(false);
    };
    let mut stmt = store.conn().prepare(
        "SELECT f.path, f.size, f.mtime FROM files f
         WHERE f.hash_full = ?1 AND f.path != ?2 AND f.status = 'ok' AND (f.flags & 3) = 0
           AND NOT EXISTS (SELECT 1 FROM ops o WHERE o.path = f.path
                           AND o.kind = 'delete' AND o.state IN ('pending', 'in_progress', 'done'))",
    )?;
    let rows = stmt.query_map(rusqlite::params![hash, op.path], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?))
    })?;
    for row in rows {
        let (path, size, mtime) = row?;
        let Ok(m) = fs::metadata(long_path(Path::new(&path))) else {
            continue;
        };
        if m.len() as i64 != size || mtime_nanos(&m) != mtime {
            continue;
        }
        let Ok(cand) = file_identity(Path::new(&path)) else {
            continue;
        };
        let same_file = cand.volume == victim.volume && cand.index == victim.index;
        if same_file && cand.links < 2 {
            continue;
        }
        // size+mtime can be forged by a tool that restores them: read the content (fail closed).
        let intact = match checked.get(&path) {
            Some(&v) => v,
            None => match crate::hasher::full_ctl(Path::new(&path), ctl) {
                Ok(h) => {
                    let v = h.as_slice() == hash.as_slice();
                    checked.insert(path.clone(), v);
                    v
                }
                // Cancelled in the middle of the hash: stop at once, delete nothing more.
                Err(e) if e.kind() == io::ErrorKind::Interrupted && ctl.is_cancelled() => return Ok(false),
                Err(_) => {
                    checked.insert(path.clone(), false);
                    false
                }
            },
        };
        if intact {
            return Ok(true);
        }
    }
    Ok(false)
}

pub fn apply(store: &mut Store, plan: &Plan, rec: &dyn Recycler, ctl: &ScanControl) -> Result<ApplySummary> {
    let mut sum = ApplySummary::default();
    let mut verified_keepers: HashMap<String, bool> = HashMap::new();
    // Write-ahead: the whole batch is committed before any file is touched.
    let batch_id =
        {
            let tx = store.conn().unchecked_transaction()?;
            tx.execute(
                "INSERT INTO batches (created_at, status) VALUES (?1, 'applying')",
                [now_secs()],
            )?;
            let batch_id = tx.last_insert_rowid();
            for (seq, op) in plan.ops.iter().enumerate() {
                let (state, reason) = match &op.status {
                    OpStatus::Planned => ("pending", None),
                    OpStatus::Blocked(r) => ("blocked", Some(r.code())),
                };
                tx.execute(
                "INSERT INTO ops (batch_id, seq, kind, path, group_hash, volume_id, pre_size, pre_mtime, state, reason)
                 VALUES (?1, ?2, 'delete', ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                rusqlite::params![
                    batch_id, seq as i64, op.path, op.group_hash, op.volume_id, op.pre_size, op.pre_mtime, state, reason
                ],
            )?;
                if state == "blocked" {
                    sum.blocked += 1;
                }
            }
            tx.commit()?;
            batch_id
        };
    sum.batch_id = batch_id;

    for op in ops_in_state(store, Some(batch_id), "delete", &["pending"])? {
        if !ctl.checkpoint() {
            sum.cancelled = true;
            break;
        }
        match fs::metadata(long_path(Path::new(&op.path))) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                set_state(store, op.id, "skipped", Some("missing"))?;
                sum.skipped += 1;
                continue;
            }
            Err(_) => {
                set_state(store, op.id, "failed", Some("unreadable"))?;
                sum.failed += 1;
                continue;
            }
            Ok(m) if m.len() as i64 != op.pre_size || mtime_nanos(&m) != op.pre_mtime => {
                set_state(store, op.id, "skipped", Some("changed"))?;
                sum.skipped += 1;
                continue;
            }
            Ok(_) => {}
        }
        if !has_surviving_copy(store, &op, &mut verified_keepers, ctl)? {
            if ctl.is_cancelled() {
                // Cancelled while the keeper was being hashed: this op stays pending.
                sum.cancelled = true;
                break;
            }
            // Another copy vanished or changed since planning: this file may now be the last one.
            set_state(store, op.id, "skipped", Some("no_surviving_copy"))?;
            sum.skipped += 1;
            continue;
        }
        let started = unix_secs();
        store.conn().execute(
            "UPDATE ops SET state = 'in_progress', reason = NULL, started_at = ?1 WHERE id = ?2",
            rusqlite::params![started as i64, op.id],
        )?;
        let call_failed = rec.recycle(Path::new(&op.path)).is_err();
        let ended = unix_secs();
        store.conn().execute(
            "UPDATE ops SET ended_at = ?1 WHERE id = ?2",
            rusqlite::params![ended as i64, op.id],
        )?;
        let window = Some(BinWindow {
            from: started,
            to: Some(ended),
        });
        if settle(store, &op, rec, call_failed, window)? {
            sum.done += 1;
        } else {
            sum.failed += 1;
        }
    }
    settle_batch_status(store, batch_id, sum.cancelled)?;
    Ok(sum)
}

/// Reconcile operations left `in_progress` by a crash. Never deletes anything; safe to repeat.
pub fn recover(store: &mut Store, rec: &dyn Recycler) -> Result<RecoverSummary> {
    let mut sum = RecoverSummary::default();
    (sum.done, sum.failed) = crate::mover::recover_moves(store)?;
    for op in ops_in_state(store, None, "delete", &["in_progress"])? {
        if exists(&op.path) {
            set_state(store, op.id, "failed", Some("interrupted"))?;
            sum.failed += 1;
        } else if rec.locate_in(&op.path, op.pre_size as u64, op.bin_window()).is_some() {
            set_state(store, op.id, "done", None)?;
            sum.done += 1;
        } else {
            set_state(store, op.id, "failed", Some("unverified"))?;
            sum.failed += 1;
        }
    }
    let batches: Vec<i64> = {
        let mut st = store
            .conn()
            .prepare("SELECT id FROM batches WHERE status IN ('applying','interrupted')")?;
        let rows = st.query_map([], |r| r.get(0))?;
        rows.collect::<std::result::Result<_, _>>()?
    };
    for b in batches {
        refresh_batch_status(store, b)?;
    }
    Ok(sum)
}

/// Restore what a batch moved to the bin. Never overwrites; items that cannot be restored are
/// recorded as `undo_skipped` with a reason and can be retried.
pub fn undo(store: &mut Store, batch_id: i64, rec: &dyn Recycler) -> Result<UndoSummary> {
    undo_ctl(store, batch_id, rec, &ScanControl::new())
}

/// Like [`undo`], but stops between files when `ctl` is cancelled. Files already restored stay
/// restored and the batch is left `partially_undone`, so a second undo continues where it stopped.
pub fn undo_ctl(store: &mut Store, batch_id: i64, rec: &dyn Recycler, ctl: &ScanControl) -> Result<UndoSummary> {
    let before = batch_status(store, batch_id)?;
    if before.as_deref() == Some("nothing_done") {
        return Ok(UndoSummary::default()); // nothing was done, so nothing can be restored
    }
    let is_move: i64 = store.conn().query_row(
        "SELECT COUNT(*) FROM ops WHERE batch_id = ?1 AND kind = 'move'",
        [batch_id],
        |r| r.get(0),
    )?;
    if is_move > 0 {
        return crate::mover::undo_moves_ctl(store, batch_id, rec, &crate::mover::MoveOptions::default(), ctl);
    }
    let mut sum = UndoSummary::default();
    let mut cancelled = false;
    for op in ops_in_state(store, Some(batch_id), "delete", &["done", "undo_skipped"])? {
        if !ctl.checkpoint() {
            cancelled = true;
            break;
        }
        let path = Path::new(&op.path);
        let skip = |reason: &str| set_state(store, op.id, "undo_skipped", Some(reason));
        if exists(&op.path) {
            skip("occupied")?;
            sum.skipped += 1;
            continue;
        }
        let Some(entry) = rec.locate_in(&op.path, op.pre_size as u64, op.bin_window()) else {
            skip("not_in_bin")?;
            sum.skipped += 1;
            continue;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(long_path(parent));
        }
        match rec.restore(&entry, path) {
            Ok(()) => {
                set_state(store, op.id, "undone", None)?;
                sum.restored += 1;
            }
            Err(e) => {
                skip(match e {
                    RestoreError::Occupied => "occupied",
                    RestoreError::NotInBin => "not_in_bin",
                    RestoreError::Io(_) => "restore_failed",
                })?;
                sum.skipped += 1;
            }
        }
    }
    if cancelled && sum.restored == 0 {
        // Stopped before any file came back: the batch is exactly as it was.
        return Ok(sum);
    }
    skip_unrun_ops(store, batch_id, before.as_deref())?;
    let left: i64 = store.conn().query_row(
        "SELECT COUNT(*) FROM ops WHERE batch_id = ?1 AND state IN ('done','undo_skipped')",
        [batch_id],
        |r| r.get(0),
    )?;
    let undone: i64 = store.conn().query_row(
        "SELECT COUNT(*) FROM ops WHERE batch_id = ?1 AND state = 'undone'",
        [batch_id],
        |r| r.get(0),
    )?;
    // Nothing was ever done (an interrupted or cancelled batch) and nothing came back: not "undone".
    let status = match (left, undone) {
        (0, 0) => "nothing_done",
        (0, _) => "undone",
        _ => "partially_undone",
    };
    store.conn().execute(
        "UPDATE batches SET status = ?1 WHERE id = ?2",
        rusqlite::params![status, batch_id],
    )?;
    Ok(sum)
}
