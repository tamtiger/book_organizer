//! Apply hardening: full-hash keeper check, NFC rename collisions, Unicode topic uniqueness,
//! recover counts for moves, batch status and rename path limits, system destination folders.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use bo_core::control::ScanControl;
use bo_core::dedupe::exact_groups;
use bo_core::executor::{apply, recover, undo};
use bo_core::hasher::hash_pending;
use bo_core::mover::{MoveOptions, MoveRequest, apply_moves, plan_moves};
use bo_core::planner::{Plan, Selection, VolumeCaps, plan};
use bo_core::rename::Rule;
use bo_core::scanner::{ScanOptions, scan};
use bo_core::service::{MoveItemDto, RenameRequestDto, Service, SuggestionFilterDto};
use bo_core::store::Store;
use bo_core::testing::DirRecycler;

fn w(root: &Path, name: &str, data: &[u8]) -> PathBuf {
    let p = root.join(name);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(&p, data).unwrap();
    p
}

fn caps(store: &Store) -> BTreeMap<String, VolumeCaps> {
    let mut m = BTreeMap::new();
    let mut st = store
        .conn()
        .prepare("SELECT DISTINCT volume_id FROM files WHERE volume_id IS NOT NULL")
        .unwrap();
    for v in st.query_map([], |r| r.get::<_, String>(0)).unwrap() {
        m.insert(
            v.unwrap(),
            VolumeCaps {
                recycle_ok: true,
                max_bin_bytes: None,
            },
        );
    }
    m
}

/// Scans `root`, hashes, and plans deleting every member but the first of each group.
fn scan_plan(store: &mut Store, root: &Path) -> Plan {
    let ctl = ScanControl::new();
    scan(store, &[root.to_path_buf()], &ScanOptions::default(), &ctl, &mut |_| {}).unwrap();
    hash_pending(store, &ctl, &mut |_| {}).unwrap();
    let groups = exact_groups(store).unwrap();
    let sels: Vec<Selection> = groups
        .iter()
        .map(|g| Selection {
            group_hash: g.hash.clone(),
            delete: g.members.iter().skip(1).map(|m| m.file_row_id).collect(),
        })
        .collect();
    plan(&groups, &sels, &caps(store)).unwrap()
}

fn op_states(store: &Store) -> Vec<(String, Option<String>)> {
    let mut st = store
        .conn()
        .prepare("SELECT state, reason FROM ops ORDER BY seq")
        .unwrap();
    st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

fn batch_status(store: &Store, id: i64) -> String {
    store
        .conn()
        .query_row("SELECT status FROM batches WHERE id = ?1", [id], |r| r.get(0))
        .unwrap()
}

// ---- ac-1 (L3): the keeper is verified by full content hash ----------------------------

#[test]
fn keeper_edited_with_same_size_and_mtime_blocks_the_recycle() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("lib");
    let a = w(&root, "a.bin", &vec![7u8; 80_000]);
    let b = w(&root, "b.bin", &vec![7u8; 80_000]);
    let mut store = Store::open(&tmp.path().join("bo.db")).unwrap();
    let p = scan_plan(&mut store, &root);
    let victim = PathBuf::from(&p.executable().next().unwrap().path);
    let keeper = if victim == a { b } else { a };
    // edit the keeper in the middle, then put the old mtime back
    let old = fs::metadata(&keeper).unwrap().modified().unwrap();
    let mut data = fs::read(&keeper).unwrap();
    data[40_000] = 9;
    fs::write(&keeper, &data).unwrap();
    fs::File::options()
        .write(true)
        .open(&keeper)
        .unwrap()
        .set_modified(old)
        .unwrap();

    let bin = DirRecycler::new(tmp.path().join("bin")).unwrap();
    let s = apply(&mut store, &p, &bin, &ScanControl::new()).unwrap();
    assert_eq!((s.done, s.skipped), (0, 1), "{:?}", op_states(&store));
    assert!(victim.exists(), "bản trùng không được vào Thùng rác");
    assert_eq!(op_states(&store)[0].1.as_deref(), Some("no_surviving_copy"));
}

