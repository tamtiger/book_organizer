//! Moving files with a write-ahead journal (docs/05, docs/06).
//!
//! Safety rules, in order of importance:
//! 1. Never overwrite: a destination that exists is never replaced (a numbered suffix is chosen
//!    at planning time and the destination is checked again right before the move).
//! 2. Same volume: one atomic rename (`MoveFileExW` without `REPLACE_EXISTING`).
//! 3. Different volumes: copy to `<dest>.bo-part`, flush, compare the full BLAKE3 hash with the
//!    source, rename into place, and only then send the source to the Recycle Bin.
//! 4. The journal is committed before the first file is touched; each op is `in_progress`
//!    (committed) before its file is touched, so [`recover_moves`] can settle it from the disk.
//! 5. Undo moves files back under the same rules and never overwrites either.

use std::collections::HashSet;
use std::fs;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf};

use unicode_normalization::UnicodeNormalization;
use windows_sys::Win32::Storage::FileSystem::MoveFileExW;

use crate::control::ScanControl;
use crate::executor::{
    ApplySummary, Recycler, UndoSummary, exists, now_secs, ops_in_state, refresh_batch_status, set_state,
};
use crate::hasher;
use crate::scanner::{ctime_nanos, file_identity, hex_id, long_path, mtime_nanos, plain_path};
use crate::store::{Result, Store};

