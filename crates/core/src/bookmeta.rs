//! Stores embedded metadata and file-name guesses in `book_meta`, one row per file, and keeps
//! it fresh: only files that are new or whose size/mtime changed are read again.

use std::path::Path;

use crate::control::ScanControl;
use crate::metadata::{BookMeta, read_any};
use crate::namehint::{NameOrder, parse};
use crate::scanner::{ScanError, long_path};
use crate::store::{Store, WriteBatch};

type Result<T> = std::result::Result<T, ScanError>;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ExtractStats {
    pub read: u64,
    pub scan_pdfs: u64,
    pub failed: u64,
    pub cancelled: bool,
}

/// SQL for the completeness score: how many of title, author, ISBN, year, subject came from the
/// book itself (a guess from the file name does not count). Used by the keep rules.
pub const META_SCORE_SQL: &str =
    "(SELECT COALESCE(b.title_src = 'embedded', 0) + COALESCE(b.author_src = 'embedded', 0)
        + (b.isbn IS NOT NULL) + COALESCE(b.year_src = 'embedded', 0) + (b.subject IS NOT NULL)
        FROM book_meta b WHERE b.file_id = files.id)";

const PENDING: &str = "SELECT f.id, f.path, f.size, f.mtime, f.name_nfc FROM files f
    LEFT JOIN book_meta b ON b.file_id = f.id
    WHERE f.status = 'ok' AND f.size > 0 AND (f.flags & 3) = 0
      AND (b.file_id IS NULL OR b.size != f.size OR b.mtime != f.mtime)
    ORDER BY f.id";

const UPSERT: &str = "INSERT INTO book_meta
    (file_id, title, author, isbn, subject, language, year, format, pages, is_scan, notes,
     title_src, author_src, year_src, folder_hint, size, mtime)
 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17)
 ON CONFLICT(file_id) DO UPDATE SET
    title=excluded.title, author=excluded.author, isbn=excluded.isbn, subject=excluded.subject,
    language=excluded.language, year=excluded.year, format=excluded.format, pages=excluded.pages,
    is_scan=excluded.is_scan, notes=excluded.notes, title_src=excluded.title_src,
    author_src=excluded.author_src, year_src=excluded.year_src, folder_hint=excluded.folder_hint,
    size=excluded.size, mtime=excluded.mtime";

struct Pending {
    id: i64,
    path: String,
    size: i64,
    mtime: i64,
    name: String,
}

fn pending(store: &Store) -> Result<Vec<Pending>> {
    let mut st = store.conn().prepare(PENDING)?;
    let rows = st
        .query_map([], |r| {
            Ok(Pending {
                id: r.get(0)?,
                path: r.get(1)?,
                size: r.get(2)?,
                mtime: r.get(3)?,
                name: r.get(4)?,
            })
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(rows)
}

fn parent_name(path: &str) -> Option<String> {
    Path::new(path)
        .parent()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned())
}

/// How many files the next [`extract_pending`] will read.
pub fn pending_count(store: &Store) -> Result<u64> {
    Ok(pending(store)?.len() as u64)
}

/// Reads metadata for every file that needs it. Safe to call again; cancellable.
pub fn extract_pending(
    store: &mut Store,
    ctl: &ScanControl,
    order: NameOrder,
    progress: &mut dyn FnMut(u64),
) -> Result<ExtractStats> {
    let mut stats = ExtractStats::default();
    let todo = pending(store)?;
    // One commit per batch instead of one per file; committed on every exit path.
    let mut batch = WriteBatch::new(store.conn());
    for p in todo {
        if ctl.is_paused() {
            batch.commit()?;
        }
        if !ctl.checkpoint() {
            stats.cancelled = true;
            break;
        }
        let (format, read) = read_any(&long_path(Path::new(&p.path)));
        let embedded: BookMeta = match read {
            Ok(Some(m)) => m,
            Ok(None) => BookMeta::default(),
            Err(_) => {
                stats.failed += 1;
                BookMeta::default()
            }
        };
        let hint = parse(&p.name, parent_name(&p.path).as_deref(), order);
        let (title, title_src) = match (&embedded.title, &hint.title) {
            (Some(t), _) => (Some(t.clone()), Some("embedded")),
            (None, Some(t)) => (Some(t.clone()), Some("filename")),
            _ => (None, None),
        };
        let (author, author_src) = match (&embedded.author, &hint.author) {
            (Some(a), _) => (Some(a.clone()), Some("embedded")),
            (None, Some(a)) => (Some(a.clone()), Some("filename")),
            _ => (None, None),
        };
        let (year, year_src) = match (embedded.year, hint.year) {
            (Some(y), _) => (Some(y), Some("embedded")),
            (None, Some(y)) => (Some(y), Some("filename")),
            _ => (None, None),
        };
        if embedded.is_scan == Some(true) {
            stats.scan_pdfs += 1;
        }
        batch.begin()?;
        store.conn().execute(
            UPSERT,
            rusqlite::params![
                p.id,
                title,
                author,
                embedded.isbn,
                embedded.subject,
                embedded.language,
                year,
                format.as_str(),
                embedded.pages,
                embedded.is_scan,
                embedded.notes.join(","),
                title_src,
                author_src,
                year_src,
                hint.folder,
                p.size,
                p.mtime
            ],
        )?;
        batch.wrote()?;
        stats.read += 1;
        progress(stats.read);
    }
    batch.commit()?;
    Ok(stats)
}
