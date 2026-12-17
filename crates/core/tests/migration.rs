use bo_core::store::{MIGRATION_V1, SCHEMA_VERSION, Store, StoreError};

fn make_v1(path: &std::path::Path) {
    let c = rusqlite::Connection::open(path).unwrap();
    c.execute_batch(&format!("BEGIN; {MIGRATION_V1} PRAGMA user_version = 1; COMMIT;"))
        .unwrap();
    c.execute("INSERT INTO roots (path, volume_id) VALUES ('R', 'V')", [])
        .unwrap();
    c.execute(
        "INSERT INTO files (root_id, path, name_nfc, size, mtime) VALUES (1, 'R\\a.pdf', 'a.pdf', 5, 7)",
        [],
    )
    .unwrap();
}

fn tables(s: &Store) -> Vec<String> {
    let mut st = s
        .conn()
        .prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")
        .unwrap();
    st.query_map([], |r| r.get::<_, String>(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn v1_database_is_upgraded_in_place_and_keeps_its_data() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("bo.db");
    make_v1(&db);
    let s = Store::open(&db).unwrap();
    assert_eq!(s.schema_version(), SCHEMA_VERSION);
    let t = tables(&s);
    for name in [
        "batches",
        "ops",
        "files",
        "roots",
        "scan_runs",
        "settings",
        "dismissals",
    ] {
        assert!(t.contains(&name.to_string()), "thiếu {name}: {t:?}");
    }
    let (n, size): (i64, i64) = s
        .conn()
        .query_row("SELECT COUNT(*), MAX(size) FROM files", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    assert_eq!((n, size), (1, 5));
}

#[test]
fn v2_database_reopens_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("bo.db");
    {
        let s = Store::open(&db).unwrap();
        s.conn()
            .execute("INSERT INTO batches (created_at, status) VALUES ('t', 'planned')", [])
            .unwrap();
    }
    let s = Store::open(&db).unwrap();
    assert_eq!(s.schema_version(), SCHEMA_VERSION);
    let n: i64 = s
        .conn()
        .query_row("SELECT COUNT(*) FROM batches", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 1);
}

#[test]
fn ops_table_has_the_journal_columns() {
    let s = Store::open_in_memory().unwrap();
    let mut st = s.conn().prepare("PRAGMA table_info(ops)").unwrap();
    let cols: Vec<String> = st
        .query_map([], |r| r.get::<_, String>(1))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    for c in [
        "batch_id",
        "seq",
        "kind",
        "path",
        "group_hash",
        "pre_size",
        "pre_mtime",
        "state",
        "reason",
    ] {
        assert!(cols.contains(&c.to_string()), "thiếu cột {c}: {cols:?}");
    }
}

#[test]
fn database_newer_than_current_is_still_rejected_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("f.db");
    {
        let c = rusqlite::Connection::open(&db).unwrap();
        c.execute_batch(&format!(
            "CREATE TABLE future (x); PRAGMA user_version = {};",
            SCHEMA_VERSION + 1
        ))
        .unwrap();
    }
    let before = std::fs::read(&db).unwrap();
    assert!(matches!(
        Store::open(&db),
        Err(StoreError::NewerSchema { found, supported }) if found == SCHEMA_VERSION + 1 && supported == SCHEMA_VERSION
    ));
    assert_eq!(std::fs::read(&db).unwrap(), before);
}

#[test]
fn v2_database_with_data_is_upgraded_without_losing_rows() {
    use bo_core::store::MIGRATION_V2;
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("bo.db");
    {
        let c = rusqlite::Connection::open(&db).unwrap();
        c.execute_batch(&format!(
            "BEGIN; {MIGRATION_V1} {MIGRATION_V2} PRAGMA user_version = 2; COMMIT;"
        ))
        .unwrap();
        c.execute("INSERT INTO roots (path) VALUES ('R')", []).unwrap();
        for i in 0..3 {
            c.execute(
                "INSERT INTO files (root_id, path, name_nfc, size, mtime) VALUES (1, ?1, 'x', 5, 7)",
                [format!("R\\{i}.pdf")],
            )
            .unwrap();
        }
    }
    let s = Store::open(&db).unwrap();
    assert_eq!(s.schema_version(), SCHEMA_VERSION);
    let (n, null_ctime): (i64, i64) = s
        .conn()
        .query_row("SELECT COUNT(*), SUM(ctime IS NULL) FROM files", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    assert_eq!(
        (n, null_ctime),
        (3, 3),
        "dòng cũ giữ nguyên, ctime còn NULL cho tới lần quét sau"
    );
    s.conn()
        .execute("INSERT INTO settings (key, value) VALUES ('k', 'v')", [])
        .unwrap();
    s.conn()
        .execute("INSERT INTO dismissals (key) VALUES ('g')", [])
        .unwrap();
}

#[test]
fn v8_database_with_ops_gains_the_bin_window_columns_and_keeps_its_rows() {
    use bo_core::store::{
        MIGRATION_V2, MIGRATION_V3, MIGRATION_V4, MIGRATION_V5, MIGRATION_V6, MIGRATION_V7, MIGRATION_V8,
    };
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("bo.db");
    {
        let c = rusqlite::Connection::open(&db).unwrap();
        c.execute_batch(&format!(
            "BEGIN; {MIGRATION_V1} {MIGRATION_V2} {MIGRATION_V3} {MIGRATION_V4} {MIGRATION_V5} {MIGRATION_V6} {MIGRATION_V7} {MIGRATION_V8} PRAGMA user_version = 8; COMMIT;"
        ))
        .unwrap();
        c.execute("INSERT INTO batches (created_at, status) VALUES ('1', 'done')", [])
            .unwrap();
        c.execute(
            "INSERT INTO ops (batch_id, seq, kind, path, pre_size, pre_mtime, state) VALUES (1, 0, 'delete', 'C:\\x.pdf', 5, 7, 'done')",
            [],
        )
        .unwrap();
    }
    let s = Store::open(&db).unwrap();
    assert_eq!(s.schema_version(), SCHEMA_VERSION);
    let (path, state, started, ended): (String, String, Option<i64>, Option<i64>) = s
        .conn()
        .query_row("SELECT path, state, started_at, ended_at FROM ops", [], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })
        .unwrap();
    assert_eq!(
        (path.as_str(), state.as_str(), started, ended),
        ("C:\\x.pdf", "done", None, None)
    );
}
