//! Moving files with a write-ahead journal (docs/05, docs/06).
//!
//! Safety rules, in order of importance:
//! 1. Never overwrite: a destination that exists is never replaced (a numbered suffix is chosen
//!    at planning time and the destination is checked again right before the move).
//! 2. Same volume: one atomic rename (`MoveFileExW` without `REPLACE_EXISTING`).
//! 3. Different volumes: copy to `<dest>.bo-<op>.part`, flush, compare the full BLAKE3 hash with the
//!    source, rename into place, and only then send the source to the Recycle Bin.
//! 4. The journal is committed before the first file is touched; each op is `in_progress`
//!    (committed) before its file is touched, so [`recover_moves`] can settle it from the disk.
//! 5. Undo moves files back under the same rules and never overwrites either.

use std::collections::HashSet;
use std::fs;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf};

use rusqlite::OptionalExtension;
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
const TEMP_SUFFIX: &str = ".part";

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
    /// Let a destination be the source of another op in the batch (renames): ops are ordered and
    /// swaps go through a temporary name.
    pub allow_chain: bool,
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

/// Validates `to` and returns it rebuilt from its components (single `\` separators, no `.`),
/// so what is checked is exactly what is used. Only drive and UNC prefixes are accepted.
fn check_destination(to: &str) -> std::result::Result<String, MoveBlock> {
    use std::path::Prefix;
    let p = Path::new(to);
    if !p.is_absolute() {
        return Err(MoveBlock::BadPath);
    }
    let mut out = String::new();
    let mut names = 0;
    for c in p.components() {
        match c {
            Component::Prefix(pf) => match pf.kind() {
                Prefix::Disk(_) | Prefix::UNC(..) => out.push_str(&pf.as_os_str().to_string_lossy()),
                _ => return Err(MoveBlock::BadPath),
            },
            Component::RootDir => out.push('\\'),
            Component::Normal(n) => {
                let n = n.to_string_lossy();
                if !valid_component(&n) {
                    return Err(MoveBlock::BadName);
                }
                if !out.ends_with('\\') {
                    out.push('\\');
                }
                out.push_str(&n);
                names += 1;
            }
            _ => return Err(MoveBlock::BadPath),
        }
    }
    if names == 0 || !p.has_root() {
        return Err(MoveBlock::BadPath);
    }
    if out.chars().count() > MAX_PATH_CHARS {
        return Err(MoveBlock::PathTooLong);
    }
    Ok(out)
}

/// Trailing separators removed and `/` turned into `\`; for folders compared or stored as roots.
pub fn normalize_dir(p: &str) -> String {
    p.trim().replace('/', "\\").trim_end_matches('\\').to_string()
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
    if !opts.allow_chain {
        return plan_once(store, reqs, opts, &HashSet::new());
    }
    // Renames may target a name that another file in the same batch is about to vacate (chains,
    // swaps). Treat the sources of the ops that really get planned as free, until that is stable.
    let mut free: HashSet<String> = HashSet::new();
    for r in reqs {
        if let Ok(p) =
            store
                .conn()
                .query_row::<String, _, _>("SELECT path FROM files WHERE id = ?1", [r.file_id], |x| x.get(0))
        {
            free.insert(key(&p));
        }
    }
    let mut plan = plan_once(store, reqs, opts, &free)?;
    for _ in 0..6 {
        let next: HashSet<String> = plan.executable().map(|o| key(&o.from)).collect();
        if next == free {
            break;
        }
        free = next;
        plan = plan_once(store, reqs, opts, &free)?;
    }
    Ok(order_chain(plan))
}

