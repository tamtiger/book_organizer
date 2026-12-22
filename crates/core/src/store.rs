//! SQLite store with a versioned schema (`PRAGMA user_version`).

use std::fmt;
use std::path::Path;

use rusqlite::Connection;

/// Schema version this build understands.
pub const SCHEMA_VERSION: u32 = 16;

#[derive(Debug)]
pub enum StoreError {
    /// The DB was written by a newer app; it is left untouched.
    NewerSchema {
        found: u32,
        supported: u32,
    },
    Sqlite(rusqlite::Error),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::NewerSchema { found, supported } => {
                write!(f, "DB có schema v{found} mới hơn bản app hỗ trợ (v{supported})")
            }
            StoreError::Sqlite(e) => write!(f, "lỗi SQLite: {e}"),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<rusqlite::Error> for StoreError {
    fn from(e: rusqlite::Error) -> Self {
        StoreError::Sqlite(e)
    }
}

pub type Result<T> = std::result::Result<T, StoreError>;

/// Folders a move batch had to create, so undoing it can take away the ones left empty.
const MIGRATION_V16: &str = "CREATE TABLE IF NOT EXISTS batch_dirs (
    batch_id INTEGER NOT NULL,
    path TEXT NOT NULL,
    PRIMARY KEY (batch_id, path)
);";

pub const MIGRATION_V1: &str = "
CREATE TABLE roots (
    id        INTEGER PRIMARY KEY,
    path      TEXT NOT NULL UNIQUE,
    volume_id TEXT,
    online    INTEGER NOT NULL DEFAULT 1
);
CREATE TABLE scan_runs (
    id          INTEGER PRIMARY KEY,
    started_at  TEXT NOT NULL,
    finished_at TEXT,
    status      TEXT NOT NULL
);
CREATE TABLE files (
    id            INTEGER PRIMARY KEY,
    root_id       INTEGER NOT NULL REFERENCES roots(id),
    path          TEXT NOT NULL,
    name_nfc      TEXT NOT NULL,
    size          INTEGER NOT NULL,
    mtime         INTEGER NOT NULL,
    ext           TEXT NOT NULL DEFAULT '',
    volume_id     TEXT,
    file_id       TEXT,
    link_count    INTEGER NOT NULL DEFAULT 1,
    flags         INTEGER NOT NULL DEFAULT 0,
    status        TEXT NOT NULL DEFAULT 'ok',
    error_reason  TEXT,
    hash_head     BLOB,
    hash_tail     BLOB,
    hash_full     BLOB,
    last_seen_run INTEGER,
    UNIQUE (root_id, path)
);
CREATE INDEX files_size ON files(size);
CREATE INDEX files_identity ON files(volume_id, file_id);
CREATE INDEX files_hash_full ON files(hash_full);
";

/// v2: write-ahead journal for apply/undo (batches of delete operations).
pub const MIGRATION_V2: &str = "
CREATE TABLE batches (
    id         INTEGER PRIMARY KEY,
    created_at TEXT NOT NULL,
    status     TEXT NOT NULL
);
CREATE TABLE ops (
    id         INTEGER PRIMARY KEY,
    batch_id   INTEGER NOT NULL REFERENCES batches(id),
    seq        INTEGER NOT NULL,
    kind       TEXT NOT NULL DEFAULT 'delete',
    path       TEXT NOT NULL,
    group_hash BLOB,
    volume_id  TEXT,
    pre_size   INTEGER NOT NULL,
    pre_mtime  INTEGER NOT NULL,
    state      TEXT NOT NULL,
    reason     TEXT,
    UNIQUE (batch_id, seq)
);
CREATE INDEX ops_batch_state ON ops(batch_id, state);
";

pub const MIGRATION_V3: &str = "
ALTER TABLE files ADD COLUMN ctime INTEGER;
CREATE TABLE settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
CREATE TABLE dismissals (
    key TEXT PRIMARY KEY
);
";

pub const MIGRATION_V4: &str = "
CREATE TABLE book_meta (
    file_id     INTEGER PRIMARY KEY REFERENCES files(id) ON DELETE CASCADE,
    title       TEXT,
    author      TEXT,
    isbn        TEXT,
    subject     TEXT,
    language    TEXT,
    year        INTEGER,
    format      TEXT NOT NULL,
    pages       INTEGER,
    is_scan     INTEGER,
    notes       TEXT NOT NULL DEFAULT '',
    title_src   TEXT,
    author_src  TEXT,
    year_src    TEXT,
    folder_hint TEXT,
    size        INTEGER NOT NULL,
    mtime       INTEGER NOT NULL
);
CREATE INDEX book_meta_author ON book_meta(author);
";

