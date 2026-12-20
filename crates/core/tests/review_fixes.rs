//! Review fixes (core): filtered rows keep user data (R1), `absorb_old_roots` per row (R2), one
//! Unicode case rule for roots (R3), forgetting offline roots (R6), `scan_errors` of the last scan
//! (R11) and `child_path` at a drive root (R13).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use bo_core::control::ScanControl;
use bo_core::scanner_roots::{absorb_old_roots, mark_offline, upsert_root};
use bo_core::service::Service;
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

fn assign(e: &Env, ext_or_name: &str, topic: &str) {
    let store = e.store();
    let c = store.conn();
    c.execute("INSERT OR IGNORE INTO topics (name) VALUES (?1)", [topic])
        .unwrap();
    let tid: i64 = c
        .query_row("SELECT id FROM topics WHERE name = ?1", [topic], |r| r.get(0))
        .unwrap();
    let fid: i64 = c
        .query_row("SELECT id FROM files WHERE name_nfc = ?1", [ext_or_name], |r| r.get(0))
        .unwrap();
    c.execute(
        "INSERT INTO assignments (file_id, topic_id, created_at) VALUES (?1, ?2, '0')",
        [fid, tid],
    )
    .unwrap();
}

// ---------------------------------------------------------------- R1: filtered rows

#[test]
fn rows_outside_the_filter_with_a_topic_are_kept_hidden_and_come_back() {
    let e = env();
    let root = e.dir("lib");
    w(&root, "a.pdf", &vec![1u8; 4000]);
    w(&root, "b.txt", &vec![2u8; 4000]);
    w(&root, "b2.txt", &vec![2u8; 4000]); // duplicate of b.txt
    w(&root, "plain.txt", &vec![3u8; 3000]); // no user data
    e.set_extensions(&["pdf", "txt"]);
    e.scan(std::slice::from_ref(&root));
    assert_eq!(
        e.svc.groups().unwrap().len(),
        1,
        "b.txt and b2.txt are a duplicate group"
    );
    assign(&e, "b.txt", "Văn học");
    assign(&e, "b2.txt", "Văn học");

    e.set_extensions(&["pdf"]);
    e.scan(std::slice::from_ref(&root));
    // user data kept, rows hidden
    assert_eq!(
        e.count("SELECT COUNT(*) FROM files WHERE status = 'filtered' AND ext = 'txt'"),
        2
    );
    assert_eq!(e.count("SELECT COUNT(*) FROM assignments"), 2);
    // no user data: purged as before
    assert_eq!(e.count("SELECT COUNT(*) FROM files WHERE name_nfc = 'plain.txt'"), 0);
    // disk untouched
    assert!(root.join("b.txt").exists() && root.join("b2.txt").exists() && root.join("plain.txt").exists());
    // hidden from every listing
    assert!(
        e.svc.groups().unwrap().is_empty(),
        "filtered rows are not duplicate groups"
    );
    assert!(e.svc.similar_groups().unwrap().groups.is_empty());
    assert!(e.svc.scan_errors(10).unwrap().is_empty());
    assert_eq!(
        e.svc.groups().unwrap().iter().map(|g| g.members.len()).sum::<usize>(),
        0
    );

    // enabling the extension again restores the rows with their topics
    e.set_extensions(&["pdf", "txt"]);
    e.scan(std::slice::from_ref(&root));
    assert_eq!(e.count("SELECT COUNT(*) FROM files WHERE status = 'filtered'"), 0);
    assert_eq!(
        e.count("SELECT COUNT(*) FROM files WHERE ext = 'txt' AND status = 'ok'"),
        3
    );
    assert_eq!(e.count("SELECT COUNT(*) FROM assignments"), 2, "topics intact");
    assert_eq!(e.svc.groups().unwrap().len(), 1);
}