#[test]
fn intact_keeper_still_allows_the_recycle() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("lib");
    w(&root, "a.bin", &vec![7u8; 80_000]);
    w(&root, "b.bin", &vec![7u8; 80_000]);
    w(&root, "c.bin", &vec![7u8; 80_000]);
    let mut store = Store::open(&tmp.path().join("bo.db")).unwrap();
    let p = scan_plan(&mut store, &root);
    let bin = DirRecycler::new(tmp.path().join("bin")).unwrap();
    let s = apply(&mut store, &p, &bin, &ScanControl::new()).unwrap();
    assert_eq!((s.done, s.skipped, s.failed), (2, 0, 0));
    assert_eq!(batch_status(&store, s.batch_id), "done");
}

// ---- service helpers --------------------------------------------------------------------

struct Env {
    _tmp: tempfile::TempDir,
    root: PathBuf,
    svc: Service,
}

fn env() -> Env {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("lib");
    fs::create_dir_all(&root).unwrap();
    let rec = DirRecycler::new(tmp.path().join("bin")).unwrap();
    let svc = bo_core::testing::with_test_extensions(Service::new(tmp.path().join("bo.db"), Arc::new(rec)));
    Env { _tmp: tmp, root, svc }
}

impl Env {
    fn scan(&self) {
        self.svc
            .scan(std::slice::from_ref(&self.root), &[], &ScanControl::new(), &mut |_| {})
            .unwrap();
    }
    fn id(&self, name: &str) -> i64 {
        self.svc
            .suggestions(&SuggestionFilterDto {
                limit: 500,
                ..Default::default()
            })
            .unwrap()
            .items
            .into_iter()
            .find(|i| i.path.ends_with(name))
            .unwrap()
            .file_id
    }
    fn replace_req(&self, name: &str, find: &str, replace: &str) -> RenameRequestDto {
        RenameRequestDto {
            file_ids: vec![self.id(name)],
            rules: vec![Rule::FindReplace {
                find: find.into(),
                replace: replace.into(),
                regex: false,
                case_sensitive: true,
            }],
            exclude_ids: vec![],
        }
    }
}

