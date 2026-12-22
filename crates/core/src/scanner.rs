//! Read-only scanner: walks folders and records file metadata and identity in the store.
//!
//! It never writes to the scanned folders. File content is not read here; files are only
//! opened (with read access, to detect locks) except cloud-only files, which are opened
//! for attributes only so they are never hydrated.

use std::fmt;
use std::fs;
use std::io;
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use unicode_normalization::UnicodeNormalization;
use windows_sys::Win32::Storage::FileSystem::{BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle};

use crate::control::ScanControl;
use crate::scanner_roots::{absorb_old_roots, normalize_roots, purge_unseen, upsert_root};
use crate::store::{Store, StoreError};

pub const FLAG_REPARSE: u32 = 1;
pub const FLAG_CLOUD_ONLY: u32 = 2;

const ATTR_DIRECTORY: u32 = 0x10;
const ATTR_REPARSE: u32 = 0x400;
const ATTR_CLOUD: u32 = 0x1000 | 0x40000 | 0x400000; // OFFLINE | RECALL_ON_OPEN | RECALL_ON_DATA_ACCESS
const FILE_READ_ATTRIBUTES: u32 = 0x80;
const BACKUP_SEMANTICS: u32 = 0x0200_0000;
const SHARE_ALL: u32 = 7;
const COMMIT_EVERY: u64 = 1000;
const DEFAULT_EXCLUDED_NAMES: [&str; 2] = ["$recycle.bin", "system volume information"];

#[derive(Debug)]
pub enum ScanError {
    Store(StoreError),
    Sqlite(rusqlite::Error),
    BadGlob(String),
    Io(io::Error),
}

impl fmt::Display for ScanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ScanError::Store(e) => write!(f, "{e}"),
            ScanError::Sqlite(e) => write!(f, "lỗi SQLite: {e}"),
            ScanError::BadGlob(g) => write!(f, "glob loại trừ không hợp lệ: {g}"),
            ScanError::Io(e) => write!(f, "lỗi I/O: {e}"),
        }
    }
}

impl std::error::Error for ScanError {}

impl From<StoreError> for ScanError {
    fn from(e: StoreError) -> Self {
        ScanError::Store(e)
    }
}
impl From<rusqlite::Error> for ScanError {
    fn from(e: rusqlite::Error) -> Self {
        ScanError::Sqlite(e)
    }
}
impl From<io::Error> for ScanError {
    fn from(e: io::Error) -> Self {
        ScanError::Io(e)
    }
}

pub type Result<T> = std::result::Result<T, ScanError>;

#[derive(Debug, Default, Clone)]
pub struct ScanOptions {
    /// Globs matched (case-insensitively, `/` separators) against paths relative to each root.
    pub excludes: Vec<String>,
    /// Only files with these extensions (lower case, no dot) are indexed; empty = no filter.
    pub extensions: Vec<String>,
    /// Skip directories carrying programming-project markers (`.git`, `package.json`, `*.sln`...).
    pub skip_project_folders: bool,
    /// Extra folder names always skipped as project folders (case-insensitive).
    pub project_folders: Vec<String>,
}

/// Well-known generated/build/upload folder names skipped even when the project marker is not at
/// the top of the scanned tree (e.g. `Project/artifacts/bin/.../debug/empty.pdf`).
const GENERATED_PROJECT_DIRS: &[&str] = &[
    "artifacts",
    "bin",
    "obj",
    "debug",
    "release",
    "node_modules",
    "target",
    ".vs",
    ".git",
    ".svn",
    ".hg",
    "dist",
    "build",
    "out",
    "uploads",
    "testresults",
    "__pycache__",
    ".pytest_cache",
];

fn is_generated_project_dir(name: &str) -> bool {
    let lower = name.trim().trim_end_matches('.').to_lowercase();
    GENERATED_PROJECT_DIRS.contains(&lower.as_str())
}

