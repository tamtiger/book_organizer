//! Scan hardening: extension filter, canonical/overlapping roots, carry-over query plan,
//! offline roots and the list of unreadable files.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use bo_core::control::ScanControl;
use bo_core::scanner::{ScanOptions, scan};
use bo_core::service::{AssignDto, SelectionDto, Service, SuggestionFilterDto, TagDto};
use bo_core::settings::Settings;
use bo_core::store::Store;
use bo_core::testing::DirRecycler;

struct Env {
    tmp: tempfile::TempDir,
    svc: Service,
}

fn env() -> Env {
    let tmp = tempfile::tempdir().unwrap();
    let bin = DirRecycler::new(tmp.path().join("bin")).unwrap();
    let svc = Service::new(tmp.path().join("bo.db"), Arc::new(bin));
    Env { tmp, svc }
}

impl Env {
    fn dir(&self, name: &str) -> PathBuf {
        let p = self.tmp.path().join(name);
        fs::create_dir_all(&p).unwrap();
        p
    }
    fn store(&self) -> Store {
        Store::open(&self.tmp.path().join("bo.db")).unwrap()
    }
    fn scan(&self, roots: &[PathBuf]) -> bo_core::service::ScanResultDto {
        self.svc.scan(roots, &[], &ScanControl::new(), &mut |_| {}).unwrap()
    }
    fn count(&self, sql: &str) -> i64 {
        self.store().conn().query_row(sql, [], |r| r.get(0)).unwrap()
    }
    fn set_extensions(&self, exts: &[&str]) {
        let mut s = self.svc.settings().unwrap();
        s.scan_extensions = exts.iter().map(|e| e.to_string()).collect();
        self.svc.save_settings(&s).unwrap();
    }
}

fn w(root: &Path, name: &str, data: &[u8]) {
    let p = root.join(name);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, data).unwrap();
}

fn all_selections(e: &Env) -> Vec<SelectionDto> {
    e.svc
        .groups()
        .unwrap()
        .iter()
        .map(|g| SelectionDto {
            group_id: g.id.clone(),
            delete_ids: g
                .members
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != g.keep_index)
                .map(|(_, m)| m.id)
                .collect(),
        })
        .collect()
}

// ---------------------------------------------------------------- ac-1: extension filter

#[test]
fn non_book_files_are_not_indexed_or_grouped() {
    let e = env();
    let root = e.dir("lib");
    for n in [
        "a/cover.jpg",
        "b/cover.jpg",
        "a/setup.exe",
        "b/setup.exe",
        "a/metadata.opf",
        "b/metadata.opf",
    ] {
        w(&root, n, &vec![7u8; 5000]);
    }
    w(&root, "a/Book.pdf", &vec![1u8; 6000]);
    w(&root, "b/Book.PDF", &vec![1u8; 6000]);
    let r = e.scan(std::slice::from_ref(&root));
    assert_eq!(r.files_seen, 2, "only the two PDFs (upper-case extension too)");
    let gs = e.svc.groups().unwrap();
    assert_eq!(gs.len(), 1);
    assert!(gs[0].members.iter().all(|m| m.ext == "pdf"));
    assert_eq!(e.count("SELECT COUNT(*) FROM files"), 2);
}