#[test]
fn filtered_row_with_notes_is_kept_and_a_deleted_file_is_not() {
    let e = env();
    let root = e.dir("lib");
    w(&root, "a.pdf", &vec![1u8; 4000]);
    w(&root, "n.txt", &vec![2u8; 4000]);
    w(&root, "gone.txt", &vec![4u8; 4000]);
    e.set_extensions(&["pdf", "txt"]);
    e.scan(std::slice::from_ref(&root));
    {
        let store = e.store();
        let n = store
            .conn()
            .execute(
                "UPDATE book_meta SET notes = 'giữ' WHERE file_id IN (SELECT id FROM files WHERE ext = 'txt')",
                [],
            )
            .unwrap();
        assert_eq!(n, 2, "both txt rows have metadata");
    }
    fs::remove_file(root.join("gone.txt")).unwrap();
    e.set_extensions(&["pdf"]);
    e.scan(std::slice::from_ref(&root));
    assert_eq!(
        e.count("SELECT COUNT(*) FROM files WHERE name_nfc = 'n.txt' AND status = 'filtered'"),
        1
    );
    assert_eq!(
        e.count("SELECT COUNT(*) FROM files WHERE name_nfc = 'gone.txt'"),
        0,
        "file gone from disk"
    );
    assert_eq!(e.count("SELECT COUNT(*) FROM book_meta WHERE notes = 'giữ'"), 1);
}

#[test]
fn filtered_rows_are_not_planned_or_moved() {
    let e = env();
    let root = e.dir("lib");
    w(&root, "a.pdf", &vec![1u8; 4000]);
    w(&root, "b.txt", &vec![2u8; 4000]);
    e.set_extensions(&["pdf", "txt"]);
    e.scan(std::slice::from_ref(&root));
    assign(&e, "b.txt", "T");
    let fid: i64 = e.count("SELECT id FROM files WHERE name_nfc = 'b.txt'");
    e.set_extensions(&["pdf"]);
    e.scan(std::slice::from_ref(&root));
    let to = e.tmp.path().join("dest").join("b.txt").to_string_lossy().into_owned();
    let plan = e
        .svc
        .preview_move_to(&[bo_core::service::MoveToDto { file_id: fid, to }])
        .unwrap();
    assert_eq!(plan.planned_count, 0, "a hidden row is blocked: {plan:?}");
}

// ---------------------------------------------------------------- R2: absorb per row

fn mem_with_topic() -> (Store, i64) {
    let store = Store::open_in_memory().unwrap();
    store
        .conn()
        .execute("INSERT INTO topics (name) VALUES ('T')", [])
        .unwrap();
    let t = store.conn().last_insert_rowid();
    (store, t)
}

fn add_root(s: &Store, path: &str) -> i64 {
    s.conn()
        .execute("INSERT INTO roots (path) VALUES (?1)", [path])
        .unwrap();
    s.conn().last_insert_rowid()
}

fn add_file(s: &Store, root: i64, path: &str, topic: Option<i64>) -> i64 {
    let ext = path.rsplit('.').next().unwrap();
    s.conn()
        .execute(
            "INSERT INTO files (root_id,path,name_nfc,size,mtime,ext,last_seen_run) VALUES (?1,?2,'x',4,0,?3,1)",
            rusqlite::params![root, path, ext],
        )
        .unwrap();
    let id = s.conn().last_insert_rowid();
    if let Some(t) = topic {
        s.conn()
            .execute(
                "INSERT INTO assignments (file_id, topic_id, created_at) VALUES (?1, ?2, '0')",
                [id, t],
            )
            .unwrap();
    }
    id
}

fn scalar(s: &Store, sql: &str) -> i64 {
    s.conn().query_row(sql, [], |r| r.get(0)).unwrap()
}

#[test]
fn absorb_keeps_old_rows_under_an_unreadable_subfolder() {
    let (s, t) = mem_with_topic();
    let old = add_root(&s, r"D:\Lib\x");
    let new = add_root(&s, r"D:\Lib");
    let ok_old = add_file(&s, old, r"D:\Lib\x\ok.pdf", Some(t));
    let bad_old = add_file(&s, old, r"D:\Lib\x\bad\a.pdf", Some(t));
    let ok_new = add_file(&s, new, r"D:\Lib\x\ok.pdf", None);
    let protected = vec![r"D:\Lib\x\bad".to_string()];
    absorb_old_roots(s.conn(), &[(new, r"D:\Lib".to_string())], &protected, &[]).unwrap();
    // the readable row moved its topic to the surviving row and is gone
    assert_eq!(
        scalar(&s, &format!("SELECT COUNT(*) FROM files WHERE id = {ok_old}")),
        0
    );
    assert_eq!(
        scalar(
            &s,
            &format!("SELECT COUNT(*) FROM assignments WHERE file_id = {ok_new}")
        ),
        1
    );
    // the row under the unreadable folder, its topic and its root stay
    assert_eq!(
        scalar(&s, &format!("SELECT COUNT(*) FROM files WHERE id = {bad_old}")),
        1
    );
    assert_eq!(
        scalar(
            &s,
            &format!("SELECT COUNT(*) FROM assignments WHERE file_id = {bad_old}")
        ),
        1
    );
    assert_eq!(scalar(&s, &format!("SELECT COUNT(*) FROM roots WHERE id = {old}")), 1);
}

