use std::fs;
use std::path::{Path, PathBuf};

use bo_core::control::ScanControl;
use bo_core::executor::{recover, undo};
use bo_core::mover::*;
use bo_core::scanner::{ScanOptions, scan};
use bo_core::store::Store;
use bo_core::testing::DirRecycler;

struct Env {
    tmp: tempfile::TempDir,
    root: PathBuf,
    store: Store,
    rec: DirRecycler,
}

fn s(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

fn put(root: &Path, name: &str, data: &[u8]) -> PathBuf {
    let p = root.join(name);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(&p, data).unwrap();
    p
}

fn env(files: &[(&str, &[u8])]) -> Env {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("lib");
    fs::create_dir_all(&root).unwrap();
    for (n, d) in files {
        put(&root, n, d);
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
    let rec = DirRecycler::new(tmp.path().join("bin")).unwrap();
    Env { tmp, root, store, rec }
}

fn id(e: &Env, path: &Path) -> i64 {
    e.store
        .conn()
        .query_row("SELECT id FROM files WHERE path = ?1", [s(path)], |r| r.get(0))
        .unwrap()
}

fn req(e: &Env, from: &Path, to: &Path) -> MoveRequest {
    MoveRequest {
        file_id: id(e, from),
        to: s(to),
    }
}

fn row_path(e: &Env, file_id: i64) -> String {
    e.store
        .conn()
        .query_row("SELECT path FROM files WHERE id = ?1", [file_id], |r| r.get(0))
        .unwrap()
}

fn states(e: &Env, batch: i64) -> Vec<(String, Option<String>)> {
    let mut st = e
        .store
        .conn()
        .prepare("SELECT state, reason FROM ops WHERE batch_id = ?1 ORDER BY seq")
        .unwrap();
    st.query_map([batch], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

fn run(e: &mut Env, reqs: &[MoveRequest], force_copy: bool) -> (MovePlan, bo_core::executor::ApplySummary) {
    let opts = MoveOptions {
        force_copy,
        ..Default::default()
    };
    let plan = plan_moves(&e.store, reqs, &opts).unwrap();
    let sum = apply_moves(&mut e.store, &plan, &e.rec, &ScanControl::new(), &opts).unwrap();
    (plan, sum)
}

fn run1(e: &mut Env, from: &Path, to: &Path, force_copy: bool) -> (MovePlan, bo_core::executor::ApplySummary) {
    let r = req(e, from, to);
    run(e, &[r], force_copy)
}

#[test]
fn rename_moves_the_file_and_keeps_its_row_hashes_and_metadata() {
    let mut e = env(&[("a.txt", b"hello"), ("b.txt", b"other")]);
    let a = e.root.join("a.txt");
    let fid = id(&e, &a);
    e.store
        .conn()
        .execute("UPDATE files SET hash_full = x'AA' WHERE id = ?1", [fid])
        .unwrap();
    let to = e.tmp.path().join("lib").join("Sách").join("A.txt");
    let (plan, sum) = run1(&mut e, &a, &to, false);
    assert_eq!((sum.done, sum.failed, sum.skipped, sum.blocked), (1, 0, 0, 0));
    assert!(!plan.ops[0].renamed);
    assert!(!a.exists() && to.exists());
    assert_eq!(fs::read(&to).unwrap(), b"hello");
    assert_eq!(row_path(&e, fid), s(&to), "dòng files trỏ tới chỗ mới");
    let h: Vec<u8> = e
        .store
        .conn()
        .query_row("SELECT hash_full FROM files WHERE id = ?1", [fid], |r| r.get(0))
        .unwrap();
    assert_eq!(h, [0xAA], "hash được giữ");
    assert_eq!(states(&e, sum.batch_id), [("done".to_string(), None)]);
}

#[test]
fn existing_destination_gets_a_numbered_suffix_and_is_never_overwritten() {
    let mut e = env(&[("a.txt", b"AAA"), ("b.txt", b"BBB"), ("dir/x.txt", b"existing")]);
    let x = e.root.join("dir").join("x.txt");
    let (a, b) = (e.root.join("a.txt"), e.root.join("b.txt"));
    let reqs = [req(&e, &a, &x), req(&e, &b, &x)];
    let (plan, sum) = run(&mut e, &reqs, false);
    assert_eq!(sum.done, 2);
    assert_eq!(fs::read(&x).unwrap(), b"existing", "file có sẵn nguyên vẹn");
    assert_eq!(plan.ops[0].to, s(&e.root.join("dir").join("x (2).txt")));
    assert_eq!(plan.ops[1].to, s(&e.root.join("dir").join("x (3).txt")));
    assert!(plan.ops.iter().all(|o| o.renamed));
    assert_eq!(fs::read(e.root.join("dir").join("x (2).txt")).unwrap(), b"AAA");
    assert_eq!(fs::read(e.root.join("dir").join("x (3).txt")).unwrap(), b"BBB");
}

#[test]
fn destinations_colliding_only_by_case_inside_one_batch_are_separated() {
    let mut e = env(&[("a.txt", b"1"), ("b.txt", b"2")]);
    let (a, b) = (e.root.join("a.txt"), e.root.join("b.txt"));
    let reqs = [
        req(&e, &a, &e.root.join("T/Book.pdf")),
        req(&e, &b, &e.root.join("T/BOOK.PDF")),
    ];
    let (plan, sum) = run(&mut e, &reqs, false);
    assert_eq!(sum.done, 2);
    assert_ne!(plan.ops[0].to.to_lowercase(), plan.ops[1].to.to_lowercase());
}

#[test]
fn case_only_rename_of_the_same_file_is_allowed() {
    let mut e = env(&[("book.txt", b"1")]);
    let from = e.root.join("book.txt");
    let to = e.root.join("Book.txt");
    let (plan, sum) = run1(&mut e, &from, &to, false);
    assert_eq!((sum.done, plan.ops[0].renamed), (1, false));
    let names: Vec<String> = fs::read_dir(&e.root)
        .unwrap()
        .map(|x| x.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["Book.txt"]);
}

#[test]
fn invalid_requests_are_blocked_with_a_reason_and_touch_nothing() {
    let mut e = env(&[("a.txt", b"1"), ("b.txt", b"2")]);
    let a = e.root.join("a.txt");
    let fid = id(&e, &a);
    let long = format!("{}/{}.txt", s(&e.root), "x".repeat(300));
    let cases: Vec<(String, &str)> = vec![
        (s(&a), "same_location"),
        ("relative/path.txt".into(), "bad_path"),
        (format!("{}/..\\evil.txt", s(&e.root)), "bad_path"),
        (format!("{}/a?b.txt", s(&e.root)), "bad_name"),
        (format!("{}/CON.txt", s(&e.root)), "bad_name"),
        (format!("{}/trail.", s(&e.root)), "bad_name"),
        (long, "bad_name"),
        (
            format!(
                "{}/{}f.txt",
                s(&e.root),
                "ddddddddddddddddddddddddddddddddddddddd/".repeat(7)
            ),
            "path_too_long",
        ),
        (format!("\\\\?\\{}/z.txt", s(&e.root)), "bad_path"),
    ];
    for (to, code) in cases {
        let plan = plan_moves(
            &e.store,
            &[MoveRequest {
                file_id: fid,
                to: to.clone(),
            }],
            &MoveOptions::default(),
        )
        .unwrap();
        assert_eq!(
            plan.ops[0].status,
            MoveStatus::Blocked(match code {
                "same_location" => MoveBlock::SameLocation,
                "bad_path" => MoveBlock::BadPath,
                "bad_name" => MoveBlock::BadName,
                _ => MoveBlock::PathTooLong,
            }),
            "{to}"
        );
    }
    let unknown = plan_moves(
        &e.store,
        &[MoveRequest {
            file_id: 99999,
            to: s(&e.root.join("q.txt")),
        }],
        &MoveOptions::default(),
    )
    .unwrap();
    assert_eq!(unknown.ops[0].status, MoveStatus::Blocked(MoveBlock::UnknownFile));
    // the same file twice in one batch: second is a conflict
    let two = plan_moves(
        &e.store,
        &[req(&e, &a, &e.root.join("n1.txt")), req(&e, &a, &e.root.join("n2.txt"))],
        &MoveOptions::default(),
    )
    .unwrap();
    assert_eq!(two.ops[1].status, MoveStatus::Blocked(MoveBlock::Conflict));
    // apply of blocked ops moves nothing and journals them
    let plan = plan_moves(
        &e.store,
        &[MoveRequest {
            file_id: fid,
            to: "relative.txt".into(),
        }],
        &MoveOptions::default(),
    )
    .unwrap();
    let sum = apply_moves(
        &mut e.store,
        &plan,
        &e.rec,
        &ScanControl::new(),
        &MoveOptions::default(),
    )
    .unwrap();
    assert_eq!((sum.done, sum.blocked), (0, 1));
    assert!(a.exists());
    assert_eq!(
        states(&e, sum.batch_id),
        [("blocked".to_string(), Some("bad_path".to_string()))]
    );
}

#[test]
fn source_changed_or_gone_after_planning_is_skipped() {
    let mut e = env(&[("a.txt", b"one"), ("b.txt", b"two")]);
    let (a, b) = (e.root.join("a.txt"), e.root.join("b.txt"));
    let reqs = [
        req(&e, &a, &e.root.join("T/a.txt")),
        req(&e, &b, &e.root.join("T/b.txt")),
    ];
    let opts = MoveOptions::default();
    let plan = plan_moves(&e.store, &reqs, &opts).unwrap();
    fs::write(&a, b"changed contents!").unwrap();
    fs::remove_file(&b).unwrap();
    let sum = apply_moves(&mut e.store, &plan, &e.rec, &ScanControl::new(), &opts).unwrap();
    assert_eq!((sum.done, sum.skipped), (0, 2));
    assert_eq!(
        states(&e, sum.batch_id),
        [
            ("skipped".to_string(), Some("changed".to_string())),
            ("skipped".to_string(), Some("missing".to_string()))
        ]
    );
    assert_eq!(fs::read(&a).unwrap(), b"changed contents!");
}

#[test]
fn destination_that_appears_after_planning_is_never_overwritten() {
    let mut e = env(&[("a.txt", b"one")]);
    let a = e.root.join("a.txt");
    let to = e.root.join("T/a.txt");
    let opts = MoveOptions::default();
    let plan = plan_moves(&e.store, &[req(&e, &a, &to)], &opts).unwrap();
    put(&e.root, "T/a.txt", b"someone else's file");
    let sum = apply_moves(&mut e.store, &plan, &e.rec, &ScanControl::new(), &opts).unwrap();
    assert_eq!((sum.done, sum.skipped), (0, 1));
    assert_eq!(fs::read(&to).unwrap(), b"someone else's file");
    assert_eq!(fs::read(&a).unwrap(), b"one");
}

#[test]
fn cross_volume_path_copies_verifies_then_recycles_the_source() {
    let mut e = env(&[("a.bin", &[7u8; 100_000])]);
    let a = e.root.join("a.bin");
    let before = fs::metadata(&a).unwrap().modified().unwrap();
    let to = e.tmp.path().join("other").join("A.bin");
    let (plan, sum) = run1(&mut e, &a, &to, true);
    assert!(plan.ops[0].cross_volume);
    assert_eq!((sum.done, sum.failed), (1, 0));
    assert!(!a.exists());
    assert_eq!(fs::read(&to).unwrap().len(), 100_000);
    assert_eq!(fs::metadata(&to).unwrap().modified().unwrap(), before, "mtime được giữ");
    assert!(
        !Path::new(&format!("{}.bo-part", s(&to))).exists(),
        "không để lại file tạm"
    );
    // the source went to the bin, not to oblivion
    assert!(bo_core::executor::Recycler::locate(&e.rec, &s(&a), 100_000).is_some());
    // the row follows the file and the destination folder is registered as a root
    let fid = id(&e, &to);
    assert_eq!(row_path(&e, fid), s(&to));
}

struct FailingRecycler;
impl bo_core::executor::Recycler for FailingRecycler {
    fn recycle(&self, _: &Path) -> std::io::Result<()> {
        Err(std::io::Error::other("no bin"))
    }
    fn locate(&self, _: &str, _: u64) -> Option<bo_core::executor::BinEntry> {
        None
    }
    fn restore(&self, _: &bo_core::executor::BinEntry, _: &Path) -> Result<(), bo_core::executor::RestoreError> {
        Err(bo_core::executor::RestoreError::NotInBin)
    }
}

#[test]
fn cross_volume_keeps_both_copies_when_the_source_cannot_be_recycled() {
    let mut e = env(&[("a.bin", b"payload")]);
    let a = e.root.join("a.bin");
    let to = e.tmp.path().join("other/a.bin");
    let opts = MoveOptions {
        force_copy: true,
        ..Default::default()
    };
    let plan = plan_moves(&e.store, &[req(&e, &a, &to)], &opts).unwrap();
    let sum = apply_moves(&mut e.store, &plan, &FailingRecycler, &ScanControl::new(), &opts).unwrap();
    assert_eq!((sum.done, sum.failed), (0, 1));
    assert!(a.exists() && to.exists(), "không mất file nào");
    assert_eq!(
        states(&e, sum.batch_id),
        [("failed".to_string(), Some("source_not_removed".to_string()))]
    );
}

#[test]
fn undo_moves_files_back_and_refuses_to_overwrite_or_touch_changed_files() {
    let mut e = env(&[
        ("a.txt", b"AAA"),
        ("b.txt", b"BBB"),
        ("c.txt", b"CCC"),
        ("d.txt", b"DDD"),
    ]);
    let names = ["a", "b", "c", "d"];
    let reqs: Vec<_> = names
        .iter()
        .map(|n| req(&e, &e.root.join(format!("{n}.txt")), &e.root.join(format!("T/{n}.txt"))))
        .collect();
    let (_, sum) = run(&mut e, &reqs, false);
    assert_eq!(sum.done, 4);
    put(&e.root, "b.txt", b"new occupant"); // original path taken again
    fs::write(e.root.join("T/c.txt"), b"edited after the move").unwrap(); // destination changed
    fs::remove_file(e.root.join("T/d.txt")).unwrap(); // destination gone
    let u = undo(&mut e.store, sum.batch_id, &e.rec).unwrap();
    assert_eq!((u.restored, u.skipped), (1, 3));
    assert_eq!(fs::read(e.root.join("a.txt")).unwrap(), b"AAA");
    assert_eq!(fs::read(e.root.join("b.txt")).unwrap(), b"new occupant");
    assert_eq!(fs::read(e.root.join("T/b.txt")).unwrap(), b"BBB");
    assert_eq!(fs::read(e.root.join("T/c.txt")).unwrap(), b"edited after the move");
    let st = states(&e, sum.batch_id);
    assert_eq!(st[0].0, "undone");
    assert_eq!(st[1], ("undo_skipped".to_string(), Some("occupied".to_string())));
    assert_eq!(st[2], ("undo_skipped".to_string(), Some("changed".to_string())));
    assert_eq!(st[3], ("undo_skipped".to_string(), Some("missing".to_string())));
    let status: String = e
        .store
        .conn()
        .query_row("SELECT status FROM batches WHERE id = ?1", [sum.batch_id], |r| r.get(0))
        .unwrap();
    assert_eq!(status, "partially_undone");
    // the row of the restored file points back home
    assert_eq!(row_path(&e, id(&e, &e.root.join("a.txt"))), s(&e.root.join("a.txt")));
}

#[test]
fn undo_of_a_cross_volume_move_copies_back_and_verifies() {
    let mut e = env(&[("a.bin", &[3u8; 5000])]);
    let a = e.root.join("a.bin");
    let to = e.tmp.path().join("other/a.bin");
    let (_, sum) = run1(&mut e, &a, &to, true);
    assert_eq!(sum.done, 1);
    let opts = MoveOptions {
        force_copy: true,
        ..Default::default()
    };
    let u = undo_moves(&mut e.store, sum.batch_id, &e.rec, &opts).unwrap();
    assert_eq!(u.restored, 1);
    assert_eq!(fs::read(&a).unwrap(), vec![3u8; 5000]);
    assert!(!to.exists());
}

#[test]
fn recovery_settles_interrupted_moves_from_the_disk() {
    let mut e = env(&[
        ("a.txt", b"AAA"),
        ("b.txt", b"BBB"),
        ("c.txt", b"CCC"),
        ("d.txt", b"DDD"),
    ]);
    let names = ["a", "b", "c", "d"];
    let reqs: Vec<_> = names
        .iter()
        .map(|n| req(&e, &e.root.join(format!("{n}.txt")), &e.root.join(format!("T/{n}.txt"))))
        .collect();
    let opts = MoveOptions::default();
    let plan = plan_moves(&e.store, &reqs, &opts).unwrap();
    // Journal everything as the executor would, then simulate a crash at different points.
    let sum = apply_moves(&mut e.store, &plan, &e.rec, &ScanControl::new(), &opts).unwrap();
    assert_eq!(sum.done, 4);
    e.store
        .conn()
        .execute(
            "UPDATE ops SET state = 'in_progress' WHERE batch_id = ?1",
            [sum.batch_id],
        )
        .unwrap();
    let root = &e.root;
    // a: finished (dest present, source gone)  -> done
    // b: not started (source present, dest absent) -> failed interrupted
    fs::rename(root.join("T/b.txt"), root.join("b.txt")).unwrap();
    // c: copy finished but source not removed (both exist, different files) -> failed both_exist, nothing deleted
    fs::write(root.join("c.txt"), b"CCC").unwrap();
    // d: crash during copy: source present, stale temp file -> failed interrupted, temp removed
    fs::rename(root.join("T/d.txt"), root.join("d.txt")).unwrap();
    fs::write(root.join("T/d.txt.bo-part"), b"par").unwrap();
    let r = recover(&mut e.store, &e.rec).unwrap();
    let _ = r;
    let st = states(&e, sum.batch_id);
    assert_eq!(st[0].0, "done");
    assert_eq!(st[1], ("failed".to_string(), Some("interrupted".to_string())));
    assert_eq!(st[2], ("failed".to_string(), Some("both_exist".to_string())));
    assert_eq!(st[3], ("failed".to_string(), Some("interrupted".to_string())));
    assert!(root.join("T/c.txt").exists() && root.join("c.txt").exists());
    assert!(!root.join("T/d.txt.bo-part").exists());
    assert_eq!(fs::read(root.join("b.txt")).unwrap(), b"BBB");
    let status: String = e
        .store
        .conn()
        .query_row("SELECT status FROM batches WHERE id = ?1", [sum.batch_id], |r| r.get(0))
        .unwrap();
    assert_eq!(status, "done");
}

#[test]
fn cancel_stops_between_files_and_the_batch_is_interrupted() {
    let mut e = env(&[("a.txt", b"1"), ("b.txt", b"2")]);
    let reqs = [
        req(&e, &e.root.join("a.txt"), &e.root.join("T/a.txt")),
        req(&e, &e.root.join("b.txt"), &e.root.join("T/b.txt")),
    ];
    let opts = MoveOptions::default();
    let plan = plan_moves(&e.store, &reqs, &opts).unwrap();
    let ctl = ScanControl::new();
    ctl.cancel();
    let sum = apply_moves(&mut e.store, &plan, &e.rec, &ctl, &opts).unwrap();
    assert!(sum.cancelled);
    assert_eq!(sum.done, 0);
    assert!(e.root.join("a.txt").exists());
}

#[test]
fn component_helpers() {
    assert!(valid_component("Sách hay - Tác giả (2020).pdf"));
    for bad in ["", "a:b", "x ", "con", "NUL.txt", "a|b", "tab\there"] {
        assert!(!valid_component(bad), "{bad:?}");
    }
    assert_eq!(
        sanitize_component("Khoa học/Vật lý: cơ bản?"),
        "Khoa học_Vật lý_ cơ bản_"
    );
    assert_eq!(sanitize_component("  ..  "), "_");
    assert_eq!(sanitize_component("CON"), "_CON");
}