/// Orders ops so that a file moves only after the one occupying its destination has moved away;
/// a cycle (A and B swapping names) is broken by parking one file under a temporary name.
fn order_chain(plan: MovePlan) -> MovePlan {
    let (planned, rest): (Vec<MoveOp>, Vec<MoveOp>) =
        plan.ops.into_iter().partition(|o| o.status == MoveStatus::Planned);
    let by_source: std::collections::HashMap<String, usize> =
        planned.iter().enumerate().map(|(i, o)| (key(&o.from), i)).collect();
    let dep: Vec<Option<usize>> = planned
        .iter()
        .enumerate()
        .map(|(i, o)| by_source.get(&key(&o.to)).copied().filter(|j| *j != i))
        .collect();
    let mut state = vec![0u8; planned.len()];
    let mut out: Vec<MoveOp> = Vec::with_capacity(planned.len() + 2);
    let mut counter = 0;
    fn visit(
        i: usize,
        planned: &[MoveOp],
        dep: &[Option<usize>],
        state: &mut [u8],
        out: &mut Vec<MoveOp>,
        deferred: &mut Vec<MoveOp>,
        counter: &mut u32,
    ) {
        state[i] = 1;
        let mut broken = false;
        if let Some(j) = dep[i] {
            if state[j] == 1 {
                // Cycle: park this file under a temporary name now, finish it afterwards.
                *counter += 1;
                let o = &planned[i];
                let dir = Path::new(&o.from)
                    .parent()
                    .map(|d| d.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let mut tmp = format!("{dir}\\.bo-swap-{}-{}.tmp", o.file_id, counter);
                while exists(&tmp) {
                    *counter += 1;
                    tmp = format!("{dir}\\.bo-swap-{}-{}.tmp", o.file_id, counter);
                }
                out.push(MoveOp {
                    to: tmp.clone(),
                    renamed: false,
                    ..o.clone()
                });
                deferred.push(MoveOp { from: tmp, ..o.clone() });
                broken = true;
            } else if state[j] == 0 {
                visit(j, planned, dep, state, out, deferred, counter);
            }
        }
        if !broken {
            out.push(planned[i].clone());
        }
        state[i] = 2;
    }
    for i in 0..planned.len() {
        if state[i] == 0 {
            let mut deferred = Vec::new();
            visit(i, &planned, &dep, &mut state, &mut out, &mut deferred, &mut counter);
            out.extend(deferred);
        }
    }
    out.extend(rest);
    MovePlan { ops: out }
}

fn plan_once(store: &Store, reqs: &[MoveRequest], opts: &MoveOptions, free: &HashSet<String>) -> Result<MovePlan> {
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
            .optional()?;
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
        let r = &match check_destination(&r.to) {
            Ok(norm) => MoveRequest {
                file_id: r.file_id,
                to: norm,
            },
            Err(e) => {
                plan.ops.push(b(e));
                continue;
            }
        };
        if r.to == src.path {
            plan.ops.push(b(MoveBlock::SameLocation));
            continue;
        }
        let src_id = file_identity(Path::new(&src.path)).ok();
        let occupied = |cand: &str| -> bool {
            if taken.contains(&key(cand)) {
                return true;
            }
            // Another file of this batch is moving away from that name (rename chains and swaps).
            if free.contains(&key(cand)) && key(cand) != key(&src.path) {
                return false;
            }
            if !exists(cand) {
                return false;
            }
            // Only the source itself under another spelling (case-only rename) is not "taken";
            // a hardlink or symlink to it at the destination is a different directory entry.
            let same = key(cand) == key(&src.path)
                && match (&src_id, file_identity(Path::new(cand)).ok()) {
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

/// The temp file of one operation: named after the op id, so recovery removes exactly ours.
fn temp_path(to: &str, tag: &str) -> PathBuf {
    PathBuf::from(format!("{to}.bo-{tag}{TEMP_SUFFIX}"))
}

/// Moves `from` to `to`. `Err` carries a short reason code; on any error the source is intact and
/// no partial destination is left behind.
fn move_file(
    from: &str,
    to: &str,
    force_copy: bool,
    rec: &dyn Recycler,
    tag: &str,
) -> std::result::Result<(), &'static str> {
    let (src, dst) = (Path::new(from), Path::new(to));
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(long_path(parent)).map_err(|_| "mkdir_failed")?;
    }
    // A pure change of letter case of the very same path; hardlinks/symlinks are not that.
    let case_only = key(from) == key(to) && exists(to) && same_file(src, dst);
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
    copy_verify_recycle(src, dst, to, rec, tag)
}

#[allow(clippy::permissions_set_readonly_false)] // Windows-only: this is the read-only attribute
fn copy_verify_recycle(
    src: &Path,
    dst: &Path,
    to: &str,
    rec: &dyn Recycler,
    tag: &str,
) -> std::result::Result<(), &'static str> {
    let tmp = temp_path(to, tag);
    let cleanup = |e: &'static str| {
        let _ = fs::remove_file(long_path(&tmp));
        e
    };
    let _ = fs::remove_file(long_path(&tmp)); // stale temp of this very operation: ours by name
    fs::copy(long_path(src), long_path(&tmp)).map_err(|e| {
        cleanup(if e.raw_os_error() == Some(112) {
            "disk_full"
        } else {
            "copy_failed"
        })
    })?;
    // `copy` keeps the read-only attribute; lift it while we finish the copy, restore it after.
    let readonly = fs::metadata(long_path(&tmp))
        .map(|m| m.permissions().readonly())
        .unwrap_or(false);
    if readonly {
        let mut perm = fs::metadata(long_path(&tmp))
            .map_err(|_| cleanup("copy_failed"))?
            .permissions();
        perm.set_readonly(false);
        fs::set_permissions(long_path(&tmp), perm).map_err(|_| cleanup("copy_failed"))?;
    }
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
        fs::File::options()
            .write(true)
            .open(long_path(&tmp))
            .and_then(|f| f.set_modified(m))
            .map_err(|_| cleanup("copy_failed"))?;
    }
    if readonly {
        let mut perm = fs::metadata(long_path(&tmp))
            .map_err(|_| cleanup("copy_failed"))?
            .permissions();
        perm.set_readonly(true);
        fs::set_permissions(long_path(&tmp), perm).map_err(|_| cleanup("copy_failed"))?;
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

/// Points every `files` row of the moved file (one per overlapping root) at its new location;
/// keeps hashes, metadata and assignments, which hang off the row id. Idempotent.
fn relocate(store: &Store, from: &str, to: &str, dest_root: Option<&Path>) -> Result<()> {
    let conn = store.conn();
    let ids: Vec<(i64, i64)> = {
        let mut st = conn.prepare("SELECT id, root_id FROM files WHERE path = ?1")?;
        let rows = st.query_map([from], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect::<std::result::Result<_, _>>()?
    };
    if ids.is_empty() {
        return Ok(());
    }
    let Ok(meta) = fs::metadata(long_path(Path::new(to))) else {
        return Ok(());
    };
    let ident = file_identity(Path::new(to)).ok();
    let (vol, fid) = ident.as_ref().map(|i| hex_id(i.volume, i.index)).unzip();
    let tl = to.to_lowercase();
    let covering: Vec<(i64, usize)> = {
        let mut st = conn.prepare("SELECT id, path FROM roots")?;
        let rows = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
        rows.collect::<std::result::Result<Vec<_>, _>>()?
            .into_iter()
            .filter(|(_, p)| {
                let pl = normalize_dir(p).to_lowercase();
                tl.starts_with(&pl) && tl[pl.len()..].starts_with('\\')
            })
            .map(|(i, p)| (i, p.len()))
            .collect()
    };
    let registered = match (covering.is_empty(), dest_root) {
        (true, Some(d)) => Some(conn.query_row(
            "INSERT INTO roots (path, volume_id) VALUES (?1, ?2)
             ON CONFLICT(path) DO UPDATE SET volume_id = excluded.volume_id RETURNING id",
            rusqlite::params![normalize_dir(&plain_path(&d.to_string_lossy())), vol],
            |r| r.get::<_, i64>(0),
        )?),
        _ => None,
    };
    let name = Path::new(to)
        .file_name()
        .map(|n| n.to_string_lossy().nfc().collect::<String>())
        .unwrap_or_default();
    let ext = Path::new(to)
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    for (id, own_root) in ids {
        // Keep the row's own root when it still covers the new place; otherwise the closest one.
        let root_id = if covering.iter().any(|(r, _)| *r == own_root) {
            own_root
        } else if let Some((r, _)) = covering.iter().max_by_key(|(_, l)| *l) {
            *r
        } else {
            registered.unwrap_or(own_root)
        };
        // A leftover row for the destination path (a file that used to be there) must not collide:
        // the destination did not exist before this move, so such a row is stale.
        conn.execute(
            "DELETE FROM files WHERE path = ?1 AND id != ?2 AND root_id = ?3",
            rusqlite::params![to, id, root_id],
        )?;
        conn.execute(
            "UPDATE files SET path = ?1, name_nfc = ?2, ext = ?3, root_id = ?4, size = ?5, mtime = ?6,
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
    }
    Ok(())
}

/// Marks an op `done` and moves its database row in one transaction, so a crash in between leaves
/// the op `in_progress` (which `recover_moves` settles) instead of `done` with a stale row.
fn finish_op(
    store: &Store,
    op_id: i64,
    state: &str,
    reason: Option<&str>,
    from: &str,
    to: &str,
    root: Option<&Path>,
) -> Result<()> {
    let tx = store.conn().unchecked_transaction()?;
    set_state(store, op_id, state, reason)?;
    relocate(store, from, to, root)?;
    tx.commit()?;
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
        match move_file(&op.path, &to, opts.force_copy, rec, &op.id.to_string()) {
            Ok(()) => {
                finish_op(store, op.id, "done", None, &op.path, &to, opts.dest_root.as_deref())?;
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
        let _ = fs::remove_file(long_path(&temp_path(&to, &op.id.to_string())));
        let (src, dst) = (exists(&op.path), exists(&to));
        let size_ok = fs::metadata(long_path(Path::new(&to)))
            .map(|m| m.len() as i64 == op.pre_size)
            .unwrap_or(false);
        let case_only = key(&op.path) == key(&to) && op.path != to;
        match (src, dst) {
            (false, true) if size_ok => finish_op(store, op.id, "done", None, &op.path, &to, None)?,
            // Both spellings resolve to one file: look at the name actually stored on disk.
            (true, true) if case_only && same_file(Path::new(&op.path), Path::new(&to)) => {
                if actual_name(&to).as_deref()
                    == Path::new(&to)
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .as_deref()
                {
                    finish_op(store, op.id, "done", None, &op.path, &to, None)?;
                } else {
                    set_state(store, op.id, "failed", Some("interrupted"))?;
                }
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

/// A cross-volume move whose verified copy is in place but whose source could not be recycled is
/// `failed/source_not_removed`: both files exist and the destination copy is untracked. Undoing it
/// sends that copy to the Recycle Bin, and only while the source is still there, unchanged, so the
/// user never loses the last copy. Anything else leaves the op as it was (retryable).
fn undo_orphan_copies(store: &Store, batch_id: i64, rec: &dyn Recycler, sum: &mut UndoSummary) -> Result<()> {
    for op in ops_in_state(store, Some(batch_id), "move", &["failed"])? {
        let tracked: i64 = store.conn().query_row(
            "SELECT COUNT(*) FROM ops WHERE id = ?1 AND reason = 'source_not_removed'",
            [op.id],
            |r| r.get(0),
        )?;
        if tracked == 0 {
            continue;
        }
        let to = op.dest.clone().unwrap_or_default();
        let unchanged = |p: &str| {
            fs::metadata(long_path(Path::new(p)))
                .map(|m| m.is_file() && m.len() as i64 == op.pre_size && mtime_nanos(&m) == op.pre_mtime)
                .unwrap_or(false)
        };
        if !unchanged(&op.path) || !unchanged(&to) || same_file(Path::new(&op.path), Path::new(&to)) {
            sum.skipped += 1;
            continue;
        }
        if rec.recycle(Path::new(&to)).is_ok() && !exists(&to) {
            set_state(store, op.id, "undone", Some("copy_removed"))?;
            sum.restored += 1;
        } else {
            sum.skipped += 1;
        }
    }
    Ok(())
}

/// The name a file really has in its folder (its letter case), if the folder can be listed.
fn actual_name(path: &str) -> Option<String> {
    let p = Path::new(path);
    let want = p.file_name()?.to_string_lossy().to_lowercase();
    fs::read_dir(long_path(p.parent()?))
        .ok()?
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .find(|n| n.to_lowercase() == want)
}

/// Moves a batch's files back. Skips (with a reason, retryable) anything whose destination was
/// changed or removed, or whose original path is occupied again.
pub fn undo_moves(store: &mut Store, batch_id: i64, rec: &dyn Recycler, opts: &MoveOptions) -> Result<UndoSummary> {
    undo_moves_ctl(store, batch_id, rec, opts, &ScanControl::new())
}

/// Like [`undo_moves`], but stops between files when `ctl` is cancelled (the batch then stays
/// `partially_undone` and can be undone again).
pub fn undo_moves_ctl(
    store: &mut Store,
    batch_id: i64,
    rec: &dyn Recycler,
    opts: &MoveOptions,
    ctl: &ScanControl,
) -> Result<UndoSummary> {
    let mut sum = UndoSummary::default();
    let mut ops = ops_in_state(store, Some(batch_id), "move", &["done", "undo_skipped"])?;
    ops.reverse(); // last move first, so chains and swaps unwind in the right order
    let mut cancelled = false;
    for op in ops {
        if !ctl.checkpoint() {
            cancelled = true;
            break;
        }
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
        match move_file(&to, &op.path, opts.force_copy, rec, &format!("u{}", op.id)) {
            Ok(()) => {
                finish_op(store, op.id, "undone", None, &to, &op.path, None)?;
                sum.restored += 1;
            }
            Err("source_not_removed") => {
                // The verified copy is back at the original path; the moved copy could not be
                // recycled and stays beside it (a duplicate the user can resolve).
                finish_op(store, op.id, "undone", Some("copy_left"), &to, &op.path, None)?;
                sum.restored += 1;
            }
            Err(_) => {
                skip("restore_failed")?;
                sum.skipped += 1;
            }
        }
    }
    if !cancelled {
        undo_orphan_copies(store, batch_id, rec, &mut sum)?;
    }
    let count = |states: &str| -> Result<i64> {
        Ok(store.conn().query_row(
            &format!("SELECT COUNT(*) FROM ops WHERE batch_id = ?1 AND state IN ({states})"),
            [batch_id],
            |r| r.get(0),
        )?)
    };
    // `undone` only when something was really moved back and nothing is left to move back.
    let status = if count("'done','undo_skipped'")? > 0 {
        Some("partially_undone")
    } else if count("'undone'")? > 0 {
        Some("undone")
    } else {
        None
    };
    if let Some(st) = status {
        store.conn().execute(
            "UPDATE batches SET status = ?1 WHERE id = ?2",
            rusqlite::params![st, batch_id],
        )?;
    }
    Ok(sum)
}