#[test]
fn absorb_drops_the_old_root_when_everything_was_read() {
    let (s, t) = mem_with_topic();
    let old = add_root(&s, r"D:\Lib\x");
    let new = add_root(&s, r"D:\Lib");
    add_file(&s, old, r"D:\Lib\x\ok.pdf", Some(t));
    add_file(&s, old, r"D:\Lib\x\deleted.pdf", None); // not on disk any more
    let ok_new = add_file(&s, new, r"D:\Lib\x\ok.pdf", None);
    absorb_old_roots(s.conn(), &[(new, r"D:\Lib".to_string())], &[], &[]).unwrap();
    assert_eq!(scalar(&s, &format!("SELECT COUNT(*) FROM roots WHERE id = {old}")), 0);
    assert_eq!(
        scalar(&s, &format!("SELECT COUNT(*) FROM files WHERE root_id = {old}")),
        0
    );
    assert_eq!(
        scalar(
            &s,
            &format!("SELECT COUNT(*) FROM assignments WHERE file_id = {ok_new}")
        ),
        1
    );
}

// ---------------------------------------------------------------- R3: one Unicode case rule

#[test]
fn root_spelling_with_vietnamese_capitals_is_one_root() {
    let s = Store::open_in_memory().unwrap();
    let (id1, kept) = upsert_root(s.conn(), Path::new(r"D:\Đại học"), None).unwrap();
    let (id2, kept2) = upsert_root(s.conn(), Path::new(r"d:\đại học"), None).unwrap();
    assert_eq!(id1, id2, "same folder, other letter case");
    assert_eq!(kept, kept2, "the first spelling is kept");
    assert_eq!(scalar(&s, "SELECT COUNT(*) FROM roots"), 1);
    mark_offline(s.conn(), &[PathBuf::from(r"D:\ĐẠI HỌC")]).unwrap();
    assert_eq!(scalar(&s, "SELECT online FROM roots"), 0);
}

#[test]
fn absorb_pairs_rows_whose_paths_differ_only_by_unicode_case() {
    let (s, t) = mem_with_topic();
    let old = add_root(&s, r"D:\Đại học");
    let new = add_root(&s, r"d:\đại học");
    let old_row = add_file(&s, old, r"D:\Đại học\a.pdf", Some(t));
    let new_row = add_file(&s, new, r"d:\đại học\a.pdf", None);
    absorb_old_roots(s.conn(), &[(new, r"d:\đại học".to_string())], &[], &[]).unwrap();
    assert_eq!(
        scalar(&s, &format!("SELECT COUNT(*) FROM files WHERE id = {old_row}")),
        0
    );
    assert_eq!(
        scalar(
            &s,
            &format!("SELECT COUNT(*) FROM assignments WHERE file_id = {new_row}")
        ),
        1,
        "the topic moved to the surviving row"
    );
    assert_eq!(scalar(&s, "SELECT COUNT(*) FROM roots"), 1);
}

// ---------------------------------------------------------------- R6: forget a gone root

fn two_roots(e: &Env) -> (PathBuf, PathBuf) {
    let r1 = e.dir("r1");
    let r2 = e.dir("r2");
    w(&r1, "a.pdf", &vec![3u8; 30_000]);
    w(&r2, "b.pdf", &vec![3u8; 30_000]);
    (r1, r2)
}

