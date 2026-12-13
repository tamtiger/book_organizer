use bo_core::store::{SCHEMA_VERSION, Store, StoreError};

fn table_names(s: &Store) -> Vec<String> {
    let mut stmt = s
        .conn()
        .prepare("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name")
        .unwrap();
    stmt.query_map([], |r| r.get::<_, String>(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn open_creates_current_schema_and_core_tables() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("bo.db");
    let s = Store::open(&db).unwrap();
    assert_eq!(s.schema_version(), SCHEMA_VERSION);
    let v: u32 = s.conn().query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
    assert_eq!(v, SCHEMA_VERSION);
    let tables = table_names(&s);
    for t in ["files", "roots", "scan_runs"] {
        assert!(tables.contains(&t.to_string()), "thiếu bảng {t}: {tables:?}");
    }
}

#[test]
fn reopen_keeps_existing_data() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("bo.db");
    {
        let s = Store::open(&db).unwrap();
        s.conn()
            .execute("INSERT INTO roots (path, volume_id) VALUES ('X', 'ABCD')", [])
            .unwrap();
    }
    let s = Store::open(&db).unwrap();
    let n: i64 = s
        .conn()
        .query_row("SELECT COUNT(*) FROM roots", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 1);
    assert_eq!(s.schema_version(), SCHEMA_VERSION);
}

#[test]
fn newer_schema_is_rejected_and_the_file_is_left_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("future.db");
    {
        let c = rusqlite::Connection::open(&db).unwrap();
        c.execute_batch("CREATE TABLE future (x); PRAGMA user_version = 99;")
            .unwrap();
    }
    let before = std::fs::read(&db).unwrap();
    match Store::open(&db) {
        Err(StoreError::NewerSchema { found, supported }) => {
            assert_eq!((found, supported), (99, SCHEMA_VERSION));
        }
        other => panic!("kỳ vọng NewerSchema, nhận {:?}", other.map(|_| ())),
    }
    assert_eq!(std::fs::read(&db).unwrap(), before, "DB mới hơn không được bị sửa");
}

#[test]
fn files_table_has_the_columns_the_scanner_needs() {
    let s = Store::open_in_memory().unwrap();
    let mut stmt = s.conn().prepare("PRAGMA table_info(files)").unwrap();
    let cols: Vec<String> = stmt
        .query_map([], |r| r.get::<_, String>(1))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    for c in [
        "root_id",
        "path",
        "name_nfc",
        "size",
        "mtime",
        "ext",
        "volume_id",
        "file_id",
        "link_count",
        "flags",
        "status",
        "error_reason",
        "hash_head",
        "hash_tail",
        "hash_full",
        "last_seen_run",
    ] {
        assert!(cols.contains(&c.to_string()), "thiếu cột {c}: {cols:?}");
    }
}