fn dir_names(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

// ---- ac-2 (L4): NFC / case collisions in rename -------------------------------------------

#[test]
fn rename_to_nfd_twin_of_an_existing_nfc_name_gets_a_suffix() {
    let e = env();
    w(&e.root, "Ti\u{1ebf}ng Vi\u{1ec7}t.bin", b"existing"); // NFC
    w(&e.root, "n1.bin", b"one");
    e.scan();
    let nfd = "Tie\u{302}\u{301}ng Vie\u{323}\u{302}t";
    let req = e.replace_req("n1.bin", "n1", nfd);
    let plan = e.svc.rename_preview(&req).unwrap();
    assert_eq!(plan.rows[0].status, "changed");
    assert!(plan.rows[0].suffixed, "{:?}", plan.rows[0]);
    assert!(plan.rows[0].new_name.ends_with(" (2).bin"), "{}", plan.rows[0].new_name);
    e.svc.apply_rename(&req, &ScanControl::new()).unwrap();
    assert_eq!(dir_names(&e.root).len(), 2);
    assert!(
        dir_names(&e.root).iter().any(|n| n == "Ti\u{1ebf}ng Vi\u{1ec7}t.bin"),
        "bản có sẵn còn nguyên"
    );
}

#[test]
fn two_files_of_one_batch_with_nfc_and_nfd_twins_are_separated() {
    let e = env();
    w(&e.root, "p1.bin", b"1");
    w(&e.root, "p2.bin", b"2");
    e.scan();
    let nfc = "Ti\u{1ebf}ng Vi\u{1ec7}t";
    let nfd = "Tie\u{302}\u{301}ng Vie\u{323}\u{302}t";
    let req = RenameRequestDto {
        file_ids: vec![e.id("p1.bin"), e.id("p2.bin")],
        rules: vec![
            Rule::FindReplace {
                find: "p1".into(),
                replace: nfc.into(),
                regex: false,
                case_sensitive: true,
            },
            Rule::FindReplace {
                find: "p2".into(),
                replace: nfd.into(),
                regex: false,
                case_sensitive: true,
            },
        ],
        exclude_ids: vec![],
    };
    let plan = e.svc.rename_preview(&req).unwrap();
    assert_eq!(plan.suffixed_count, 1, "{:?}", plan.rows);
}

// ---- ac-6 (L11): path length limit and the truncated flag ---------------------------------

#[test]
fn shorter_name_in_an_already_too_long_path_is_allowed() {
    let e = env();
    let deep = e.root.join("d".repeat(120)).join("e".repeat(120));
    w(&deep, "Title.bin", b"x");
    e.scan();
    let req = e.replace_req("Title.bin", "Title", "T");
    let plan = e.svc.rename_preview(&req).unwrap();
    let r = &plan.rows[0];
    assert!(r.path.chars().count() > 259, "đường dẫn thử phải dài hơn giới hạn");
    assert_eq!((r.status.as_str(), r.new_name.as_str()), ("changed", "T.bin"), "{r:?}");
    assert!(!r.truncated);
    // a longer name in the same folder stays blocked
    let longer = e
        .svc
        .rename_preview(&e.replace_req("Title.bin", "Title", "Titles"))
        .unwrap();
    assert_eq!(
        longer.rows[0].reason.as_deref(),
        Some("path_too_long"),
        "{:?}",
        longer.rows[0]
    );
}

#[test]
fn a_cut_name_is_flagged_truncated() {
    let e = env();
    w(&e.root, "a.bin", b"x");
    w(&e.root, "b.bin", b"y");
    e.scan();
    let cut = e
        .svc
        .rename_preview(&e.replace_req("a.bin", "a", &"x".repeat(400)))
        .unwrap();
    assert_eq!(cut.rows[0].status, "changed");
    assert!(cut.rows[0].truncated, "{:?}", cut.rows[0]);
    let plain = e.svc.rename_preview(&e.replace_req("b.bin", "b", "bb")).unwrap();
    assert!(!plain.rows[0].truncated);
}

// ---- ac-3 (L5): topic names are unique after NFC and Unicode lowercase ----------------------

#[test]
fn topic_names_collide_after_nfc_and_unicode_lowercase() {
    let e = env();
    e.svc.apply_template().unwrap();
    let up = e.svc.add_topic("LẬP TRÌNH", None, &[]);
    assert_eq!(up.unwrap_err().code, "topic_exists");
    let nfd = e.svc.add_topic("La\u{323}\u{302}p tri\u{300}nh", None, &[]);
    assert_eq!(nfd.unwrap_err().code, "topic_exists");
    // a different name still works, and the same name under another parent is a different level
    let other = e.svc.add_topic("Khác hẳn", None, &[]).unwrap();
    let parent = e
        .svc
        .topics()
        .unwrap()
        .into_iter()
        .find(|t| t.name == "Lập trình")
        .unwrap();
    let child = e.svc.add_topic("Lập trình", Some(parent.id), &[]).unwrap();
    assert_eq!(child.parent_id, Some(parent.id));
    // renaming onto a look-alike is refused; renaming to its own folded name is fine
    assert_eq!(
        e.svc.rename_topic(other.id, "LẬP TRÌNH").unwrap_err().code,
        "topic_exists"
    );
    e.svc.rename_topic(other.id, "KHÁC HẲN").unwrap();
}

// ---- ac-4 (L7): recover reports the move ops it settled ---------------------------------------

/// Store with files `a`, `b`, `c` (.txt) already moved into `T/` by one journalled batch.
fn moved_batch(tmp: &tempfile::TempDir, names: &[&str]) -> (Store, DirRecycler, PathBuf, i64) {
    let root = tmp.path().join("lib");
    for n in names {
        w(&root, &format!("{n}.txt"), n.as_bytes());
    }
    let mut store = Store::open(&tmp.path().join("bo.db")).unwrap();
    scan(
        &mut store,
        std::slice::from_ref(&root),
        &ScanOptions::default(),
        &ScanControl::new(),
        &mut |_| {},
    )
    .unwrap();
    let reqs: Vec<MoveRequest> = names
        .iter()
        .map(|n| MoveRequest {
            file_id: store
                .conn()
                .query_row(
                    "SELECT id FROM files WHERE path = ?1",
                    [root.join(format!("{n}.txt")).to_string_lossy().into_owned()],
                    |r| r.get(0),
                )
                .unwrap(),
            to: root.join(format!("T/{n}.txt")).to_string_lossy().into_owned(),
        })
        .collect();
    let opts = MoveOptions::default();
    let mp = plan_moves(&store, &reqs, &opts).unwrap();
    let rec = DirRecycler::new(tmp.path().join("bin")).unwrap();
    let sum = apply_moves(&mut store, &mp, &rec, &ScanControl::new(), &opts).unwrap();
    assert_eq!(sum.done, names.len() as u64);
    (store, rec, root, sum.batch_id)
}

#[test]
fn recover_counts_the_move_ops_it_settled() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut store, rec, root, batch) = moved_batch(&tmp, &["a", "b", "c"]);
    store
        .conn()
        .execute("UPDATE ops SET state = 'in_progress' WHERE batch_id = ?1", [batch])
        .unwrap();
    store
        .conn()
        .execute("UPDATE batches SET status = 'applying' WHERE id = ?1", [batch])
        .unwrap();
    // b was never moved: source back, destination gone
    fs::rename(root.join("T/b.txt"), root.join("b.txt")).unwrap();
    let r = recover(&mut store, &rec).unwrap();
    assert_eq!((r.done, r.failed), (2, 1), "{:?}", op_states(&store));
    assert_eq!(batch_status(&store, batch), "done_with_issues");
}