pub const MIGRATION_V5: &str = "
CREATE TABLE topics (
    id        INTEGER PRIMARY KEY,
    name      TEXT NOT NULL,
    parent_id INTEGER REFERENCES topics(id),
    keywords  TEXT NOT NULL DEFAULT '',
    position  INTEGER NOT NULL DEFAULT 0
);
CREATE UNIQUE INDEX topics_name ON topics(COALESCE(parent_id, 0), name COLLATE NOCASE);
CREATE TABLE topic_rules (
    id       INTEGER PRIMARY KEY,
    kind     TEXT NOT NULL,
    pattern  TEXT NOT NULL,
    topic_id INTEGER NOT NULL REFERENCES topics(id) ON DELETE CASCADE,
    UNIQUE (kind, pattern)
);
CREATE TABLE assignments (
    file_id    INTEGER PRIMARY KEY REFERENCES files(id) ON DELETE CASCADE,
    topic_id   INTEGER NOT NULL REFERENCES topics(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL
);
CREATE INDEX assignments_topic ON assignments(topic_id);
";

pub const MIGRATION_V6: &str = "
ALTER TABLE ops ADD COLUMN dest TEXT;
";

pub const MIGRATION_V7: &str = "
CREATE TABLE rename_rulesets (
    id         INTEGER PRIMARY KEY,
    name       TEXT NOT NULL UNIQUE COLLATE NOCASE,
    rules_json TEXT NOT NULL,
    created_at TEXT NOT NULL
);
";

/// The scan run that first saw each file (NULL for files from before this version).
pub const MIGRATION_V8: &str = "
ALTER TABLE files ADD COLUMN first_run INTEGER;
";

/// When each delete op started and finished (Unix seconds), so Recycle Bin lookups can be bound
/// to the op's own time window. NULL for ops from before this version (looked up without a window).
pub const MIGRATION_V9: &str = "
ALTER TABLE ops ADD COLUMN started_at INTEGER;
ALTER TABLE ops ADD COLUMN ended_at INTEGER;
";

/// Classification exclusions and secondary topic tags. The duplicate file rows left by older
/// scanners are folded in Rust right after this batch, inside the same transaction.
pub const MIGRATION_V10: &str = "
CREATE TABLE classification_exclusions (
    id         INTEGER PRIMARY KEY,
    path       TEXT NOT NULL,
    path_key   TEXT NOT NULL UNIQUE,
    is_folder  INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL
);
CREATE TABLE file_tags (
    file_id    INTEGER NOT NULL REFERENCES files(id) ON DELETE CASCADE,
    topic_id   INTEGER NOT NULL REFERENCES topics(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    PRIMARY KEY (file_id, topic_id)
);
CREATE INDEX file_tags_topic ON file_tags(topic_id);
";

pub struct Store {
    conn: Connection,
}

impl Store {
    pub fn open(path: &Path) -> Result<Store> {
        let conn = Connection::open(path)?;
        Self::init(conn, true)
    }

    pub fn open_in_memory() -> Result<Store> {
        Self::init(Connection::open_in_memory()?, false)
    }

    fn init(conn: Connection, persistent: bool) -> Result<Store> {
        // Check the version before any write (even journal_mode writes the file).
        let found: u32 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if found > SCHEMA_VERSION {
            return Err(StoreError::NewerSchema {
                found,
                supported: SCHEMA_VERSION,
            });
        }
        conn.busy_timeout(std::time::Duration::from_secs(30))?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        if persistent {
            conn.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(()))?;
        }
        for (version, sql) in [
            (1u32, MIGRATION_V1),
            (2, MIGRATION_V2),
            (3, MIGRATION_V3),
            (4, MIGRATION_V4),
            (5, MIGRATION_V5),
            (6, MIGRATION_V6),
            (7, MIGRATION_V7),
            (8, MIGRATION_V8),
            (9, MIGRATION_V9),
        ] {
            if found < version {
                conn.execute_batch(&format!("BEGIN; {sql} PRAGMA user_version = {version}; COMMIT;"))?;
            }
        }
        if found < 10 {
            let tx = conn.unchecked_transaction()?;
            tx.execute_batch(MIGRATION_V10)?;
            crate::scanner_roots::dedupe_duplicate_file_rows(&tx)?;
            tx.execute_batch("PRAGMA user_version = 10;")?;
            tx.commit()?;
        }
        if found < 11 {
            let tx = conn.unchecked_transaction()?;
            crate::service_classify::refresh_template_keywords(&tx)?;
            tx.execute_batch("PRAGMA user_version = 11;")?;
            tx.commit()?;
        }
        if found < 12 {
            let tx = conn.unchecked_transaction()?;
            crate::service_classify::migrate_v12(&tx)?;
            tx.execute_batch("PRAGMA user_version = 12;")?;
            tx.commit()?;
        }
        if found < 13 {
            let tx = conn.unchecked_transaction()?;
            crate::service_classify::migrate_v13(&tx)?;
            tx.execute_batch("PRAGMA user_version = 13;")?;
            tx.commit()?;
        }
        if found < 14 {
            let tx = conn.unchecked_transaction()?;
            crate::service_classify::migrate_v14(&tx)?;
            tx.execute_batch("PRAGMA user_version = 14;")?;
            tx.commit()?;
        }
        if found < 15 {
            let tx = conn.unchecked_transaction()?;
            add_batch_columns(&tx)?;
            tx.execute_batch("PRAGMA user_version = 15;")?;
            tx.commit()?;
        }
        if found < 16 {
            let tx = conn.unchecked_transaction()?;
            tx.execute_batch(MIGRATION_V16)?;
            tx.execute_batch("PRAGMA user_version = 16;")?;
            tx.commit()?;
        }
        Ok(Store { conn })
    }

    pub fn conn(&self) -> &Connection {
        &self.conn
    }

    /// Mutable access for tests that install SQLite hooks (for example to count commits).
    #[doc(hidden)]
    pub fn conn_mut(&mut self) -> &mut Connection {
        &mut self.conn
    }

    pub fn schema_version(&self) -> u32 {
        self.conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap_or(0)
    }
}

/// Schema v15: which bulk acceptance of suggestions wrote a row, so that one can be taken back.
/// Only missing columns are added, so running it again changes nothing.
fn add_batch_columns(conn: &Connection) -> Result<()> {
    for table in ["assignments", "file_tags"] {
        let present: i64 = conn.query_row(
            &format!("SELECT COUNT(*) FROM pragma_table_info('{table}') WHERE name = 'batch'"),
            [],
            |r| r.get(0),
        )?;
        if present == 0 {
            conn.execute_batch(&format!("ALTER TABLE {table} ADD COLUMN batch INTEGER;"))?;
        }
    }
    Ok(())
}

/// Rows per commit when a long job writes one row at a time (hashing, metadata).
pub(crate) const BATCH_ROWS: u32 = 500;
/// A batch that stays open longer than this is committed, so other writers are not kept waiting.
const BATCH_MAX_AGE: std::time::Duration = std::time::Duration::from_secs(1);

/// Groups many small writes into few transactions: one commit (one fsync) per `BATCH_ROWS` rows,
/// per `BATCH_MAX_AGE`, or when the caller asks. Whatever was written before an error or a cancel
/// is committed on `commit`/drop (each row is a complete, valid result on its own).
pub(crate) struct WriteBatch<'a> {
    conn: &'a Connection,
    opened: Option<std::time::Instant>,
    rows: u32,
}

impl<'a> WriteBatch<'a> {
    pub(crate) fn new(conn: &'a Connection) -> Self {
        WriteBatch {
            conn,
            opened: None,
            rows: 0,
        }
    }

    /// Call before each write: opens the transaction on first use.
    pub(crate) fn begin(&mut self) -> Result<()> {
        if self.opened.is_none() {
            self.conn.execute_batch("BEGIN")?;
            self.opened = Some(std::time::Instant::now());
        }
        Ok(())
    }

    /// Call after each successful write: commits when the batch is full or old.
    pub(crate) fn wrote(&mut self) -> Result<()> {
        self.rows += 1;
        if self.rows >= BATCH_ROWS || self.opened.is_some_and(|t| t.elapsed() >= BATCH_MAX_AGE) {
            self.commit()?;
        }
        Ok(())
    }

    pub(crate) fn commit(&mut self) -> Result<()> {
        if self.opened.take().is_some() {
            self.rows = 0;
            self.conn.execute_batch("COMMIT")?;
        }
        Ok(())
    }
}

impl Drop for WriteBatch<'_> {
    fn drop(&mut self) {
        let _ = self.commit();
    }
}