#[test]
fn forget_root_removes_only_an_offline_roots_rows() {
    let e = env();
    let (r1, r2) = two_roots(&e);
    e.scan(&[r1.clone(), r2.clone()]);
    assert_eq!(e.svc.groups().unwrap().len(), 1);
    assign(&e, "b.pdf", "Giữ");
    let gone = e.tmp.path().join("r2_gone");
    fs::rename(&r2, &gone).unwrap();
    e.scan(&[r1.clone(), r2.clone()]);
    let roots = e.svc.roots().unwrap();
    assert_eq!(roots.len(), 2);
    let ghost = roots.iter().find(|r| !r.online).expect("offline root listed");
    let live = roots.iter().find(|r| r.online).unwrap();
    // an online root cannot be forgotten
    assert_eq!(e.svc.forget_root(live.id).unwrap_err().code, "root_online");
    assert_eq!(e.svc.forget_root(9999).unwrap_err().code, "unknown_root");
    assert_eq!(
        e.svc.groups().unwrap().len(),
        1,
        "ghost copy still listed before forgetting"
    );

    e.svc.forget_root(ghost.id).unwrap();
    assert_eq!(e.count("SELECT COUNT(*) FROM roots"), 1);
    assert_eq!(e.count("SELECT COUNT(*) FROM files"), 1, "the other root's row stays");
    assert_eq!(
        e.count("SELECT COUNT(*) FROM assignments"),
        0,
        "data of the forgotten rows goes with them"
    );
    assert!(e.svc.groups().unwrap().is_empty(), "no ghost file in groups");
    assert!(
        gone.join("b.pdf").exists() && r1.join("a.pdf").exists(),
        "disk untouched"
    );
    // the watcher no longer repeats it
    assert!(
        !e.svc
            .last_scan_roots()
            .unwrap()
            .iter()
            .any(|p| p.to_lowercase().ends_with("r2")),
        "{:?}",
        e.svc.last_scan_roots()
    );
}

// ---------------------------------------------------------------- R11: scan errors of the last scan

#[test]
fn scan_errors_only_lists_the_last_completed_scan_and_covered_roots() {
    use std::os::windows::fs::OpenOptionsExt;
    let e = env();
    let r1 = e.dir("r1");
    let r2 = e.dir("r2");
    w(&r1, "locked1.pdf", b"1111");
    w(&r2, "locked2.pdf", b"2222");
    let h1 = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(r1.join("locked1.pdf"))
        .unwrap();
    let h2 = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(r2.join("locked2.pdf"))
        .unwrap();
    let r = e.scan(&[r1.clone(), r2.clone()]);
    assert_eq!(e.svc.scan_errors(10).unwrap().len(), 2);
    assert_eq!(r.errors, 2, "the count matches the list");
    // a later scan of r1 only: r2's old error is not news of this scan
    let r = e.scan(std::slice::from_ref(&r1));
    let errs = e.svc.scan_errors(10).unwrap();
    assert_eq!(errs.len(), 1, "{errs:?}");
    assert!(errs[0].path.ends_with("locked1.pdf"));
    assert_eq!(r.errors, 1);
    // once the file can be read again, the list is empty
    drop((h1, h2));
    e.scan(&[r1, r2]);
    assert!(e.svc.scan_errors(10).unwrap().is_empty());
}

// ---------------------------------------------------------------- R13: child path at a drive root

#[test]
fn child_path_does_not_double_the_separator_at_a_drive_root() {
    use bo_core::mover::child_path;
    assert_eq!(child_path(r"D:\", "a.pdf"), r"D:\a.pdf");
    assert_eq!(child_path(r"D:\x", "a.pdf"), r"D:\x\a.pdf");
    // the parent of a destination at a drive root, joined with the name, is the destination
    let cand = r"D:\a.pdf";
    let parent = Path::new(cand).parent().unwrap().to_string_lossy().into_owned();
    assert_eq!(child_path(&parent, "a.pdf"), cand);
    let cand = r"D:\x\a.pdf";
    let parent = Path::new(cand).parent().unwrap().to_string_lossy().into_owned();
    assert_eq!(child_path(&parent, "a.pdf"), cand);
}

// ---------------------------------------------------------------- R12: bo-cli uses the GUI's extension filter

#[test]
fn bo_cli_scans_the_settings_extensions_unless_asked_for_all() {
    let e = env();
    let root = e.dir("lib");
    w(&root, "a.pdf", b"pdf!");
    w(&root, "x.jpg", b"jpg!");
    let run = |extra: &[&str], db: &str| {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_bo-cli"))
            .arg("scan")
            .arg(&root)
            .arg("--db")
            .arg(e.tmp.path().join(db))
            .args(extra)
            .output()
            .unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        Store::open(&e.tmp.path().join(db))
            .unwrap()
            .conn()
            .query_row("SELECT COUNT(*) FROM files", [], |r| r.get::<_, i64>(0))
            .unwrap()
    };
    assert_eq!(run(&[], "default.db"), 1, "default filter: books only");
    assert_eq!(run(&["--all-extensions"], "all.db"), 2);
}