fn is_project_marker(name: &str) -> bool {
    let lower = name.to_lowercase();
    matches!(
        lower.as_str(),
        ".git"
            | ".svn"
            | ".hg"
            | "package.json"
            | "cargo.toml"
            | "pyproject.toml"
            | "go.mod"
            | "pom.xml"
            | "build.gradle"
            | "composer.json"
            | "gemfile"
            | "tsconfig.json"
            | "cmakelists.txt"
    ) || [".sln", ".csproj", ".fsproj", ".vbproj", ".xcodeproj", ".xcworkspace"]
        .iter()
        .any(|ext| lower.ends_with(ext))
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    pub files_seen: u64,
    pub files_hashed: u64,
    pub errors: u64,
    /// Files handled and to handle in the current hashing stage; 0 while the total is unknown.
    pub done: u64,
    pub total: u64,
    /// The full-content comparison of files whose head and tail matched.
    pub comparing: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunStatus {
    Completed,
    Cancelled,
}

impl RunStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            RunStatus::Completed => "completed",
            RunStatus::Cancelled => "cancelled",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ScanSummary {
    pub run_id: i64,
    pub status: RunStatus,
    pub files_seen: u64,
    pub errors: u64,
    pub reparse: u64,
    pub cloud_only: u64,
    pub skipped_project_dirs: u64,
}

/// `\\?\`-prefixed form so paths longer than 260 characters work.
pub fn long_path(p: &Path) -> PathBuf {
    let s = p.to_string_lossy();
    if s.starts_with(r"\\?\") {
        p.to_path_buf()
    } else if let Some(unc) = s.strip_prefix(r"\\") {
        PathBuf::from(format!(r"\\?\UNC\{unc}"))
    } else {
        PathBuf::from(format!(r"\\?\{s}"))
    }
}

/// Inverse of `long_path`: the form stored in the DB and shown to users.
pub fn plain_path(s: &str) -> String {
    if let Some(unc) = s.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{unc}")
    } else if let Some(rest) = s.strip_prefix(r"\\?\") {
        rest.to_string()
    } else {
        s.to_string()
    }
}

pub struct Identity {
    pub volume: u32,
    pub index: u64,
    pub links: u32,
}

/// Physical identity of a file (volume serial, file index, link count), opened read-only.
pub fn file_identity(path: &Path) -> io::Result<Identity> {
    identity(path, false)
}

fn identity(path: &Path, attributes_only: bool) -> io::Result<Identity> {
    let mut oo = fs::OpenOptions::new();
    oo.share_mode(SHARE_ALL).custom_flags(BACKUP_SEMANTICS);
    if attributes_only {
        oo.access_mode(FILE_READ_ATTRIBUTES);
    } else {
        oo.read(true);
    }
    let f = oo.open(long_path(path))?;
    let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
    // SAFETY: the handle is valid for the lifetime of `f`, `info` is a valid out pointer.
    if unsafe { GetFileInformationByHandle(f.as_raw_handle() as _, &mut info) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(Identity {
        volume: info.dwVolumeSerialNumber,
        index: ((info.nFileIndexHigh as u64) << 32) | info.nFileIndexLow as u64,
        links: info.nNumberOfLinks,
    })
}

fn reason(e: &io::Error) -> &'static str {
    match e.raw_os_error() {
        Some(32) | Some(33) => "locked",
        Some(5) => "access_denied",
        Some(2) | Some(3) => "vanished",
        _ => "unreadable",
    }
}

fn build_excludes(globs: &[String]) -> Result<GlobSet> {
    let mut b = GlobSetBuilder::new();
    for g in globs {
        let glob = GlobBuilder::new(g)
            .case_insensitive(true)
            .literal_separator(true)
            .build()
            .map_err(|_| ScanError::BadGlob(g.clone()))?;
        b.add(glob);
    }
    b.build().map_err(|_| ScanError::BadGlob(globs.join(",")))
}