#[test]
fn old_settings_json_without_the_field_loads_with_defaults() {
    let e = env();
    let store = e.store();
    store
        .conn()
        .execute(
            "INSERT INTO settings (key, value) VALUES ('app', ?1)",
            [r#"{"preferredRoots":[],"formatOrder":["epub","pdf","mobi"],"nameThreshold":0.85,"sizePct":2.0,"maxBlock":300,"thresholdHigh":0.8,"thresholdLow":0.5,"destRoot":"","watchMinutes":0}"#],
        )
        .unwrap();
    let s = Settings::load(&store).unwrap();
    assert_eq!(s.scan_extensions, ["pdf", "epub", "mobi", "azw3", "djvu", "chm"]);
    assert_eq!(e.svc.settings().unwrap().scan_extensions, s.scan_extensions);
}

#[test]
fn validate_rejects_empty_and_bad_extensions() {
    let ok = Settings::default();
    assert!(ok.validate().is_ok());
    let bad = |v: Vec<String>| {
        let s = Settings {
            scan_extensions: v,
            ..Settings::default()
        };
        s.validate().unwrap_err()
    };
    for v in [
        vec![],
        vec!["".to_string()],
        vec!["p df".to_string()],
        vec![".pdf".to_string()],
        vec!["pdf/".to_string()],
        vec!["abcdefghi".to_string()],
        vec!["tiếng".to_string()],
        (0..31).map(|i| format!("e{i}")).collect(),
    ] {
        let msg = bad(v);
        assert!(!msg.is_empty() && !msg.contains(":\\"), "{msg}");
    }
}

#[test]
fn save_settings_normalises_extensions() {
    let e = env();
    let mut s = e.svc.settings().unwrap();
    s.scan_extensions = vec![".PDF".into(), " Txt ".into(), "pdf".into()];
    let saved = e.svc.save_settings(&s).unwrap();
    assert_eq!(saved.scan_extensions, ["pdf", "txt"]);
    assert_eq!(e.svc.settings().unwrap().scan_extensions, ["pdf", "txt"]);
    s.scan_extensions = vec![];
    assert_eq!(e.svc.save_settings(&s).unwrap_err().code, "bad_settings");
}

#[test]
fn txt_and_docx_are_indexed_when_enabled() {
    let e = env();
    let root = e.dir("lib");
    w(&root, "n.txt", b"note");
    w(&root, "d.docx", b"word");
    w(&root, "b.pdf", b"pdf!");
    assert_eq!(e.scan(std::slice::from_ref(&root)).files_seen, 1);
    e.set_extensions(&["pdf", "txt", "docx"]);
    assert_eq!(e.scan(std::slice::from_ref(&root)).files_seen, 3);
    assert_eq!(e.count("SELECT COUNT(*) FROM files WHERE ext IN ('txt','docx')"), 2);
}

#[test]
fn empty_scanner_filter_means_no_filter() {
    let e = env();
    let root = e.dir("lib");
    w(&root, "x.jpg", b"img");
    let mut store = e.store();
    let s = scan(
        &mut store,
        &[root],
        &ScanOptions::default(),
        &ScanControl::new(),
        &mut |_| {},
    )
    .unwrap();
    assert_eq!(s.files_seen, 1);
}

// ---------------------------------------------------------------- ac-2: narrower filter purges rows

#[test]
fn rescanning_with_a_narrower_filter_removes_rows_but_keeps_files_and_data() {
    let e = env();
    let root = e.dir("lib");
    w(&root, "a.pdf", &vec![1u8; 4000]);
    w(&root, "b.txt", &vec![2u8; 4000]);
    e.set_extensions(&["pdf", "txt"]);
    e.scan(std::slice::from_ref(&root));
    assert_eq!(e.count("SELECT COUNT(*) FROM files"), 2);
    {
        let store = e.store();
        let id: i64 = store
            .conn()
            .query_row("SELECT id FROM files WHERE ext='pdf'", [], |r| r.get(0))
            .unwrap();
        store
            .conn()
            .execute("UPDATE book_meta SET notes = 'giữ' WHERE file_id = ?1", [id])
            .unwrap();
    }
    let hash_before: Vec<u8> = e
        .store()
        .conn()
        .query_row("SELECT hash_head FROM files WHERE ext='pdf'", [], |r| r.get(0))
        .unwrap();
    e.set_extensions(&["pdf"]);
    e.scan(std::slice::from_ref(&root));
    assert_eq!(e.count("SELECT COUNT(*) FROM files"), 1);
    assert_eq!(e.count("SELECT COUNT(*) FROM files WHERE ext='txt'"), 0);
    assert!(
        root.join("b.txt").exists() && root.join("a.pdf").exists(),
        "disk untouched"
    );
    let hash_after: Vec<u8> = e
        .store()
        .conn()
        .query_row("SELECT hash_head FROM files WHERE ext='pdf'", [], |r| r.get(0))
        .unwrap();
    assert_eq!(hash_before, hash_after);
    assert_eq!(e.count("SELECT COUNT(*) FROM book_meta WHERE notes='giữ'"), 1);
}

// ---------------------------------------------------------------- ac-3: canonical / overlapping roots

fn scenario_overlap(e: &Env) -> (PathBuf, PathBuf) {
    let outer = e.dir("outer");
    let other = e.dir("other");
    w(&outer, "sub/Book.pdf", &vec![9u8; 50_000]);
    w(&other, "Book copy.pdf", &vec![9u8; 50_000]);
    (outer, other)
}

#[test]
fn nested_roots_give_one_row_per_physical_file() {
    let e = env();
    let (outer, other) = scenario_overlap(&e);
    let sub = outer.join("sub");
    e.scan(&[outer.clone(), sub, other]);
    assert_eq!(e.count("SELECT COUNT(*) FROM files"), 2);
    assert_eq!(e.count("SELECT COUNT(*) FROM roots"), 2);
    let gs = e.svc.groups().unwrap();
    assert_eq!(gs.len(), 1);
    assert_eq!(gs[0].members.len(), 2);
    let paths: std::collections::HashSet<_> = gs[0].members.iter().map(|m| m.path.to_lowercase()).collect();
    assert_eq!(paths.len(), 2);
    let plan = e.svc.preview(&all_selections(&e)).unwrap();
    assert_eq!(plan.planned_count, 1);
    assert_eq!(plan.reclaimable_bytes, 50_000);
}

#[test]
fn scanning_child_root_after_parent_folds_overlapping_parent_rows() {
    let e = env();
    let outer = e.dir("outer");
    let sub = outer.join("sub");
    w(&sub, "Book.pdf", &vec![9u8; 50_000]);
    w(&outer, "Book copy.pdf", &vec![9u8; 50_000]);
    e.scan(std::slice::from_ref(&outer));
    assert_eq!(e.count("SELECT COUNT(*) FROM files"), 2);
    assert_eq!(e.svc.groups().unwrap()[0].members.len(), 2);

    e.scan(std::slice::from_ref(&sub));
    assert_eq!(
        e.count("SELECT COUNT(*) FROM files"),
        2,
        "the old parent row of the same file must be folded, not duplicated"
    );
    let groups = e.svc.groups().unwrap();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].members.len(), 2);
    let plan = e.svc.preview(&all_selections(&e)).unwrap();
    assert_eq!((plan.planned_count, plan.reclaimable_bytes), (1, 50_000));
}

