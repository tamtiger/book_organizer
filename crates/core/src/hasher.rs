//! Funnel hasher: size group -> head+tail 64 KB -> full BLAKE3, only where needed.
//!
//! Read-only. Files with a unique size, empty files, reparse points and cloud-only files are
//! never opened. Paths that are hardlinks of one file are hashed once. Runs on one thread
//! (spike S3: 4 parallel readers were 46% slower than one on an external HDD).

use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;

use crate::control::ScanControl;
use crate::scanner::{Progress, Result, long_path};
use crate::store::{Store, WriteBatch};

pub const EDGE_BYTES: u64 = 64 * 1024;
/// Reads run on one thread; more threads are not offered until measured per drive type.
pub const DEFAULT_READ_THREADS: usize = 1;
const SHARE_ALL: u32 = 7;
/// SQL expression identifying one physical file (hardlinks share it).
const IDENT: &str = "COALESCE(volume_id,'?') || ':' || COALESCE(file_id, 'id' || id)";
const ELIGIBLE: &str = "status = 'ok' AND (flags & 3) = 0 AND size > 0";

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct HashStats {
    /// Physical files that got a head+tail hash in this run.
    pub head_tail_hashed: u64,
    /// Physical files that got a full BLAKE3 hash in this run.
    pub full_hashed: u64,
    /// Times a file's content was opened and read.
    pub files_read: u64,
    pub errors: u64,
}

fn open(path: &Path) -> std::io::Result<fs::File> {
    fs::OpenOptions::new()
        .read(true)
        .share_mode(SHARE_ALL)
        .open(long_path(path))
}

fn head_tail(path: &Path, size: u64) -> std::io::Result<([u8; 32], [u8; 32])> {
    let mut f = open(path)?;
    let n = EDGE_BYTES.min(size) as usize;
    let mut buf = vec![0u8; n];
    f.read_exact(&mut buf)?;
    let head = *blake3::hash(&buf).as_bytes();
    f.seek(SeekFrom::Start(size - n as u64))?;
    f.read_exact(&mut buf)?;
    Ok((head, *blake3::hash(&buf).as_bytes()))
}

pub(crate) fn full(path: &Path) -> std::io::Result<[u8; 32]> {
    let mut f = open(path)?;
    let mut h = blake3::Hasher::new();
    h.update_reader(&mut f)?;
    Ok(*h.finalize().as_bytes())
}

struct Candidate {
    ident: String,
    path: String,
    size: i64,
}

/// One representative path per physical file, in size order.
fn representatives(store: &Store, sql: &str) -> Result<Vec<Candidate>> {
    let mut stmt = store.conn().prepare(sql)?;
    let rows = stmt.query_map([], |r| {
        Ok(Candidate {
            ident: r.get(0)?,
            path: r.get(1)?,
            size: r.get(2)?,
        })
    })?;
    let mut seen: BTreeMap<String, Candidate> = BTreeMap::new();
    for c in rows {
        let c = c?;
        seen.entry(c.ident.clone()).or_insert(c);
    }
    let mut v: Vec<Candidate> = seen.into_values().collect();
    v.sort_by(|a, b| (a.size, &a.path).cmp(&(b.size, &b.path)));
    Ok(v)
}

fn mark_error(store: &Store, ident_sql_value: &str, reason: &str) -> Result<()> {
    store.conn().execute(
        &format!("UPDATE files SET status='error', error_reason=?1 WHERE ({IDENT}) = ?2"),
        rusqlite::params![reason, ident_sql_value],
    )?;
    Ok(())
}

fn reason_of(e: &std::io::Error) -> &'static str {
    match e.raw_os_error() {
        Some(32) | Some(33) => "locked",
        Some(5) => "access_denied",
        Some(2) | Some(3) => "vanished",
        _ => "unreadable",
    }
}

/// Hash whatever the funnel still needs. Safe to call again: finished work is skipped.
pub fn hash_pending(store: &mut Store, ctl: &ScanControl, progress: &mut dyn FnMut(&Progress)) -> Result<HashStats> {
    let mut stats = HashStats::default();
    let mut prog = Progress::default();
    // One commit per batch instead of one per file; the batch is committed when this function
    // returns (finished, cancelled or failed), so no hashed row is lost.
    let mut batch = WriteBatch::new(store.conn());

    // Stage A: head + tail for every size group with at least two physical files.
    let sql_a = format!(
        "SELECT ({IDENT}), path, size FROM files
         WHERE {ELIGIBLE} AND hash_head IS NULL
           AND size IN (SELECT size FROM files WHERE {ELIGIBLE} GROUP BY size
                        HAVING COUNT(DISTINCT ({IDENT})) >= 2)"
    );
    for c in representatives(store, &sql_a)? {
        if ctl.is_paused() {
            batch.commit()?;
        }
        if !ctl.checkpoint() {
            batch.commit()?;
            return Ok(stats);
        }
        stats.files_read += 1;
        match head_tail(Path::new(&c.path), c.size as u64) {
            Ok((h, t)) => {
                batch.begin()?;
                store.conn().execute(
                    &format!("UPDATE files SET hash_head=?1, hash_tail=?2 WHERE ({IDENT}) = ?3 AND size = ?4"),
                    rusqlite::params![h.as_slice(), t.as_slice(), c.ident, c.size],
                )?;
                batch.wrote()?;
                stats.head_tail_hashed += 1;
                prog.files_hashed += 1;
            }
            Err(e) => {
                batch.begin()?;
                mark_error(store, &c.ident, reason_of(&e))?;
                batch.wrote()?;
                stats.errors += 1;
                prog.errors += 1;
            }
        }
        progress(&prog);
    }

    // Stage B: full hash only where size, head and tail all match another physical file.
    let sql_b = format!(
        "SELECT ({IDENT}), path, size FROM files
         WHERE {ELIGIBLE} AND hash_full IS NULL AND hash_head IS NOT NULL
           AND EXISTS (SELECT 1 FROM files g
                       WHERE g.status='ok' AND (g.flags & 3) = 0 AND g.size = files.size
                         AND g.hash_head = files.hash_head AND g.hash_tail = files.hash_tail
                         AND (COALESCE(g.volume_id,'?') || ':' || COALESCE(g.file_id, 'id' || g.id))
                             != (COALESCE(files.volume_id,'?') || ':' || COALESCE(files.file_id, 'id' || files.id)))"
    );
    batch.commit()?;
    for c in representatives(store, &sql_b)? {
        if ctl.is_paused() {
            batch.commit()?;
        }
        if !ctl.checkpoint() {
            batch.commit()?;
            return Ok(stats);
        }
        stats.files_read += 1;
        match full(Path::new(&c.path)) {
            Ok(h) => {
                batch.begin()?;
                store.conn().execute(
                    &format!("UPDATE files SET hash_full=?1 WHERE ({IDENT}) = ?2 AND size = ?3"),
                    rusqlite::params![h.as_slice(), c.ident, c.size],
                )?;
                batch.wrote()?;
                stats.full_hashed += 1;
                prog.files_hashed += 1;
            }
            Err(e) => {
                batch.begin()?;
                mark_error(store, &c.ident, reason_of(&e))?;
                batch.wrote()?;
                stats.errors += 1;
                prog.errors += 1;
            }
        }
        progress(&prog);
    }
    batch.commit()?;
    Ok(stats)
}