// ---- ac-5 (L8/B4): batch status reflects the real outcome ----------------------------------

/// Three duplicates a/b/c; the plan deletes two of them.
fn dup_batch(tmp: &tempfile::TempDir) -> (Store, Plan, DirRecycler) {
    let root = tmp.path().join("lib");
    for n in ["a.bin", "b.bin", "c.bin"] {
        w(&root, n, &vec![5u8; 70_000]);
    }
    let mut store = Store::open(&tmp.path().join("bo.db")).unwrap();
    let p = scan_plan(&mut store, &root);
    assert_eq!(p.executable().count(), 2);
    (store, p, DirRecycler::new(tmp.path().join("bin")).unwrap())
}

#[test]
fn batch_with_done_and_skipped_ops_is_done_with_issues_and_undoable() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut store, p, bin) = dup_batch(&tmp);
    let first = p.executable().next().unwrap().path.clone();
    fs::write(&first, vec![5u8; 70_001]).unwrap(); // changed since the scan -> skipped
    let s = apply(&mut store, &p, &bin, &ScanControl::new()).unwrap();
    assert_eq!((s.done, s.skipped), (1, 1));
    assert_eq!(batch_status(&store, s.batch_id), "done_with_issues");
    let u = undo(&mut store, s.batch_id, &bin).unwrap();
    assert_eq!(u.restored, 1);
    assert_eq!(batch_status(&store, s.batch_id), "undone");
}

