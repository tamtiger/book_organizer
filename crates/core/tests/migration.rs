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
        "classification_exclusions",
        "file_tags",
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
fn v9_database_with_duplicate_file_rows_is_folded_without_losing_user_data() {
    use bo_core::service::{Service, SuggestionFilterDto};
    use bo_core::store::{
        MIGRATION_V2, MIGRATION_V3, MIGRATION_V4, MIGRATION_V5, MIGRATION_V6, MIGRATION_V7, MIGRATION_V8, MIGRATION_V9,
    };
    use bo_core::testing::DirRecycler;
    use std::sync::Arc;

    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("bo.db");
    {
        let c = rusqlite::Connection::open(&db).unwrap();
        c.execute_batch(&format!(
            "BEGIN; {MIGRATION_V1} {MIGRATION_V2} {MIGRATION_V3} {MIGRATION_V4} {MIGRATION_V5} {MIGRATION_V6} {MIGRATION_V7} {MIGRATION_V8} {MIGRATION_V9} PRAGMA user_version = 9; COMMIT;"
        ))
        .unwrap();
        c.execute(
            "INSERT INTO topics (id, name, keywords, position) VALUES (1, 'T', '', 0)",
            [],
        )
        .unwrap();
        c.execute_batch(
            "INSERT INTO roots (id, path) VALUES (1, 'D:\\Lib'), (2, 'd:\\lib');
             INSERT INTO files (id, root_id, path, name_nfc, size, mtime, ext, status) VALUES
               (1, 1, 'D:\\Lib\\Book.pdf', 'Book.pdf', 5, 7, 'pdf', 'ok'),
               (2, 2, 'd:\\lib\\book.PDF', 'book.PDF', 5, 7, 'pdf', 'ok'),
               (3, 1, 'D:\\Lib\\Other.pdf', 'Other.pdf', 6, 8, 'pdf', 'ok');
             INSERT INTO assignments (file_id, topic_id, created_at) VALUES (1, 1, '100');
             INSERT INTO book_meta (file_id, notes, format, size, mtime) VALUES (2, 'ghi chú', 'pdf', 5, 7);",
        )
        .unwrap();
        c.execute("UPDATE files SET hash_full = X'ABCD' WHERE id = 2", [])
            .unwrap();
    }
    let s = Store::open(&db).unwrap();
    assert_eq!(s.schema_version(), SCHEMA_VERSION);
    let n: i64 = s
        .conn()
        .query_row("SELECT COUNT(*) FROM files", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 2, "hai dòng cùng đường dẫn được gộp thành một");
    let (assigned, notes, hash): (i64, Option<String>, Option<Vec<u8>>) = s
        .conn()
        .query_row(
            "SELECT (SELECT COUNT(*) FROM assignments WHERE file_id = 1),
                    (SELECT notes FROM book_meta WHERE file_id = 1),
                    (SELECT hash_full FROM files WHERE id = 1)",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert_eq!(assigned, 1, "assignment được giữ trên dòng sống sót");
    assert_eq!(notes.as_deref(), Some("ghi chú"), "notes được gộp sang dòng sống sót");
    assert_eq!(
        hash.as_deref(),
        Some(&[0xABu8, 0xCDu8][..]),
        "hash được chép sang dòng sống sót"
    );
    let (excluded, tags): (i64, i64) = s
        .conn()
        .query_row(
            "SELECT (SELECT COUNT(*) FROM classification_exclusions), (SELECT COUNT(*) FROM file_tags)",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!((excluded, tags), (0, 0));
    drop(s);
    let svc = Service::new(db, Arc::new(DirRecycler::new(dir.path().join("bin")).unwrap()));
    let page = svc
        .suggestions(&SuggestionFilterDto {
            limit: 500,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(page.total, 2, "Phân loại chỉ còn một dòng cho mỗi file");
}

#[test]
fn v10_database_gains_new_template_keywords_without_losing_custom_ones() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("bo.db");
    {
        let s = Store::open(&db).unwrap();
        s.conn()
            .execute_batch(
                "INSERT INTO topics (id, name, parent_id, keywords, position) VALUES
                   (1, 'Văn học', NULL, 'văn học,từ khóa riêng', 0),
                   (2, 'Kinh tế - Quản trị', NULL, 'kinh doanh', 1),
                   (3, 'Thể loại truyện', NULL, '', 2),
                   (4, 'Tiên hiệp', 3, 'tu tiên,từ khóa riêng', 0),
                   (5, 'Chủ đề của tôi', NULL, 'của tôi', 3),
                   (6, 'Thiếu nhi', NULL, '', 4),
                   (7, 'Manga - Comic', NULL, '', 5),
                   (8, 'Tâm lý - Kỹ năng sống', NULL, '', 6);",
            )
            .unwrap();
    }
    {
        let c = rusqlite::Connection::open(&db).unwrap();
        c.execute_batch("PRAGMA user_version = 10;").unwrap();
    }
    let s = Store::open(&db).unwrap();
    assert_eq!(s.schema_version(), SCHEMA_VERSION);
    let kw = |id: i64| -> Vec<String> {
        let raw: String = s
            .conn()
            .query_row("SELECT keywords FROM topics WHERE id = ?1", [id], |r| r.get(0))
            .unwrap();
        raw.split(',').map(String::from).collect()
    };
    let van = kw(1);
    assert!(van.contains(&"từ khóa riêng".to_string()), "{van:?}");
    assert!(van.contains(&"truyện".to_string()), "{van:?}");
    assert!(kw(2).contains(&"bđs".to_string()));
    assert!(kw(4).contains(&"từ khóa riêng".to_string()));
    assert_eq!(kw(5), vec!["của tôi".to_string()], "chủ đề người dùng không bị đụng");
    let len = van.len();
    drop(s);
    let s = Store::open(&db).unwrap();
    let raw: String = s
        .conn()
        .query_row("SELECT keywords FROM topics WHERE id = 1", [], |r| r.get(0))
        .unwrap();
    assert_eq!(raw.split(',').count(), len, "mở lại không nhân đôi từ khóa");
}

#[test]
fn v11_database_gains_child_topics_source_and_reclassifies_legacy_assignments() {
    use bo_core::store::{
        MIGRATION_V1, MIGRATION_V2, MIGRATION_V3, MIGRATION_V4, MIGRATION_V5, MIGRATION_V6, MIGRATION_V7, MIGRATION_V8,
        MIGRATION_V9, MIGRATION_V10,
    };
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("bo.db");
    {
        let c = rusqlite::Connection::open(&db).unwrap();
        c.execute_batch(&format!(
            "BEGIN; {MIGRATION_V1} {MIGRATION_V2} {MIGRATION_V3} {MIGRATION_V4} {MIGRATION_V5} {MIGRATION_V6} {MIGRATION_V7} {MIGRATION_V8} {MIGRATION_V9} {MIGRATION_V10} PRAGMA user_version = 11; COMMIT;"
        ))
        .unwrap();
        c.execute("INSERT INTO roots (id, path) VALUES (1, 'D:\\Lib')", [])
            .unwrap();
        c.execute_batch(
            "INSERT INTO topics (id, name, parent_id, keywords, position) VALUES
               (1, 'Văn học', NULL, 'văn học,thơ,truyện', 0),
               (2, 'Kinh tế - Quản trị', NULL, 'kinh tế,chứng khoán', 1),
               (3, 'Thiếu nhi', NULL, 'thiếu nhi', 2),
               (4, 'Công nghệ thông tin - Lập trình', NULL, 'lập trình', 3),
               (5, 'Khoa học - Toán học', NULL, 'khoa học,toán', 4),
               (6, 'Khác', NULL, '', 5),
               (7, 'Chủ đề riêng', NULL, 'riêng', 6),
               (8, 'Thể loại truyện', NULL, '', 7),
               (9, 'Linh dị - Kinh dị', 8, 'linh dị,kinh dị', 0),
               (10, 'Y học - Sức khỏe', NULL, 'y học,sức khỏe', 8);
             INSERT INTO files (id, root_id, path, name_nfc, size, mtime, ext, status) VALUES
               (1, 1, 'D:\\Lib\\bao-hiem.pdf', 'bao-hiem.pdf', 10, 1, 'pdf', 'ok'),
               (2, 1, 'D:\\Lib\\stine.epub', 'stine.epub', 10, 1, 'epub', 'ok'),
               (3, 1, 'D:\\Lib\\chung-khoan.pdf', 'chung-khoan.pdf', 10, 1, 'pdf', 'ok'),
               (4, 1, 'D:\\Lib\\sach-cua-toi.pdf', 'sach-cua-toi.pdf', 10, 1, 'pdf', 'ok'),
               (5, 1, 'D:\\Lib\\tho.pdf', 'tho.pdf', 10, 1, 'pdf', 'ok');
             INSERT INTO book_meta (file_id, title, author, subject, format, folder_hint, size, mtime) VALUES
               (1, 'Cẩm nang bảo hiểm nhân thọ', NULL, NULL, 'pdf', 'Other', 10, 1),
               (2, '[Những chuyện kì bí] Chúng từ phương Đông tới', 'R. L. Stine', 'Thieu nhi', 'epub', 'Những Chuyện Kỳ Bí', 10, 1),
               (3, 'hop dong mo tk chung khoan vndirect', NULL, NULL, 'pdf', 'Docs', 10, 1),
               (4, 'Sách của tôi', 'Tôi', NULL, 'pdf', 'Other', 10, 1),
               (5, 'Phương pháp thở', 'Bác sĩ', NULL, 'pdf', 'Y Học, Sức Khỏe', 10, 1);
             INSERT INTO assignments (file_id, topic_id, created_at) VALUES
               (1, 1, '100'), (2, 3, '100'), (3, 2, '100'), (4, 1, '100'), (5, 1, '100');
             INSERT INTO file_tags (file_id, topic_id, created_at) VALUES
               (1, 8, '100'), (4, 7, '100');",
        )
        .unwrap();
    }
    let s = Store::open(&db).unwrap();
    assert_eq!(s.schema_version(), SCHEMA_VERSION);
    let topic_id = |name: &str| -> i64 {
        s.conn()
            .query_row("SELECT id FROM topics WHERE name = ?1", [name], |r| r.get(0))
            .unwrap()
    };
    let child_parent: Option<i64> = s
        .conn()
        .query_row(
            "SELECT parent_id FROM topics WHERE name = 'Đầu tư - Chứng khoán'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(child_parent, Some(topic_id("Kinh tế - Quản trị")));
    let assigned: Vec<(i64, String, String)> = {
        let mut st = s
            .conn()
            .prepare(
                "SELECT a.file_id, t.name, a.source FROM assignments a JOIN topics t ON t.id = a.topic_id ORDER BY a.file_id",
            )
            .unwrap();
        st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    };
    assert_eq!(
        assigned,
        vec![
            (
                1,
                "Tài chính - Ngân hàng - Bảo hiểm".to_string(),
                "template".to_string()
            ),
            (2, "Linh dị - Kinh dị".to_string(), "template".to_string()),
            (3, "Đầu tư - Chứng khoán".to_string(), "template".to_string()),
            (4, "Văn học".to_string(), "manual".to_string()),
            (5, "Y học - Sức khỏe".to_string(), "template".to_string()),
        ]
    );
    let tags: Vec<(i64, i64)> = {
        let mut st = s
            .conn()
            .prepare("SELECT file_id, topic_id FROM file_tags ORDER BY file_id, topic_id")
            .unwrap();
        st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    };
    assert_eq!(
        tags,
        vec![(4, 7)],
        "tag của assignment cũ bị phân loại lại được tính lại; assignment manual giữ tag"
    );
    let cols: Vec<String> = {
        let mut st = s.conn().prepare("PRAGMA table_info(assignments)").unwrap();
        st.query_map([], |r| r.get::<_, String>(1))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    };
    assert!(cols.contains(&"source".to_string()));
}

#[test]
fn v12_database_reclassifies_template_assignments_but_keeps_manual_ones() {
    use bo_core::store::{
        MIGRATION_V1, MIGRATION_V2, MIGRATION_V3, MIGRATION_V4, MIGRATION_V5, MIGRATION_V6, MIGRATION_V7, MIGRATION_V8,
        MIGRATION_V9, MIGRATION_V10,
    };
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("bo.db");
    {
        let c = rusqlite::Connection::open(&db).unwrap();
        c.execute_batch(&format!(
            "BEGIN; {MIGRATION_V1} {MIGRATION_V2} {MIGRATION_V3} {MIGRATION_V4} {MIGRATION_V5} {MIGRATION_V6} {MIGRATION_V7} {MIGRATION_V8} {MIGRATION_V9} {MIGRATION_V10} PRAGMA user_version = 11; COMMIT;"
        ))
        .unwrap();
        c.execute("INSERT INTO roots (id, path) VALUES (1, 'D:\\Lib')", [])
            .unwrap();
        c.execute_batch(
            "INSERT INTO topics (id, name, parent_id, keywords, position) VALUES
               (1, 'Văn học', NULL, 'văn học,truyện,truyện ngắn', 0),
               (2, 'Kinh tế - Quản trị', NULL, 'kinh tế', 1),
               (3, 'Thiếu nhi', NULL, 'thiếu nhi', 2),
               (4, 'Công nghệ thông tin - Lập trình', NULL, 'lập trình', 3),
               (5, 'Khoa học - Toán học', NULL, 'khoa học', 4),
               (6, 'Khác', NULL, '', 5),
               (7, 'Thể loại truyện', NULL, '', 6),
               (8, 'Trinh thám', 7, 'trinh thám,thám tử,phá án,mystery,detective', 0);
             INSERT INTO files (id, root_id, path, name_nfc, size, mtime, ext, status) VALUES
               (1, 1, 'D:\\Lib\\vet-tay.epub', 'vet-tay.epub', 10, 1, 'epub', 'ok'),
               (2, 1, 'D:\\Lib\\manual.pdf', 'manual.pdf', 10, 1, 'pdf', 'ok');
             INSERT INTO book_meta (file_id, title, author, subject, format, folder_hint, size, mtime) VALUES
               (1, 'Vết Tay Trên Trần', 'Phạm Cao Củng', 'Tập truyện ngắn', 'epub', 'Thám tử Kỳ Phát', 10, 1),
               (2, 'Sách riêng', 'Tôi', NULL, 'pdf', 'Other', 10, 1);
             INSERT INTO assignments (file_id, topic_id, created_at) VALUES
               (1, 1, '100'), (2, 1, '100');",
        )
        .unwrap();
    }
    let s = Store::open(&db).unwrap();
    assert_eq!(s.schema_version(), SCHEMA_VERSION);
    let rows: Vec<(i64, String, String)> = {
        let mut st = s
            .conn()
            .prepare(
                "SELECT a.file_id, t.name, a.source FROM assignments a JOIN topics t ON t.id = a.topic_id ORDER BY a.file_id",
            )
            .unwrap();
        st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    };
    assert_eq!(
        rows,
        vec![
            (1, "Trinh thám".to_string(), "template".to_string()),
            (2, "Văn học".to_string(), "manual".to_string()),
        ]
    );
}

#[test]
fn v13_database_removes_tags_derived_only_from_subject_and_keeps_other_tags() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("bo.db");
    {
        let s = Store::open(&db).unwrap();
        s.conn()
            .execute_batch(
                "INSERT INTO roots (id, path) VALUES (1, 'D:\\Lib');
                 INSERT INTO topics (id, name, parent_id, keywords, position) VALUES
                   (1, 'Văn học', NULL, 'văn học,truyện,truyện ngắn', 0),
                   (2, 'Kinh tế - Quản trị', NULL, 'kinh tế', 1),
                   (3, 'Thiếu nhi', NULL, 'thiếu nhi', 2),
                   (4, 'Công nghệ thông tin - Lập trình', NULL, 'lập trình', 3),
                   (5, 'Khoa học - Toán học', NULL, 'khoa học', 4),
                   (6, 'Khác', NULL, '', 5),
                   (7, 'Thể loại truyện', NULL, '', 6),
                   (8, 'Trinh thám', 7, 'trinh thám,thám tử,phạm cao củng', 0),
                   (9, 'Truyện ngắn - Tản văn', 1, 'truyện ngắn,tản văn,bút ký,tạp văn', 0);
                 INSERT INTO files (id, root_id, path, name_nfc, size, mtime, ext, status) VALUES
                   (1, 1, 'D:\\Lib\\vet.epub', 'vet.epub', 10, 1, 'epub', 'ok');
                 INSERT INTO book_meta (file_id, title, author, subject, format, folder_hint, size, mtime) VALUES
                   (1, 'Vết Tay Trên Trần', 'Phạm Cao Củng', 'Tập truyện ngắn', 'epub', 'Thám tử Kỳ Phát', 10, 1);
                 INSERT INTO assignments (file_id, topic_id, created_at, source) VALUES (1, 8, '100', 'template');
                 INSERT INTO file_tags (file_id, topic_id, created_at) VALUES (1, 9, '100'), (1, 2, '100');",
            )
            .unwrap();
    }
    {
        let c = rusqlite::Connection::open(&db).unwrap();
        c.execute_batch("PRAGMA user_version = 13;").unwrap();
    }
    let s = Store::open(&db).unwrap();
    assert_eq!(s.schema_version(), SCHEMA_VERSION);
    let tags: Vec<(i64, i64)> = {
        let mut st = s
            .conn()
            .prepare("SELECT file_id, topic_id FROM file_tags ORDER BY file_id, topic_id")
            .unwrap();
        st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    };
    assert_eq!(
        tags,
        vec![(1, 2)],
        "thẻ Truyện ngắn - Tản văn sinh từ subject bị gỡ; thẻ khác được giữ"
    );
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

#[test]
fn v14_database_keeps_every_assignment_and_its_source() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("bo.db");
    drop(Store::open(&db).unwrap());
    {
        let c = rusqlite::Connection::open(&db).unwrap();
        c.execute_batch(
            "ALTER TABLE assignments DROP COLUMN batch;
             ALTER TABLE file_tags DROP COLUMN batch;
             INSERT INTO roots (id, path) VALUES (1, 'D:\\Lib');
             INSERT INTO topics (id, name, parent_id, keywords, position) VALUES (1, 'Khác', NULL, '', 0);
             INSERT INTO files (id, root_id, path, name_nfc, size, mtime, ext, status) VALUES
               (1, 1, 'D:\\Lib\\a.epub', 'a.epub', 1, 1, 'epub', 'ok'),
               (2, 1, 'D:\\Lib\\b.epub', 'b.epub', 1, 1, 'epub', 'ok');
             INSERT INTO assignments (file_id, topic_id, created_at, source) VALUES
               (1, 1, '100', 'template'), (2, 1, '100', 'manual');
             PRAGMA user_version = 14;",
        )
        .unwrap();
    }
    let s = Store::open(&db).unwrap();
    assert_eq!(s.schema_version(), SCHEMA_VERSION);
    let rows: Vec<(i64, String, Option<i64>)> = {
        let mut st = s
            .conn()
            .prepare("SELECT file_id, source, batch FROM assignments ORDER BY file_id")
            .unwrap();
        st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    };
    assert_eq!(rows, vec![(1, "template".into(), None), (2, "manual".into(), None)]);
}