struct Row<'a> {
    root_id: i64,
    path: &'a str,
    name_nfc: &'a str,
    size: i64,
    mtime: i64,
    ctime: Option<i64>,
    ext: &'a str,
    volume_id: Option<String>,
    file_id: Option<String>,
    link_count: i64,
    flags: u32,
    status: &'a str,
    error_reason: Option<&'a str>,
}

const UPSERT: &str = "
INSERT INTO files (root_id,path,name_nfc,size,mtime,ext,volume_id,file_id,link_count,flags,status,error_reason,last_seen_run,ctime,first_run)
VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?13)
ON CONFLICT(root_id,path) DO UPDATE SET
  name_nfc=excluded.name_nfc, size=excluded.size, mtime=excluded.mtime, ext=excluded.ext,
  volume_id=excluded.volume_id, file_id=excluded.file_id, link_count=excluded.link_count,
  flags=excluded.flags, status=excluded.status, error_reason=excluded.error_reason,
  last_seen_run=excluded.last_seen_run, ctime=excluded.ctime,
  hash_head = CASE WHEN files.size=excluded.size AND files.mtime=excluded.mtime THEN files.hash_head END,
  hash_tail = CASE WHEN files.size=excluded.size AND files.mtime=excluded.mtime THEN files.hash_tail END,
  hash_full = CASE WHEN files.size=excluded.size AND files.mtime=excluded.mtime THEN files.hash_full END";

const CARRY_OVER: &str = "
UPDATE files SET
  hash_head = (SELECT o.hash_head FROM files o INDEXED BY files_identity WHERE o.volume_id = files.volume_id AND o.file_id = files.file_id
               AND o.size = files.size AND o.mtime = files.mtime AND o.last_seen_run != ?3 AND o.hash_head IS NOT NULL LIMIT 1),
  hash_tail = (SELECT o.hash_tail FROM files o INDEXED BY files_identity WHERE o.volume_id = files.volume_id AND o.file_id = files.file_id
               AND o.size = files.size AND o.mtime = files.mtime AND o.last_seen_run != ?3 AND o.hash_head IS NOT NULL LIMIT 1),
  hash_full = (SELECT o.hash_full FROM files o INDEXED BY files_identity WHERE o.volume_id = files.volume_id AND o.file_id = files.file_id
               AND o.size = files.size AND o.mtime = files.mtime AND o.last_seen_run != ?3 AND o.hash_head IS NOT NULL LIMIT 1)
WHERE root_id = ?1 AND path = ?2";

/// The carry-over statement (exposed so a test can check its query plan).
#[doc(hidden)]
pub fn carry_over_sql() -> &'static str {
    CARRY_OVER
}

/// Creation time in nanoseconds since the Unix epoch (None when the file system has none).
pub fn ctime_nanos(m: &fs::Metadata) -> Option<i64> {
    m.created()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_nanos() as i64)
}

pub fn mtime_nanos(m: &fs::Metadata) -> i64 {
    m.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_nanos() as i64)
        .unwrap_or(0)
}

pub(crate) fn hex_id(volume: u32, index: u64) -> (String, String) {
    (format!("{volume:08X}"), format!("{index:016X}"))
}