#[test]
fn same_folder_spelled_three_ways_is_one_root() {
    let e = env();
    let (outer, other) = scenario_overlap(&e);
    let x = outer.join("sub");
    let with_slash = PathBuf::from(format!("{}\\", x.display()));
    let upper = PathBuf::from(x.display().to_string().to_uppercase());
    e.scan(&[x.clone(), with_slash, upper, other]);
    assert_eq!(e.count("SELECT COUNT(*) FROM roots"), 2);
    assert_eq!(e.count("SELECT COUNT(*) FROM files"), 2);
    assert_eq!(e.svc.groups().unwrap()[0].members.len(), 2);
    let plan = e.svc.preview(&all_selections(&e)).unwrap();
    assert_eq!((plan.planned_count, plan.reclaimable_bytes), (1, 50_000));
}

#[test]
fn rescanning_with_other_spelling_reuses_the_root_row() {
    let e = env();
    let x = e.dir("x");
    w(&x, "a.pdf", b"aaaa");
    e.scan(std::slice::from_ref(&x));
    e.scan(&[PathBuf::from(format!("{}\\", x.display()))]);
    e.scan(&[PathBuf::from(x.display().to_string().to_uppercase())]);
    assert_eq!(e.count("SELECT COUNT(*) FROM roots"), 1);
    assert_eq!(e.count("SELECT COUNT(*) FROM files"), 1);
}