#[test]
fn batch_without_a_done_op_is_nothing_done_and_cannot_be_undone() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut store, p, bin) = dup_batch(&tmp);
    for o in p.executable() {
        fs::write(&o.path, vec![5u8; 70_001]).unwrap();
    }
    let s = apply(&mut store, &p, &bin, &ScanControl::new()).unwrap();
    assert_eq!((s.done, s.skipped), (0, 2));
    assert_eq!(batch_status(&store, s.batch_id), "nothing_done");
    let u = undo(&mut store, s.batch_id, &bin).unwrap();
    assert_eq!((u.restored, u.skipped), (0, 0));
    assert_eq!(
        batch_status(&store, s.batch_id),
        "nothing_done",
        "không bị đánh dấu đã hoàn tác"
    );
    // through the service the refusal is explicit
    let e = env();
    let id: i64 = {
        let st = Store::open(&e._tmp.path().join("bo.db")).unwrap();
        st.conn()
            .execute(
                "INSERT INTO batches (created_at, status) VALUES ('1', 'nothing_done')",
                [],
            )
            .unwrap();
        st.conn().last_insert_rowid()
    };
    assert_eq!(e.svc.undo(id).unwrap_err().code, "nothing_to_undo");
}

#[test]
fn undoing_an_interrupted_delete_batch_marks_never_run_ops_skipped() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut store, p, bin) = dup_batch(&tmp);
    let s = apply(&mut store, &p, &bin, &ScanControl::new()).unwrap();
    assert_eq!(s.done, 2);
    store
        .conn()
        .execute(
            "UPDATE ops SET state = 'pending' WHERE batch_id = ?1 AND seq = 1",
            [s.batch_id],
        )
        .unwrap();
    store
        .conn()
        .execute("UPDATE batches SET status = 'interrupted' WHERE id = ?1", [s.batch_id])
        .unwrap();
    undo(&mut store, s.batch_id, &bin).unwrap();
    let st = op_states(&store);
    assert_eq!(st[0].0, "undone");
    assert_eq!(st[1], ("skipped".to_string(), Some("not_run".to_string())));
    assert_eq!(batch_status(&store, s.batch_id), "undone");
}

#[test]
fn undoing_a_cancelled_move_batch_marks_never_run_ops_skipped() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut store, rec, _root, batch) = moved_batch(&tmp, &["a", "b", "c"]);
    store
        .conn()
        .execute(
            "UPDATE ops SET state = 'pending' WHERE batch_id = ?1 AND seq = 2",
            [batch],
        )
        .unwrap();
    store
        .conn()
        .execute("UPDATE batches SET status = 'cancelled' WHERE id = ?1", [batch])
        .unwrap();
    let u = undo(&mut store, batch, &rec).unwrap();
    assert_eq!(u.restored, 2);
    let st = op_states(&store);
    assert_eq!(st[2], ("skipped".to_string(), Some("not_run".to_string())));
    assert_eq!(batch_status(&store, batch), "undone");
}

// ---- ac-7 (L12): system folders are not valid move destinations ------------------------------

#[test]
fn move_destination_under_a_windows_system_folder_is_refused() {
    let e = env();
    w(&e.root, "a.bin", b"x");
    e.scan();
    e.svc.apply_template().unwrap();
    let topic = e
        .svc
        .topics()
        .unwrap()
        .into_iter()
        .find(|t| t.name == "Khác")
        .unwrap()
        .id;
    let items = [MoveItemDto {
        file_id: e.id("a.bin"),
        topic_id: topic,
    }];
    for bad in [
        "C:\\Windows\\System32\\x",
        "c:/windows",
        "C:\\PROGRAM FILES\\Books",
        "C:\\Program Files (x86)\\Books\\",
        "C:\\ProgramData\\Lib",
    ] {
        let err = e.svc.preview_move(bad, &items).unwrap_err();
        assert_eq!(err.code, "dest_system_dir", "{bad}");
        assert!(
            !err.message.contains(':') && !err.message.contains('\\'),
            "không lộ đường dẫn: {}",
            err.message
        );
        assert_eq!(
            e.svc.apply_move(bad, &items, &ScanControl::new()).unwrap_err().code,
            "dest_system_dir"
        );
    }
    // a normal folder and look-alike names on other boundaries still work
    let ok = e.root.parent().unwrap().join("Sorted");
    assert!(e.svc.preview_move(&ok.to_string_lossy(), &items).is_ok());
    assert!(e.svc.preview_move("C:\\Windows2\\x", &items).is_ok());
}
