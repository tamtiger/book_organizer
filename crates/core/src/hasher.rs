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

/// Full hash of everything `r` yields, checking `ctl` between chunks: `Err(Interrupted)` as soon as
/// it is cancelled, so Cancel is felt even in the middle of a very large file.
#[doc(hidden)]
pub fn full_reader_ctl(r: &mut dyn Read, ctl: &ScanControl) -> std::io::Result<[u8; 32]> {
    let mut h = blake3::Hasher::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        if ctl.is_cancelled() {
            return Err(std::io::ErrorKind::Interrupted.into());
        }
        let n = r.read(&mut buf)?;
        if n == 0 {
            return Ok(*h.finalize().as_bytes());
        }
        h.update(&buf[..n]);
    }
}

/// [`full`] that stops when `ctl` is cancelled.
pub(crate) fn full_ctl(path: &Path, ctl: &ScanControl) -> std::io::Result<[u8; 32]> {
    full_reader_ctl(&mut open(path)?, ctl)
}

struct Candidate {
    path: String,
    size: i64,
    /// Row ids of every path of this physical file (hardlinks): updates go by primary key.
    ids: Vec<i64>,
}

/// One representative path per physical file, in size order.
fn representatives(store: &Store, sql: &str) -> Result<Vec<Candidate>> {
    let mut stmt = store.conn().prepare(sql)?;
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            Candidate {
                path: r.get(1)?,
                size: r.get(2)?,
                ids: vec![r.get(3)?],
            },
        ))
    })?;
    let mut seen: BTreeMap<String, Candidate> = BTreeMap::new();
    for row in rows {
        let (ident, c) = row?;
        match seen.entry(ident) {
            std::collections::btree_map::Entry::Occupied(mut e) => e.get_mut().ids.extend(c.ids),
            std::collections::btree_map::Entry::Vacant(e) => {
                e.insert(c);
            }
        }
    }
    let mut v: Vec<Candidate> = seen.into_values().collect();
    v.sort_by(|a, b| (a.size, &a.path).cmp(&(b.size, &b.path)));
    Ok(v)
}

/// The three UPDATEs key on `id` (primary key): an expression over `volume_id`/`file_id` cannot
/// use the `files_identity` index and made every update scan the table (R21, O(n^2)).
const SET_ERROR_SQL: &str = "UPDATE files SET status='error', error_reason=?1 WHERE id = ?2";
const SET_HEAD_TAIL_SQL: &str = "UPDATE files SET hash_head=?1, hash_tail=?2 WHERE id = ?3";
const SET_FULL_SQL: &str = "UPDATE files SET hash_full=?1 WHERE id = ?2";

fn mark_error(store: &Store, ids: &[i64], reason: &str) -> Result<()> {
    let mut stmt = store.conn().prepare_cached(SET_ERROR_SQL)?;
    for id in ids {
        stmt.execute(rusqlite::params![reason, id])?;
    }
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
        "SELECT ({IDENT}), path, size, id FROM files
         WHERE {ELIGIBLE} AND hash_head IS NULL
           AND size IN (SELECT size FROM files WHERE {ELIGIBLE} GROUP BY size
                        HAVING COUNT(DISTINCT ({IDENT})) >= 2)"
    );
    let first = representatives(store, &sql_a)?;
    prog.total = first.len() as u64;
    for c in first {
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
                let mut stmt = store.conn().prepare_cached(SET_HEAD_TAIL_SQL)?;
                for id in &c.ids {
                    stmt.execute(rusqlite::params![h.as_slice(), t.as_slice(), id])?;
                }
                batch.wrote()?;
                stats.head_tail_hashed += 1;
                prog.files_hashed += 1;
            }
            Err(e) => {
                batch.begin()?;
                mark_error(store, &c.ids, reason_of(&e))?;
                batch.wrote()?;
                stats.errors += 1;
                prog.errors += 1;
            }
        }
        prog.done += 1;
        progress(&prog);
    }

    // Stage B: full hash only where size, head and tail all match another physical file.
    // The groups are built with one GROUP BY pass; a correlated EXISTS over `files g` walked the
    // whole size group once per row (O(n^2) when thousands of files share a size).
    let sql_b = format!(
        "SELECT ({IDENT}), path, size, id FROM files
         WHERE {ELIGIBLE} AND hash_full IS NULL AND hash_head IS NOT NULL
           AND (size, hash_head, hash_tail) IN (
               SELECT size, hash_head, hash_tail FROM files
               WHERE status='ok' AND (flags & 3) = 0 AND hash_head IS NOT NULL AND hash_tail IS NOT NULL
               GROUP BY size, hash_head, hash_tail
               HAVING COUNT(DISTINCT ({IDENT})) >= 2)"
    );
    batch.commit()?;
    let second = representatives(store, &sql_b)?;
    (prog.comparing, prog.done, prog.total) = (true, 0, second.len() as u64);
    for c in second {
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
                let mut stmt = store.conn().prepare_cached(SET_FULL_SQL)?;
                for id in &c.ids {
                    stmt.execute(rusqlite::params![h.as_slice(), id])?;
                }
                batch.wrote()?;
                stats.full_hashed += 1;
                prog.files_hashed += 1;
            }
            Err(e) => {
                batch.begin()?;
                mark_error(store, &c.ids, reason_of(&e))?;
                batch.wrote()?;
                stats.errors += 1;
                prog.errors += 1;
            }
        }
        prog.done += 1;
        progress(&prog);
    }
    batch.commit()?;
    Ok(stats)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// R21: every UPDATE the hasher runs must be a primary-key lookup (no scan, no size-index walk).
    #[test]
    fn hasher_updates_use_an_index() {
        let store = Store::open_in_memory().unwrap();
        for sql in [SET_ERROR_SQL, SET_HEAD_TAIL_SQL, SET_FULL_SQL] {
            let mut stmt = store.conn().prepare(&format!("EXPLAIN QUERY PLAN {sql}")).unwrap();
            let n = stmt.parameter_count();
            let plan: Vec<String> = stmt
                .query_map(rusqlite::params_from_iter(std::iter::repeat_n(1, n)), |r| {
                    r.get::<_, String>(3)
                })
                .unwrap()
                .map(|r| r.unwrap())
                .collect();
            let text = plan.join(" | ");
            assert!(!text.contains("SCAN"), "{sql} -> {text}");
            // A `size = ?` index search is no better when thousands of files share a size.
            assert!(text.contains("USING INTEGER PRIMARY KEY"), "{sql} -> {text}");
        }
    }
}