#[test]
fn old_db_with_overlapping_roots_is_cleaned_after_a_scan() {
    let e = env();
    let (outer, _other) = scenario_overlap(&e);
    let sub = outer.join("sub");
    // two separate scans reproduce a database written by the old version
    e.scan(std::slice::from_ref(&sub));
    let sub_id: i64 = e.count("SELECT id FROM roots");
    assert_eq!(e.count("SELECT COUNT(*) FROM files"), 1);
    {
        let store = e.store();
        let fid: i64 = store
            .conn()
            .query_row("SELECT id FROM files", [], |r| r.get(0))
            .unwrap();
        store
            .conn()
            .execute("UPDATE book_meta SET notes = 'giữ' WHERE file_id = ?1", [fid])
            .unwrap();
    }
    e.scan(std::slice::from_ref(&outer));
    assert_eq!(e.count("SELECT COUNT(*) FROM roots"), 1);
    assert_eq!(e.count(&format!("SELECT COUNT(*) FROM roots WHERE id = {sub_id}")), 0);
    assert_eq!(e.count("SELECT COUNT(*) FROM files"), 1);
    assert_eq!(
        e.count("SELECT COUNT(*) FROM book_meta WHERE notes='giữ'"),
        1,
        "user data moves to the surviving row"
    );
}

#[test]
fn overlapping_root_fold_keeps_secondary_tags() {
    let e = env();
    let outer = e.dir("outer");
    let sub = outer.join("sub");
    w(&sub, "Book.pdf", &vec![9u8; 50_000]);
    e.scan(std::slice::from_ref(&sub));
    let fid: i64 = e.count("SELECT id FROM files");
    let primary = e.svc.add_topic("Chính", None, &[]).unwrap().id;
    let extra = e.svc.add_topic("Phụ", None, &[]).unwrap().id;
    e.svc
        .assign(&AssignDto {
            file_ids: vec![fid],
            topic_id: Some(primary),
            remember: None,
        })
        .unwrap();
    e.svc
        .tag_files(&TagDto {
            file_ids: vec![fid],
            topic_id: extra,
            add: true,
        })
        .unwrap();
    e.scan(std::slice::from_ref(&outer));
    let page = e
        .svc
        .suggestions(&SuggestionFilterDto {
            limit: 100,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].topic_id, Some(primary));
    assert_eq!(
        page.items[0].tag_ids,
        vec![extra],
        "thẻ phụ không bị xóa khi gộp root cũ"
    );
}

#[test]
fn old_db_with_case_duplicate_roots_is_cleaned_after_a_scan() {
    let e = env();
    let x = e.dir("x");
    w(&x, "a.pdf", b"aaaa");
    e.scan(std::slice::from_ref(&x));
    {
        // a second row for the same folder in another spelling, as the old scanner made
        let store = e.store();
        let upper = x.display().to_string().to_uppercase();
        store
            .conn()
            .execute("INSERT INTO roots (path) VALUES (?1)", [upper.as_str()])
            .unwrap();
        let rid: i64 = store.conn().last_insert_rowid();
        store
            .conn()
            .execute(
                "INSERT INTO files (root_id,path,name_nfc,size,mtime,ext,last_seen_run) VALUES (?1,?2,'a.pdf',4,0,'pdf',1)",
                rusqlite::params![rid, format!("{upper}\\a.pdf")],
            )
            .unwrap();
    }
    assert_eq!(e.count("SELECT COUNT(*) FROM files"), 2);
    e.scan(std::slice::from_ref(&x));
    assert_eq!(e.count("SELECT COUNT(*) FROM roots"), 1);
    assert_eq!(e.count("SELECT COUNT(*) FROM files"), 1);
}

// ---------------------------------------------------------------- ac-4: carry-over query plan and speed

#[test]
fn carry_over_query_plan_uses_the_identity_index() {
    let e = env();
    let root = e.dir("lib");
    w(&root, "a.pdf", b"aaaa");
    e.scan(std::slice::from_ref(&root));
    let sql = bo_core::scanner::carry_over_sql();
    let store = e.store();
    let mut st = store.conn().prepare(&format!("EXPLAIN QUERY PLAN {sql}")).unwrap();
    let plan: Vec<String> = st
        .query_map(rusqlite::params![1, "x", 1], |r| r.get::<_, String>(3))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let text = plan.join("\n");
    assert!(text.contains("files_identity"), "{text}");
    assert!(!text.contains("files_size"), "{text}");
}