/// Longest full path we create. Explorer and many tools still fail beyond this.
pub const MAX_PATH_CHARS: usize = 259;
const MAX_COMPONENT_CHARS: usize = 255;
const TEMP_SUFFIX: &str = ".bo-part";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveRequest {
    pub file_id: i64,
    /// Absolute destination path, including the file name.
    pub to: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveBlock {
    UnknownFile,
    SourceMissing,
    NotRegular,
    BadPath,
    BadName,
    PathTooLong,
    SameLocation,
    Conflict,
}

impl MoveBlock {
    pub fn code(self) -> &'static str {
        match self {
            MoveBlock::UnknownFile => "unknown_file",
            MoveBlock::SourceMissing => "source_missing",
            MoveBlock::NotRegular => "not_regular",
            MoveBlock::BadPath => "bad_path",
            MoveBlock::BadName => "bad_name",
            MoveBlock::PathTooLong => "path_too_long",
            MoveBlock::SameLocation => "same_location",
            MoveBlock::Conflict => "conflict",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MoveStatus {
    Planned,
    Blocked(MoveBlock),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveOp {
    pub file_id: i64,
    pub from: String,
    /// Final destination (after conflict suffixes); equals the request when untouched.
    pub to: String,
    pub pre_size: i64,
    pub pre_mtime: i64,
    pub status: MoveStatus,
    /// A numbered suffix was added because the name was taken.
    pub renamed: bool,
    pub cross_volume: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MovePlan {
    pub ops: Vec<MoveOp>,
}

impl MovePlan {
    pub fn executable(&self) -> impl Iterator<Item = &MoveOp> {
        self.ops.iter().filter(|o| o.status == MoveStatus::Planned)
    }
}

#[derive(Debug, Clone, Default)]
pub struct MoveOptions {
    /// Always copy + verify instead of renaming (tests exercise the cross-volume path with it).
    pub force_copy: bool,
    /// Registers files that land outside every known root under this folder.
    pub dest_root: Option<PathBuf>,
}

// ------------------------------------------------------------------ names

const RESERVED: &[&str] = &[
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8", "com9", "lpt1", "lpt2",
    "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

/// Whether `name` is a legal single Windows path component (file or folder name).
pub fn valid_component(name: &str) -> bool {
    if name.is_empty() || name.chars().count() > MAX_COMPONENT_CHARS || name.ends_with('.') || name.ends_with(' ') {
        return false;
    }
    if name.chars().any(|c| c.is_control() || "<>:\"/\\|?*".contains(c)) {
        return false;
    }
    let stem = name.split('.').next().unwrap_or("").trim_end().to_lowercase();
    !RESERVED.contains(&stem.as_str())
}

/// Turns arbitrary text (a topic name) into a safe folder name; never empty.
pub fn sanitize_component(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_control() || "<>:\"/\\|?*".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    let mut s = cleaned.trim().trim_end_matches(['.', ' ']).to_string();
    if s.is_empty() {
        s = "_".into();
    }
    if RESERVED.contains(&s.split('.').next().unwrap_or("").trim_end().to_lowercase().as_str()) {
        s.insert(0, '_');
    }
    s.chars().take(MAX_COMPONENT_CHARS).collect()
}

fn check_destination(to: &str) -> std::result::Result<(), MoveBlock> {
    let p = Path::new(to);
    if !p.is_absolute() || to.starts_with(r"\\?\") {
        return Err(MoveBlock::BadPath);
    }
    let mut comps = Vec::new();
    for c in p.components() {
        match c {
            Component::Prefix(_) | Component::RootDir => {}
            Component::Normal(n) => comps.push(n.to_string_lossy().into_owned()),
            _ => return Err(MoveBlock::BadPath),
        }
    }
    if comps.is_empty() {
        return Err(MoveBlock::BadPath);
    }
    if comps.iter().any(|c| !valid_component(c)) {
        return Err(MoveBlock::BadName);
    }
    if to.chars().count() > MAX_PATH_CHARS {
        return Err(MoveBlock::PathTooLong);
    }
    Ok(())
}

fn with_suffix(to: &str, n: u32) -> String {
    let p = Path::new(to);
    let stem = p
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let ext = p
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    let name = format!("{stem} ({n}){ext}");
    p.with_file_name(name).to_string_lossy().into_owned()
}

fn key(path: &str) -> String {
    path.to_lowercase()
}

fn dest_volume(to: &str) -> Option<u32> {
    let mut dir = Path::new(to).parent();
    while let Some(d) = dir {
        if let Ok(id) = file_identity(d) {
            return Some(id.volume);
        }
        dir = d.parent();
    }
    None
}

// ------------------------------------------------------------------ planning

struct SourceRow {
    path: String,
    size: i64,
    mtime: i64,
    flags: i64,
    status: String,
}

/// Builds the plan for `reqs`: validates names, resolves conflicts (numbered suffix, never an
/// existing file, case-insensitive across the batch) and decides rename vs copy.
pub fn plan_moves(store: &Store, reqs: &[MoveRequest], opts: &MoveOptions) -> Result<MovePlan> {
    let mut plan = MovePlan::default();
    let mut taken: HashSet<String> = HashSet::new();
    let mut seen_files: HashSet<i64> = HashSet::new();
    for r in reqs {
        // `\\?\` long paths do not accept `/`, so normalize once, here.
        let r = &MoveRequest {
            file_id: r.file_id,
            to: r.to.replace('/', "\\"),
        };
        let row: Option<SourceRow> = store
            .conn()
            .query_row(
                "SELECT path, size, mtime, flags, status FROM files WHERE id = ?1",
                [r.file_id],
                |x| {
                    Ok(SourceRow {
                        path: x.get(0)?,
                        size: x.get(1)?,
                        mtime: x.get(2)?,
                        flags: x.get(3)?,
                        status: x.get(4)?,
                    })
                },
            )
            .ok();
        let blocked = |from: &str, size, mtime, b| MoveOp {
            file_id: r.file_id,
            from: from.to_string(),
            to: r.to.clone(),
            pre_size: size,
            pre_mtime: mtime,
            status: MoveStatus::Blocked(b),
            renamed: false,
            cross_volume: false,
        };
        let Some(src) = row else {
            plan.ops.push(blocked("", 0, 0, MoveBlock::UnknownFile));
            continue;
        };
        let b = |bl| blocked(&src.path, src.size, src.mtime, bl);
        if !seen_files.insert(r.file_id) {
            plan.ops.push(b(MoveBlock::Conflict));
            continue;
        }
        if src.status != "ok" || !exists(&src.path) {
            plan.ops.push(b(MoveBlock::SourceMissing));
            continue;
        }
        if src.flags & 3 != 0 {
            plan.ops.push(b(MoveBlock::NotRegular));
            continue;
        }
        if let Err(e) = check_destination(&r.to) {
            plan.ops.push(b(e));
            continue;
        }
        if r.to == src.path {
            plan.ops.push(b(MoveBlock::SameLocation));
            continue;
        }
        let src_id = file_identity(Path::new(&src.path)).ok();
        let occupied = |cand: &str| -> bool {
            if taken.contains(&key(cand)) {
                return true;
            }
            if !exists(cand) {
                return false;
            }
            // The destination is the source itself under another spelling (case-only rename).
            let same = match (&src_id, file_identity(Path::new(cand)).ok()) {
                (Some(a), Some(c)) => a.volume == c.volume && a.index == c.index,
                _ => false,
            };
            !same
        };
        let mut to = r.to.clone();
        let mut renamed = false;
        let mut n = 1;
        while occupied(&to) {
            n += 1;
            to = with_suffix(&r.to, n);
            renamed = true;
            if n > 999 || check_destination(&to).is_err() {
                break;
            }
        }
        if occupied(&to) || check_destination(&to).is_err() {
            plan.ops.push(b(if to.chars().count() > MAX_PATH_CHARS {
                MoveBlock::PathTooLong
            } else {
                MoveBlock::Conflict
            }));
            continue;
        }
        taken.insert(key(&to));
        let cross = opts.force_copy
            || match (&src_id, dest_volume(&to)) {
                (Some(a), Some(v)) => a.volume != v,
                _ => true,
            };
        plan.ops.push(MoveOp {
            file_id: r.file_id,
            from: src.path.clone(),
            to,
            pre_size: src.size,
            pre_mtime: src.mtime,
            status: MoveStatus::Planned,
            renamed,
            cross_volume: cross,
        });
    }
    Ok(plan)
}

// ------------------------------------------------------------------ the move itself

fn wide(p: &Path) -> Vec<u16> {
    long_path(p)
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

/// Atomic rename that fails instead of replacing an existing destination.
fn rename_no_replace(from: &Path, to: &Path) -> io::Result<()> {
    let (f, t) = (wide(from), wide(to));
    // SAFETY: both buffers are NUL-terminated UTF-16 that outlive the call.
    if unsafe { MoveFileExW(f.as_ptr(), t.as_ptr(), 0) } == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (file_identity(a), file_identity(b)) {
        (Ok(x), Ok(y)) => x.volume == y.volume && x.index == y.index,
        _ => false,
    }
}

fn temp_path(to: &str) -> PathBuf {
    PathBuf::from(format!("{to}{TEMP_SUFFIX}"))
}

/// Moves `from` to `to`. `Err` carries a short reason code; on any error the source is intact and
/// no partial destination is left behind.
fn move_file(from: &str, to: &str, force_copy: bool, rec: &dyn Recycler) -> std::result::Result<(), &'static str> {
    let (src, dst) = (Path::new(from), Path::new(to));
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(long_path(parent)).map_err(|_| "mkdir_failed")?;
    }
    let case_only = exists(to) && same_file(src, dst);
    if exists(to) && !case_only {
        return Err("dest_exists");
    }
    let cross = !case_only
        && (force_copy
            || dest_volume(to)
                .zip(file_identity(src).ok())
                .is_none_or(|(v, s)| v != s.volume));
    if !cross {
        let r = if case_only {
            fs::rename(long_path(src), long_path(dst))
        } else {
            rename_no_replace(src, dst)
        };
        return r.map_err(|e| match e.raw_os_error() {
            Some(80) | Some(183) => "dest_exists",
            Some(5) | Some(32) | Some(33) => "in_use",
            _ => "rename_failed",
        });
    }
    copy_verify_recycle(src, dst, to, rec)
}

fn copy_verify_recycle(src: &Path, dst: &Path, to: &str, rec: &dyn Recycler) -> std::result::Result<(), &'static str> {
    let tmp = temp_path(to);
    let cleanup = |e: &'static str| {
        let _ = fs::remove_file(long_path(&tmp));
        e
    };
    let _ = fs::remove_file(long_path(&tmp)); // stale temp from an earlier crash: ours by name
    fs::copy(long_path(src), long_path(&tmp)).map_err(|e| {
        cleanup(if e.raw_os_error() == Some(112) {
            "disk_full"
        } else {
            "copy_failed"
        })
    })?;
    fs::OpenOptions::new()
        .write(true)
        .open(long_path(&tmp))
        .and_then(|f| f.sync_all())
        .map_err(|_| cleanup("copy_failed"))?;
    let (a, b) = (hasher::full(src), hasher::full(&tmp));
    match (a, b) {
        (Ok(x), Ok(y)) if x == y => {}
        (Ok(_), Ok(_)) => return Err(cleanup("verify_failed")),
        _ => return Err(cleanup("verify_failed")),
    }
    if let Ok(m) = fs::metadata(long_path(src)).and_then(|m| m.modified()) {
        let _ = fs::File::options()
            .write(true)
            .open(long_path(&tmp))
            .and_then(|f| f.set_modified(m));
    }
    rename_no_replace(&tmp, dst).map_err(|e| {
        cleanup(if matches!(e.raw_os_error(), Some(80) | Some(183)) {
            "dest_exists"
        } else {
            "rename_failed"
        })
    })?;
    // The copy is verified and in place; only now does the source go to the Recycle Bin.
    rec.recycle(src).map_err(|_| "source_not_removed")?;
    Ok(())
}

// ------------------------------------------------------------------ database bookkeeping

/// Points the `files` row of the moved file at its new location (keeps hashes, metadata and
/// assignments, which hang off the row id).
fn relocate(store: &Store, from: &str, to: &str, dest_root: Option<&Path>) -> Result<()> {
    let conn = store.conn();
    let Ok(id) = conn.query_row::<i64, _, _>("SELECT id FROM files WHERE path = ?1", [from], |r| r.get(0)) else {
        return Ok(());
    };
    let Ok(meta) = fs::metadata(long_path(Path::new(to))) else {
        return Ok(());
    };
    let ident = file_identity(Path::new(to)).ok();
    let (vol, fid) = ident.as_ref().map(|i| hex_id(i.volume, i.index)).unzip();
    let root_id: Option<i64> = {
        let mut st = conn.prepare("SELECT id, path FROM roots")?;
        let rows = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
        let tl = to.to_lowercase();
        rows.filter_map(|x| x.ok())
            .filter(|(_, p)| {
                let pl = p.trim_end_matches(['\\', '/']).to_lowercase();
                tl.starts_with(&pl) && tl[pl.len()..].starts_with(['\\', '/'])
            })
            .max_by_key(|(_, p)| p.len())
            .map(|(i, _)| i)
    };
    let root_id = match root_id {
        Some(r) => Some(r),
        None => {
            let base = dest_root
                .map(|p| plain_path(&p.to_string_lossy()))
                .or_else(|| Path::new(to).parent().map(|p| p.to_string_lossy().into_owned()));
            match base {
                Some(b) => Some(conn.query_row(
                    "INSERT INTO roots (path, volume_id) VALUES (?1, ?2)
                     ON CONFLICT(path) DO UPDATE SET volume_id = excluded.volume_id RETURNING id",
                    rusqlite::params![b, vol],
                    |r| r.get(0),
                )?),
                None => None,
            }
        }
    };
    let name = Path::new(to)
        .file_name()
        .map(|n| n.to_string_lossy().nfc().collect::<String>())
        .unwrap_or_default();
    let ext = Path::new(to)
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    // A stale row for the destination path (a file that used to be there) must not collide.
    conn.execute(
        "DELETE FROM files WHERE path = ?1 AND id != ?2 AND root_id = COALESCE(?3, root_id)",
        rusqlite::params![to, id, root_id],
    )?;
    conn.execute(
        "UPDATE files SET path = ?1, name_nfc = ?2, ext = ?3, root_id = COALESCE(?4, root_id), size = ?5, mtime = ?6,
                ctime = ?7, volume_id = COALESCE(?8, volume_id), file_id = COALESCE(?9, file_id) WHERE id = ?10",
        rusqlite::params![
            to,
            name,
            ext,
            root_id,
            meta.len() as i64,
            mtime_nanos(&meta),
            ctime_nanos(&meta),
            vol,
            fid,
            id
        ],
    )?;
    Ok(())
}

// ------------------------------------------------------------------ apply / recover / undo

pub fn apply_moves(
    store: &mut Store,
    plan: &MovePlan,
    rec: &dyn Recycler,
    ctl: &ScanControl,
    opts: &MoveOptions,
) -> Result<ApplySummary> {
    let mut sum = ApplySummary::default();
    let batch_id = {
        let tx = store.conn().unchecked_transaction()?;
        tx.execute(
            "INSERT INTO batches (created_at, status) VALUES (?1, 'applying')",
            [now_secs()],
        )?;
        let batch_id = tx.last_insert_rowid();
        for (seq, op) in plan.ops.iter().enumerate() {
            let (state, reason) = match &op.status {
                MoveStatus::Planned => ("pending", None),
                MoveStatus::Blocked(b) => ("blocked", Some(b.code())),
            };
            tx.execute(
                "INSERT INTO ops (batch_id, seq, kind, path, dest, pre_size, pre_mtime, state, reason)
                 VALUES (?1, ?2, 'move', ?3, ?4, ?5, ?6, ?7, ?8)",
                rusqlite::params![
                    batch_id,
                    seq as i64,
                    op.from,
                    op.to,
                    op.pre_size,
                    op.pre_mtime,
                    state,
                    reason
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
    for op in ops_in_state(store, Some(batch_id), "move", &["pending"])? {
        if !ctl.checkpoint() {
            sum.cancelled = true;
            break;
        }
        let to = op.dest.clone().unwrap_or_default();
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
        if exists(&to) && !same_file(Path::new(&op.path), Path::new(&to)) {
            set_state(store, op.id, "skipped", Some("dest_exists"))?;
            sum.skipped += 1;
            continue;
        }
        set_state(store, op.id, "in_progress", None)?;
        match move_file(&op.path, &to, opts.force_copy, rec) {
            Ok(()) => {
                set_state(store, op.id, "done", None)?;
                relocate(store, &op.path, &to, opts.dest_root.as_deref())?;
                sum.done += 1;
            }
            Err("source_not_removed") => {
                // Copy verified and in place but the source could not be recycled: both exist.
                set_state(store, op.id, "failed", Some("source_not_removed"))?;
                sum.failed += 1;
            }
            Err(reason) => {
                set_state(store, op.id, "failed", Some(reason))?;
                sum.failed += 1;
            }
        }
    }
    refresh_batch_status(store, batch_id)?;
    Ok(sum)
}

/// Settles moves left `in_progress` by a crash from what is on disk. Never deletes user data;
/// only removes our own `.bo-part` temp file.
pub fn recover_moves(store: &mut Store) -> Result<()> {
    for op in ops_in_state(store, None, "move", &["in_progress"])? {
        let to = op.dest.clone().unwrap_or_default();
        let _ = fs::remove_file(long_path(&temp_path(&to)));
        let (src, dst) = (exists(&op.path), exists(&to));
        let size_ok = fs::metadata(long_path(Path::new(&to)))
            .map(|m| m.len() as i64 == op.pre_size)
            .unwrap_or(false);
        match (src, dst) {
            (false, true) if size_ok => {
                set_state(store, op.id, "done", None)?;
                relocate(store, &op.path, &to, None)?;
            }
            (true, false) => set_state(store, op.id, "failed", Some("interrupted"))?,
            (true, true) if same_file(Path::new(&op.path), Path::new(&to)) => {
                set_state(store, op.id, "failed", Some("interrupted"))?
            }
            (true, true) => set_state(store, op.id, "failed", Some("both_exist"))?,
            _ => set_state(store, op.id, "failed", Some("unverified"))?,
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
    Ok(())
}

/// Moves a batch's files back. Skips (with a reason, retryable) anything whose destination was
/// changed or removed, or whose original path is occupied again.
pub fn undo_moves(store: &mut Store, batch_id: i64, rec: &dyn Recycler, opts: &MoveOptions) -> Result<UndoSummary> {
    let mut sum = UndoSummary::default();
    for op in ops_in_state(store, Some(batch_id), "move", &["done", "undo_skipped"])? {
        let to = op.dest.clone().unwrap_or_default();
        let skip = |reason: &str| set_state(store, op.id, "undo_skipped", Some(reason));
        let Ok(m) = fs::metadata(long_path(Path::new(&to))) else {
            skip("missing")?;
            sum.skipped += 1;
            continue;
        };
        if m.len() as i64 != op.pre_size || mtime_nanos(&m) != op.pre_mtime {
            skip("changed")?;
            sum.skipped += 1;
            continue;
        }
        if exists(&op.path) && !same_file(Path::new(&op.path), Path::new(&to)) {
            skip("occupied")?;
            sum.skipped += 1;
            continue;
        }
        match move_file(&to, &op.path, opts.force_copy, rec) {
            Ok(()) => {
                set_state(store, op.id, "undone", None)?;
                relocate(store, &to, &op.path, None)?;
                sum.restored += 1;
            }
            Err(_) => {
                skip("restore_failed")?;
                sum.skipped += 1;
            }
        }
    }
    let left: i64 = store.conn().query_row(
        "SELECT COUNT(*) FROM ops WHERE batch_id = ?1 AND state IN ('done','undo_skipped')",
        [batch_id],
        |r| r.get(0),
    )?;
    store.conn().execute(
        "UPDATE batches SET status = ?1 WHERE id = ?2",
        rusqlite::params![if left == 0 { "undone" } else { "partially_undone" }, batch_id],
    )?;
    Ok(sum)
}