/// Scan `roots` into `store`. Read-only on the scanned folders. Roots are canonicalised and
/// overlapping ones merged first (see `scanner_roots`).
pub fn scan(
    store: &mut Store,
    roots: &[PathBuf],
    opts: &ScanOptions,
    ctl: &ScanControl,
    progress: &mut dyn FnMut(&Progress),
) -> Result<ScanSummary> {
    let excludes = build_excludes(&opts.excludes)?;
    let conn = store.conn();
    let started = std::time::SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    conn.execute(
        "INSERT INTO scan_runs (started_at, status) VALUES (?1, 'running')",
        [started.to_string()],
    )?;
    let run_id = conn.last_insert_rowid();
    let mut sum = ScanSummary {
        run_id,
        status: RunStatus::Completed,
        files_seen: 0,
        errors: 0,
        reparse: 0,
        cloud_only: 0,
        skipped_project_dirs: 0,
    };
    let mut prog = Progress::default();
    let mut pending = 0u64;
    conn.execute_batch("BEGIN")?;
    let mut stmt = conn.prepare(UPSERT)?;

    // A directory or entry that could not be read protects the rows under it from the purge: a
    // partial walk would otherwise delete rows (and, by cascade, book_meta/assignments) of files
    // that still exist. Everything else in the root is purged as usual.
    let mut walked: Vec<(i64, Vec<String>)> = Vec::new();
    let extensions = crate::settings::normalize_extensions(&opts.extensions);
    let project_folders: Vec<String> = opts
        .project_folders
        .iter()
        .map(|f| f.trim().to_lowercase())
        .filter(|f| !f.is_empty())
        .collect();
    let mut scanned: Vec<(i64, String)> = Vec::new();
    'roots: for root in normalize_roots(roots)? {
        let vol = identity(&root, true).ok().map(|i| hex_id(i.volume, i.index).0);
        let (root_id, root) = upsert_root(conn, &root, vol.as_deref())?;
        scanned.push((root_id, root.to_string_lossy().into_owned()));
        let mut stack: Vec<(PathBuf, String)> = vec![(root.clone(), String::new())];
        let mut protected: Vec<String> = Vec::new();
        while let Some((dir, rel_dir)) = stack.pop() {
            let entries_iter = match fs::read_dir(long_path(&dir)) {
                Ok(e) => e,
                Err(_) => {
                    sum.errors += 1;
                    prog.errors += 1;
                    protected.push(plain_path(&dir.to_string_lossy()));
                    continue;
                }
            };
            let mut entries = Vec::new();
            for entry in entries_iter {
                match entry {
                    Ok(e) => entries.push(e),
                    Err(_) => {
                        // The entry's name is unknown: protect the whole directory it was listed in.
                        sum.errors += 1;
                        prog.errors += 1;
                        protected.push(plain_path(&dir.to_string_lossy()));
                    }
                }
            }
            if opts.skip_project_folders
                && entries
                    .iter()
                    .any(|e| is_project_marker(&e.file_name().to_string_lossy()))
            {
                sum.skipped_project_dirs += 1;
                continue;
            }
            for entry in entries {
                if !ctl.checkpoint() {
                    sum.status = RunStatus::Cancelled;
                    break 'roots;
                }
                let name = entry.file_name().to_string_lossy().into_owned();
                if DEFAULT_EXCLUDED_NAMES.contains(&name.to_lowercase().as_str()) {
                    continue;
                }
                let rel = if rel_dir.is_empty() {
                    name.clone()
                } else {
                    format!("{rel_dir}/{name}")
                };
                if excludes.is_match(&rel) {
                    continue;
                }
                let Ok(meta) = entry.metadata() else {
                    sum.errors += 1;
                    prog.errors += 1;
                    protected.push(plain_path(&entry.path().to_string_lossy()));
                    continue;
                };
                let attrs = meta.file_attributes();
                let path = entry.path();
                let path_str = plain_path(&path.to_string_lossy());
                let name_nfc: String = name.nfc().collect();
                let ext = path
                    .extension()
                    .map(|e| e.to_string_lossy().to_lowercase())
                    .unwrap_or_default();
                // Folders are walked whatever their name; every other entry (files, links)
                // must carry a wanted extension.
                let is_folder = attrs & ATTR_DIRECTORY != 0 && attrs & ATTR_REPARSE == 0;
                if !is_folder && !extensions.is_empty() && !extensions.contains(&ext) {
                    continue;
                }
                let mut row = Row {
                    root_id,
                    path: &path_str,
                    name_nfc: &name_nfc,
                    size: meta.len() as i64,
                    mtime: mtime_nanos(&meta),
                    ctime: ctime_nanos(&meta),
                    ext: &ext,
                    volume_id: None,
                    file_id: None,
                    link_count: 1,
                    flags: 0,
                    status: "ok",
                    error_reason: None,
                };
                if attrs & ATTR_REPARSE != 0 {
                    row.flags |= FLAG_REPARSE;
                    row.size = 0;
                    sum.reparse += 1;
                } else if attrs & ATTR_DIRECTORY != 0 {
                    let lower_name = name.trim().to_lowercase();
                    if project_folders.contains(&lower_name)
                        || (opts.skip_project_folders && is_generated_project_dir(&name))
                    {
                        sum.skipped_project_dirs += 1;
                        continue;
                    }
                    stack.push((path.clone(), rel));
                    continue;
                } else if attrs & ATTR_CLOUD != 0 {
                    row.flags |= FLAG_CLOUD_ONLY;
                    sum.cloud_only += 1;
                    if let Ok(id) = identity(&path, true) {
                        let (v, i) = hex_id(id.volume, id.index);
                        row.volume_id = Some(v);
                        row.file_id = Some(i);
                        row.link_count = id.links as i64;
                    }
                } else {
                    match identity(&path, false) {
                        Ok(id) => {
                            let (v, i) = hex_id(id.volume, id.index);
                            row.volume_id = Some(v);
                            row.file_id = Some(i);
                            row.link_count = id.links as i64;
                        }
                        Err(e) => {
                            row.status = "error";
                            row.error_reason = Some(reason(&e));
                            sum.errors += 1;
                            prog.errors += 1;
                        }
                    }
                }
                let known = match (&row.volume_id, &row.file_id) {
                    (Some(_), Some(_)) if row.status == "ok" => conn
                        .query_row(
                            "SELECT 1 FROM files WHERE root_id = ?1 AND path = ?2",
                            rusqlite::params![root_id, row.path],
                            |_| Ok(()),
                        )
                        .is_ok(),
                    _ => true,
                };
                stmt.execute(rusqlite::params![
                    row.root_id,
                    row.path,
                    row.name_nfc,
                    row.size,
                    row.mtime,
                    row.ext,
                    row.volume_id,
                    row.file_id,
                    row.link_count,
                    row.flags,
                    row.status,
                    row.error_reason,
                    run_id,
                    row.ctime
                ])?;
                if !known {
                    // A path we have not seen: if the same physical file (same identity, size and mtime)
                    // was known under another path, it was renamed or moved, so keep its hashes.
                    conn.execute(CARRY_OVER, rusqlite::params![root_id, row.path, run_id])?;
                }
                sum.files_seen += 1;
                prog.files_seen += 1;
                progress(&prog);
                pending += 1;
                if pending.is_multiple_of(COMMIT_EVERY) {
                    conn.execute_batch("COMMIT; BEGIN")?;
                }
            }
        }
        walked.push((root_id, protected));
    }
    drop(stmt);
    if sum.status == RunStatus::Completed {
        // Rows not seen in a completed scan are gone from disk (or outside the extension filter),
        // except under a failed path; rows outside the filter that carry user data are kept hidden.
        for (root_id, protected) in &walked {
            purge_unseen(conn, run_id, *root_id, protected, &extensions)?;
        }
        let all_protected: Vec<String> = walked.iter().flat_map(|(_, p)| p.iter().cloned()).collect();
        absorb_old_roots(conn, &scanned, &all_protected, &extensions)?;
    }
    conn.execute_batch("COMMIT")?;
    let finished = std::time::SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    conn.execute(
        "UPDATE scan_runs SET status = ?1, finished_at = ?2 WHERE id = ?3",
        rusqlite::params![sum.status.as_str(), finished.to_string(), run_id],
    )?;
    Ok(sum)
}