/// SQLite virtual-machine steps a scan of `n` same-size files takes: a count of work, not of
/// seconds, so a slow disk or antivirus cannot make the test red.
fn scan_steps(n: usize) -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("lib");
    for i in 0..n {
        let mut data = format!("book {i:06}").into_bytes();
        data.resize(400, (i % 251) as u8);
        let dir = root.join(format!("d{}", i % 20));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(format!("b{i}.pdf")), data).unwrap();
    }
    let mut store = Store::open(&tmp.path().join("bo.db")).unwrap();
    let ticks = Arc::new(AtomicU64::new(0));
    let t = ticks.clone();
    store
        .conn_mut()
        .progress_handler(
            100,
            Some(move || {
                t.fetch_add(1, Ordering::Relaxed);
                false
            }),
        )
        .unwrap();
    scan(
        &mut store,
        &[root],
        &ScanOptions::default(),
        &ScanControl::new(),
        &mut |_| {},
    )
    .unwrap();
    store.conn_mut().progress_handler(100, None::<fn() -> bool>).unwrap();
    ticks.load(Ordering::Relaxed)
}

#[test]
fn scanning_many_same_size_files_is_not_quadratic() {
    // Work per file must not grow with the number of files: doubling the files may at most
    // about double the steps (a scan of all same-size candidates per new path would quadruple).
    let small = scan_steps(500);
    let big = scan_steps(1000);
    eprintln!("steps: 500 files {small}, 1000 files {big}");
    assert!(small > 0);
    assert!(
        big * 10 < small * 10 * 5 / 2,
        "steps grew faster than linear: {small} -> {big}"
    );
}

#[test]
fn renamed_file_keeps_its_hash() {
    let e = env();
    let root = e.dir("lib");
    w(&root, "old.pdf", &vec![5u8; 20_000]);
    w(&root, "twin.pdf", &vec![5u8; 20_000]);
    e.scan(std::slice::from_ref(&root));
    assert_eq!(
        e.count("SELECT COUNT(*) FROM files WHERE hash_head IS NOT NULL"),
        2,
        "same-size files are hashed"
    );
    fs::rename(root.join("old.pdf"), root.join("new.pdf")).unwrap();
    let mut store = e.store();
    scan(
        &mut store,
        &[root],
        &ScanOptions::default(),
        &ScanControl::new(),
        &mut |_| {},
    )
    .unwrap();
    let head: Option<Vec<u8>> = store
        .conn()
        .query_row("SELECT hash_head FROM files WHERE name_nfc = 'new.pdf'", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert!(head.is_some(), "hash carried over to the renamed row");
}

// ---------------------------------------------------------------- ac-5: offline roots

fn two_roots(e: &Env) -> (PathBuf, PathBuf) {
    let r1 = e.dir("r1");
    let r2 = e.dir("r2");
    w(&r1, "a.pdf", &vec![3u8; 30_000]);
    w(&r2, "b.pdf", &vec![3u8; 30_000]);
    w(&r2, "only.pdf", &vec![4u8; 1000]);
    (r1, r2)
}

#[test]
fn missing_root_is_skipped_when_another_is_online() {
    let e = env();
    let (r1, r2) = two_roots(&e);
    let r = e.scan(&[r1.clone(), r2.clone()]);
    assert!(r.offline_roots.is_empty());
    assert_eq!(e.count("SELECT COUNT(*) FROM roots WHERE online = 1"), 2);
    let gone = e.tmp.path().join("r2_gone");
    fs::rename(&r2, &gone).unwrap();
    let r = e.scan(&[r1.clone(), r2.clone()]);
    assert_eq!(r.status, "completed");
    assert_eq!(r.offline_roots.len(), 1);
    assert!(
        r.offline_roots[0].to_lowercase().ends_with("r2"),
        "{:?}",
        r.offline_roots
    );
    // rows of the offline root are kept
    assert_eq!(e.count("SELECT COUNT(*) FROM files"), 3);
    assert_eq!(e.count("SELECT COUNT(*) FROM roots WHERE online = 0"), 1);
    assert_eq!(e.count("SELECT COUNT(*) FROM roots WHERE online = 1"), 1);
    // back online
    fs::rename(&gone, &r2).unwrap();
    let r = e.scan(&[r1, r2]);
    assert!(r.offline_roots.is_empty());
    assert_eq!(e.count("SELECT COUNT(*) FROM roots WHERE online = 1"), 2);
}

#[test]
fn all_roots_offline_is_still_an_error() {
    let e = env();
    let missing = e.tmp.path().join("nope");
    let err = e
        .svc
        .scan(std::slice::from_ref(&missing), &[], &ScanControl::new(), &mut |_| {})
        .unwrap_err();
    assert_eq!(err.code, "root_not_found");
    assert_eq!(
        Service::check_roots(std::slice::from_ref(&missing)).unwrap_err().code,
        "root_not_found"
    );
    let ok = e.dir("ok");
    assert!(Service::check_roots(&[missing, ok]).is_ok());
    assert_eq!(Service::check_roots(&[]).unwrap_err().code, "no_roots");
}

#[test]
fn preview_and_apply_block_files_of_an_offline_root() {
    let e = env();
    let (r1, r2) = two_roots(&e);
    e.scan(&[r1.clone(), r2.clone()]);
    let sels = all_selections(&e);
    assert_eq!(sels.len(), 1);
    // delete the copy that lives in r2: pick it explicitly
    let g = &e.svc.groups().unwrap()[0];
    let in_r2 = g
        .members
        .iter()
        .find(|m| m.path.to_lowercase().contains("r2"))
        .unwrap()
        .id;
    let sel = vec![SelectionDto {
        group_id: g.id.clone(),
        delete_ids: vec![in_r2],
    }];
    assert_eq!(e.svc.preview(&sel).unwrap().planned_count, 1);
    fs::rename(&r2, e.tmp.path().join("r2_gone")).unwrap();
    e.scan(&[r1, r2]);
    let p = e.svc.preview(&sel).unwrap();
    assert_eq!((p.planned_count, p.blocked_count), (0, 1));
    assert_eq!(p.ops[0].block_reason.as_deref(), Some("root_offline"));
    let a = e.svc.apply(&sel, &ScanControl::new()).unwrap();
    assert_eq!((a.done, a.blocked), (0, 1));
}

#[test]
fn move_plan_blocks_files_of_an_offline_root() {
    let e = env();
    let (r1, r2) = two_roots(&e);
    e.scan(&[r1.clone(), r2.clone()]);
    let id: i64 = e.count("SELECT id FROM files WHERE path LIKE '%only.pdf'");
    e.store()
        .conn()
        .execute("UPDATE roots SET online = 0 WHERE path LIKE '%r2'", [])
        .unwrap();
    let dest = e.tmp.path().join("dest").join("only.pdf");
    let plan = e
        .svc
        .preview_move_to(&[bo_core::service::MoveToDto {
            file_id: id,
            to: dest.display().to_string(),
        }])
        .unwrap();
    assert_eq!(plan.blocked_count, 1);
    assert_eq!(plan.ops[0].reason.as_deref(), Some("root_offline"));
}

// ---------------------------------------------------------------- ac-6: scan errors

#[test]
fn scan_errors_lists_unreadable_files_sorted_and_limited() {
    use std::os::windows::fs::OpenOptionsExt;
    let e = env();
    let root = e.dir("lib");
    w(&root, "b_locked.pdf", b"bbbb");
    w(&root, "a_locked.pdf", b"aaaa");
    w(&root, "ok.pdf", b"okok");
    let _h1 = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(root.join("b_locked.pdf"))
        .unwrap();
    let _h2 = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(root.join("a_locked.pdf"))
        .unwrap();
    let r = e.scan(std::slice::from_ref(&root));
    assert!(r.errors >= 2, "{r:?}");
    let errs = e.svc.scan_errors(10).unwrap();
    assert_eq!(errs.len(), 2);
    assert!(errs[0].path.ends_with("a_locked.pdf") && errs[1].path.ends_with("b_locked.pdf"));
    assert!(errs.iter().all(|x| x.reason == "locked"));
    assert_eq!(e.svc.scan_errors(1).unwrap().len(), 1);
    assert_eq!(e.svc.scan_errors(0).unwrap().len(), 0);
}

#[test]
fn scan_errors_is_empty_without_errors() {
    let e = env();
    let root = e.dir("lib");
    w(&root, "ok.pdf", b"okok");
    e.scan(std::slice::from_ref(&root));
    assert!(e.svc.scan_errors(10).unwrap().is_empty());
}
