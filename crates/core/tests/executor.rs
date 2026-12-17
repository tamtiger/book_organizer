use std::cell::RefCell;
use std::fs;
use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};

use bo_core::control::ScanControl;
use bo_core::dedupe::exact_groups;
use bo_core::executor::{BinEntry, Recycler, RestoreError, apply, recover, undo};
use bo_core::hasher::hash_pending;
use bo_core::planner::{Plan, Selection, VolumeCaps, plan};
use bo_core::scanner::{ScanOptions, scan};
use bo_core::store::Store;

/// Test recycler: "recycling" moves the file into a private folder and remembers it.
struct FakeBin {
    dir: PathBuf,
    db: Option<PathBuf>,
    entries: RefCell<Vec<(String, u64, PathBuf)>>,
    calls: RefCell<Vec<String>>,
    /// panic right after the n-th successful move (0-based), before the executor can record it
    crash_after: Option<usize>,
    fail_for: Option<String>,
    /// pretend to recycle but really delete (permanent delete)
    permanent: bool,
    /// return Ok without touching the file
    noop: bool,
}

impl FakeBin {
    fn new(dir: &Path) -> Self {
        fs::create_dir_all(dir).unwrap();
        FakeBin {
            dir: dir.to_path_buf(),
            db: None,
            entries: RefCell::new(vec![]),
            calls: RefCell::new(vec![]),
            crash_after: None,
            fail_for: None,
            permanent: false,
            noop: false,
        }
    }
}

impl Recycler for FakeBin {
    fn recycle(&self, path: &Path) -> io::Result<()> {
        let p = path.to_string_lossy().to_string();
        if let Some(db) = &self.db {
            let c = rusqlite::Connection::open(db).unwrap();
            let total: i64 = c.query_row("SELECT COUNT(*) FROM ops", [], |r| r.get(0)).unwrap();
            let inprog: Vec<String> = c
                .prepare("SELECT path FROM ops WHERE state = 'in_progress'")
                .unwrap()
                .query_map([], |r| r.get(0))
                .unwrap()
                .map(Result::unwrap)
                .collect();
            assert!(total >= 1, "nhật ký phải có mọi thao tác trước khi xóa");
            assert_eq!(inprog, vec![p.clone()], "chỉ thao tác đang xóa mới in_progress");
            let pending_or_later: i64 = c
                .query_row(
                    "SELECT COUNT(*) FROM ops WHERE state IN ('pending','in_progress','done','skipped','blocked')",
                    [],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(pending_or_later, total, "không có thao tác nào ngoài trạng thái hợp lệ");
        }
        self.calls.borrow_mut().push(p.clone());
        if self.fail_for.as_deref().is_some_and(|f| p.ends_with(f)) {
            return Err(io::Error::other("boom"));
        }
        if self.noop {
            return Ok(());
        }
        let size = fs::metadata(path)?.len();
        if self.permanent {
            fs::remove_file(path)?;
            return Ok(());
        }
        let n = self.entries.borrow().len();
        let dest = self.dir.join(format!("R{n}"));
        fs::rename(path, &dest)?;
        self.entries.borrow_mut().push((p, size, dest));
        if self.crash_after == Some(n) {
            panic!("mô phỏng tiến trình chết");
        }
        Ok(())
    }

    fn locate(&self, original_path: &str, size: u64) -> Option<BinEntry> {
        self.entries
            .borrow()
            .iter()
            .rev()
            .find(|(p, s, d)| p == original_path && *s == size && d.exists())
            .map(|(p, s, d)| BinEntry {
                original_path: p.clone(),
                size: *s,
                data_path: d.clone(),
                info_path: None,
            })
    }

    fn restore(&self, entry: &BinEntry, to: &Path) -> Result<(), RestoreError> {
        if to.exists() {
            return Err(RestoreError::Occupied);
        }
        fs::rename(&entry.data_path, to).map_err(|e| RestoreError::Io(e.to_string()))
    }
}

fn w(root: &Path, name: &str, data: &[u8]) {
    let p = root.join(name);
    if let Some(d) = p.parent() {
        fs::create_dir_all(d).unwrap();
    }
    fs::write(p, data).unwrap();
}

struct Env {
    _tmp: tempfile::TempDir,
    root: PathBuf,
    db: PathBuf,
    bin: PathBuf,
    store: Store,
}

fn caps(store: &Store) -> std::collections::BTreeMap<String, VolumeCaps> {
    let mut m = std::collections::BTreeMap::new();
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

/// Three duplicates a/b/c (70 KB) plus an unrelated pair d/e (9 KB); db is a file (WAL) so a
/// second connection can observe committed journal state.
fn env() -> (Env, Plan) {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("lib");
    fs::create_dir_all(&root).unwrap();
    for n in ["a.bin", "b.bin", "c.bin"] {
        w(&root, n, &vec![1u8; 70_000]);
    }
    for n in ["d.bin", "e.bin"] {
        w(&root, n, &vec![2u8; 9_000]);
    }
    let db = tmp.path().join("bo.db");
    let mut store = Store::open(&db).unwrap();
    let ctl = ScanControl::new();
    scan(
        &mut store,
        std::slice::from_ref(&root),
        &ScanOptions::default(),
        &ctl,
        &mut |_| {},
    )
    .unwrap();
    hash_pending(&mut store, &ctl, &mut |_| {}).unwrap();
    let groups = exact_groups(&store).unwrap();
    assert_eq!(groups.len(), 2);
    let sels: Vec<Selection> = groups
        .iter()
        .map(|g| Selection {
            group_hash: g.hash.clone(),
            delete: g.members.iter().skip(1).map(|m| m.file_row_id).collect(),
        })
        .collect();
    let p = plan(&groups, &sels, &caps(&store)).unwrap();
    assert_eq!(p.executable().count(), 3);
    let bin = tmp.path().join("bin");
    (
        Env {
            _tmp: tmp,
            root,
            db,
            bin,
            store,
        },
        p,
    )
}

fn states(store: &Store) -> Vec<(String, String, Option<String>)> {
    let mut st = store
        .conn()
        .prepare("SELECT path, state, reason FROM ops ORDER BY seq")
        .unwrap();
    st.query_map([], |r| {
        let p: String = r.get(0)?;
        Ok((p.rsplit('\\').next().unwrap().to_string(), r.get(1)?, r.get(2)?))
    })
    .unwrap()
    .map(Result::unwrap)
    .collect()
}

fn count(store: &Store, state: &str) -> usize {
    states(store).iter().filter(|s| s.1 == state).count()
}

#[test]
fn journal_is_written_ahead_and_each_op_is_in_progress_when_recycled() {
    let (mut e, p) = env();
    let mut bin = FakeBin::new(&e.bin);
    bin.db = Some(e.db.clone());
    let s = apply(&mut e.store, &p, &bin, &ScanControl::new()).unwrap();
    assert_eq!((s.done, s.skipped, s.failed, s.blocked), (3, 0, 0, 0));
    assert_eq!(bin.calls.borrow().len(), 3);
    assert_eq!(count(&e.store, "done"), 3);
    let st: String = e
        .store
        .conn()
        .query_row("SELECT status FROM batches WHERE id = ?1", [s.batch_id], |r| r.get(0))
        .unwrap();
    assert_eq!(st, "done");
    // the keeper of each group is untouched
    let left = fs::read_dir(&e.root).unwrap().count();
    assert_eq!(left, 2);
}

#[test]
fn changed_or_missing_files_are_skipped_and_never_recycled() {
    let (mut e, p) = env();
    let victims: Vec<String> = p.executable().map(|o| o.path.clone()).collect();
    // first victim: change content (size differs); second: remove; third untouched
    fs::write(&victims[0], vec![1u8; 70_001]).unwrap();
    fs::remove_file(&victims[1]).unwrap();
    let bin = FakeBin::new(&e.bin);
    let s = apply(&mut e.store, &p, &bin, &ScanControl::new()).unwrap();
    assert_eq!((s.done, s.skipped), (1, 2));
    let st = states(&e.store);
    let reasons: Vec<Option<String>> = st.iter().filter(|x| x.1 == "skipped").map(|x| x.2.clone()).collect();
    assert!(
        reasons.contains(&Some("changed".into())) && reasons.contains(&Some("missing".into())),
        "{st:?}"
    );
    assert_eq!(bin.calls.borrow().len(), 1, "recycler chỉ được gọi cho file không đổi");
    assert!(Path::new(&victims[0]).exists(), "file đã đổi phải còn nguyên");
}

#[test]
fn same_size_but_new_mtime_counts_as_changed() {
    let (mut e, p) = env();
    let v = p.executable().next().unwrap().path.clone();
    fs::File::options()
        .write(true)
        .open(&v)
        .unwrap()
        .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(5))
        .unwrap();
    let bin = FakeBin::new(&e.bin);
    let s = apply(&mut e.store, &p, &bin, &ScanControl::new()).unwrap();
    assert_eq!((s.done, s.skipped), (2, 1));
    assert!(Path::new(&v).exists());
}

#[test]
fn blocked_ops_are_recorded_but_never_executed_and_one_failure_does_not_stop_the_batch() {
    let (mut e, mut p) = env();
    use bo_core::planner::{BlockReason, OpStatus};
    p.ops[0].status = OpStatus::Blocked(BlockReason::NoRecycleBin);
    let blocked_path = p.ops[0].path.clone();
    let failing = p.ops[1].path.rsplit('\\').next().unwrap().to_string();
    let mut bin = FakeBin::new(&e.bin);
    bin.fail_for = Some(failing);
    let s = apply(&mut e.store, &p, &bin, &ScanControl::new()).unwrap();
    assert_eq!((s.done, s.failed, s.blocked), (1, 1, 1));
    assert!(!bin.calls.borrow().contains(&blocked_path));
    assert!(Path::new(&blocked_path).exists());
    assert_eq!(count(&e.store, "blocked"), 1);
}

#[test]
fn permanent_delete_or_noop_is_never_reported_as_done() {
    let (mut e, p) = env();
    let mut bin = FakeBin::new(&e.bin);
    bin.permanent = true;
    let s = apply(&mut e.store, &p, &bin, &ScanControl::new()).unwrap();
    assert_eq!((s.done, s.failed), (0, 3));
    assert!(states(&e.store).iter().all(|x| x.2.as_deref() == Some("not_recycled")));

    let (mut e2, p2) = env();
    let mut bin2 = FakeBin::new(&e2.bin);
    bin2.noop = true;
    let s2 = apply(&mut e2.store, &p2, &bin2, &ScanControl::new()).unwrap();
    assert_eq!((s2.done, s2.failed), (0, 3));
    assert!(states(&e2.store).iter().all(|x| x.2.as_deref() == Some("still_exists")));
}

#[test]
fn crash_mid_batch_is_reconciled_by_recover() {
    let (mut e, p) = env();
    let mut bin = FakeBin::new(&e.bin);
    bin.crash_after = Some(1); // second op: file is moved, then the "process dies"
    let r = catch_unwind(AssertUnwindSafe(|| apply(&mut e.store, &p, &bin, &ScanControl::new())));
    assert!(r.is_err(), "phải chết giữa lô");
    drop(e.store);

    // restart: fresh connection over the same file
    let mut store = Store::open(&e.db).unwrap();
    assert_eq!(count(&store, "done"), 1);
    assert_eq!(count(&store, "in_progress"), 1);
    assert_eq!(count(&store, "pending"), 1);
    let first = recover(&mut store, &bin).unwrap();
    assert_eq!((first.done, first.failed), (1, 0));
    assert_eq!(
        (
            count(&store, "done"),
            count(&store, "in_progress"),
            count(&store, "pending")
        ),
        (2, 0, 1)
    );
    // idempotent
    let again = recover(&mut store, &bin).unwrap();
    assert_eq!((again.done, again.failed), (0, 0));
    let st: String = store
        .conn()
        .query_row("SELECT status FROM batches", [], |r| r.get(0))
        .unwrap();
    assert_eq!(st, "interrupted", "còn thao tác pending nên lô chưa xong");
}

#[test]
fn recover_marks_untouched_files_interrupted_and_unlocated_ones_unverified() {
    let (mut e, p) = env();
    let victims: Vec<String> = p.executable().map(|o| o.path.clone()).collect();
    apply(&mut e.store, &p, &FakeBin::new(&e.bin), &ScanControl::new()).unwrap();
    // rewrite the journal as if two ops were in flight: one file is back on disk, one has
    // vanished without a bin entry
    e.store
        .conn()
        .execute("UPDATE ops SET state = 'in_progress', reason = NULL", [])
        .unwrap();
    fs::write(&victims[0], vec![1u8; 70_000]).unwrap();
    let empty_bin = FakeBin::new(&e.bin.join("other"));
    let s = recover(&mut e.store, &empty_bin).unwrap();
    assert_eq!((s.done, s.failed), (0, 3));
    let st = states(&e.store);
    assert_eq!(st[0].2.as_deref(), Some("interrupted"));
    assert!(st[1..].iter().all(|x| x.2.as_deref() == Some("unverified")), "{st:?}");
    assert!(Path::new(&victims[0]).exists(), "recover không bao giờ xóa file");
}

#[test]
fn undo_restores_files_and_never_overwrites() {
    let (mut e, p) = env();
    let victims: Vec<String> = p.executable().map(|o| o.path.clone()).collect();
    let bin = FakeBin::new(&e.bin);
    let s = apply(&mut e.store, &p, &bin, &ScanControl::new()).unwrap();
    // someone re-created the first victim's path meanwhile; one bin entry is lost
    fs::write(&victims[0], b"new owner").unwrap();
    let lost = bin.entries.borrow()[1].2.clone();
    fs::remove_file(lost).unwrap();
    let u = undo(&mut e.store, s.batch_id, &bin).unwrap();
    assert_eq!((u.restored, u.skipped), (1, 2));
    assert_eq!(fs::read(&victims[0]).unwrap(), b"new owner", "không được ghi đè");
    assert_eq!(fs::read(&victims[2]).unwrap().len(), 9_000);
    let st = states(&e.store);
    assert_eq!(
        (st[0].1.as_str(), st[0].2.as_deref()),
        ("undo_skipped", Some("occupied"))
    );
    assert_eq!(
        (st[1].1.as_str(), st[1].2.as_deref()),
        ("undo_skipped", Some("not_in_bin"))
    );
    assert_eq!(st[2].1, "undone");
    // retry after the owner leaves
    fs::remove_file(&victims[0]).unwrap();
    let u2 = undo(&mut e.store, s.batch_id, &bin).unwrap();
    assert_eq!((u2.restored, u2.skipped), (1, 1));
}

#[test]
fn cancel_leaves_remaining_ops_pending() {
    let (mut e, p) = env();
    let ctl = ScanControl::new();
    ctl.cancel();
    let s = apply(&mut e.store, &p, &FakeBin::new(&e.bin), &ctl).unwrap();
    assert_eq!(s.done, 0);
    assert_eq!(count(&e.store, "pending"), 3);
    let st: String = e
        .store
        .conn()
        .query_row("SELECT status FROM batches", [], |r| r.get(0))
        .unwrap();
    assert_eq!(st, "cancelled", "F5: lô bị người dùng hủy có trạng thái riêng");
}

fn batch_status(e: &Env) -> String {
    e.store
        .conn()
        .query_row("SELECT status FROM batches", [], |r| r.get(0))
        .unwrap()
}

#[test]
fn undo_of_a_cancelled_batch_works_and_cancelling_undo_first_keeps_the_status() {
    let (mut e, p) = env();
    let bin = FakeBin::new(&e.bin);
    let ctl = ScanControl::new();
    let s = apply(&mut e.store, &p, &bin, &ScanControl::new()).unwrap();
    assert_eq!(s.done, 3);
    assert_eq!(batch_status(&e), "done");
    // F4: cancelling the undo before any file is restored must not touch the status
    ctl.cancel();
    let u = bo_core::executor::undo_ctl(&mut e.store, s.batch_id, &bin, &ctl).unwrap();
    assert_eq!(u.restored, 0);
    assert_eq!(
        batch_status(&e),
        "done",
        "F4: chưa hoàn tác file nào thì giữ nguyên trạng thái"
    );
    // a normal undo still works afterwards
    let u = undo(&mut e.store, s.batch_id, &bin).unwrap();
    assert_eq!(u.restored, 3);
    assert_eq!(batch_status(&e), "undone");
}

#[test]
fn a_cancelled_batch_with_done_ops_can_be_undone() {
    let (mut e, p) = env();
    let bin = FakeBin::new(&e.bin);
    let s = apply(&mut e.store, &p, &bin, &ScanControl::new()).unwrap();
    // Simulate a user cancel after some work: one op back to pending, batch marked cancelled.
    e.store
        .conn()
        .execute(
            "UPDATE ops SET state='pending' WHERE id = (SELECT MAX(id) FROM ops)",
            [],
        )
        .unwrap();
    e.store
        .conn()
        .execute("UPDATE batches SET status='cancelled'", [])
        .unwrap();
    let u = undo(&mut e.store, s.batch_id, &bin).unwrap();
    assert_eq!(u.restored, 2);
    assert_eq!(
        batch_status(&e),
        "undone",
        "op pending chưa từng chạy nên không có gì để hoàn tác"
    );
}

/// Invariant: after apply, at least one copy of the 70 KB content is still on disk.
fn survivors(e: &Env, names: &[&str]) -> usize {
    names.iter().filter(|n| e.root.join(n).exists()).count()
}

#[test]
fn keeper_that_vanished_after_planning_never_lets_the_last_copy_go() {
    let (mut e, p) = env();
    // 70 KB group is a/b/c: a is the suggested keeper, b and c are victims.
    fs::remove_file(e.root.join("a.bin")).unwrap();
    let bin = FakeBin::new(&e.bin);
    let s = apply(&mut e.store, &p, &bin, &ScanControl::new()).unwrap();
    let st = states(&e.store);
    assert!(
        st.iter()
            .any(|x| x.1 == "skipped" && x.2.as_deref() == Some("no_surviving_copy")),
        "{st:?}"
    );
    assert_eq!(
        survivors(&e, &["b.bin", "c.bin"]),
        1,
        "đúng một bản phải còn lại: {st:?}"
    );
    assert_eq!(
        (s.done, s.skipped),
        (2, 1),
        "một thao tác nhóm 70 KB + thao tác nhóm d/e"
    );
}

#[test]
fn keeper_modified_after_planning_does_not_count_as_a_surviving_copy() {
    let (mut e, p) = env();
    fs::write(e.root.join("a.bin"), vec![9u8; 70_000]).unwrap(); // same size, new content/mtime
    let bin = FakeBin::new(&e.bin);
    apply(&mut e.store, &p, &bin, &ScanControl::new()).unwrap();
    assert_eq!(
        survivors(&e, &["b.bin", "c.bin"]),
        1,
        "bản giữ lại đã đổi nên phải còn một bản gốc"
    );
}

#[test]
fn an_untouched_keeper_lets_every_victim_go() {
    let (mut e, p) = env();
    let bin = FakeBin::new(&e.bin);
    let s = apply(&mut e.store, &p, &bin, &ScanControl::new()).unwrap();
    assert_eq!((s.done, s.skipped), (3, 0));
    assert!(e.root.join("a.bin").exists());
}

#[test]
fn an_aliased_row_of_the_victim_is_not_a_surviving_copy() {
    // Two DB rows name the same physical file (different path strings, same file on NTFS).
    // Deleting a.bin must not count its own alias as the surviving copy.
    use bo_core::planner::{OpStatus, PlannedOp};
    use bo_core::scanner::mtime_nanos;
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("lib");
    fs::create_dir_all(&root).unwrap();
    w(&root, "a.bin", &vec![5u8; 20_000]);
    w(&root, "b.bin", &vec![5u8; 20_000]);
    let db = tmp.path().join("bo.db");
    let mut store = Store::open(&db).unwrap();
    store
        .conn()
        .execute("INSERT INTO roots (path) VALUES ('R')", [])
        .unwrap();
    let hash = vec![9u8; 32];
    let meta = |n: &str| {
        let m = fs::metadata(root.join(n)).unwrap();
        (
            root.join(n).to_string_lossy().into_owned(),
            m.len() as i64,
            mtime_nanos(&m),
        )
    };
    let (pa, sa, ma) = meta("a.bin");
    let (pb, sb, mb) = meta("b.bin");
    let alias = pa.replace("a.bin", "A.BIN");
    for (p, s, m) in [(&pa, sa, ma), (&alias, sa, ma), (&pb, sb, mb)] {
        store
            .conn()
            .execute(
                "INSERT INTO files (root_id, path, name_nfc, size, mtime, hash_full, status) VALUES (1, ?1, 'x', ?2, ?3, ?4, 'ok')",
                rusqlite::params![p, s, m, hash],
            )
            .unwrap();
    }
    let op = |p: &str, s: i64, m: i64| PlannedOp {
        file_row_id: 0,
        path: p.to_string(),
        group_hash: hash.clone(),
        volume_id: None,
        pre_size: s,
        pre_mtime: m,
        status: OpStatus::Planned,
    };
    // b first, then a: without identity checks a's alias row would look like a survivor
    let plan = Plan {
        ops: vec![op(&pb, sb, mb), op(&pa, sa, ma)],
    };
    apply(
        &mut store,
        &plan,
        &FakeBin::new(&tmp.path().join("bin")),
        &ScanControl::new(),
    )
    .unwrap();
    assert!(
        root.join("a.bin").exists() || root.join("b.bin").exists(),
        "ít nhất một bản phải còn"
    );
}

#[test]
fn a_survivor_that_is_no_longer_a_plain_local_file_does_not_count() {
    let (mut e, p) = env();
    // pretend a.bin (the keeper) became cloud-only after the scan: size/mtime unchanged
    e.store
        .conn()
        .execute("UPDATE files SET flags = 2 WHERE path LIKE '%a.bin'", [])
        .unwrap();
    apply(&mut e.store, &p, &FakeBin::new(&e.bin), &ScanControl::new()).unwrap();
    let left = ["b.bin", "c.bin"].iter().filter(|n| e.root.join(n).exists()).count();
    assert_eq!(left, 1, "keeper không còn là bản cục bộ nên phải còn một trong b/c");
}

#[test]
fn undo_restores_this_ops_bin_entry_and_not_a_later_same_name_same_size_one() {
    use bo_core::testing::DirRecycler;
    let (mut e, p) = env();
    let rec = DirRecycler::new(e.bin.clone()).unwrap();
    let sum = apply(&mut e.store, &p, &rec, &ScanControl::new()).unwrap();
    assert_eq!(sum.done, 3);
    let victim: String = e
        .store
        .conn()
        .query_row(
            "SELECT path FROM ops WHERE state = 'done' ORDER BY seq LIMIT 1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    // The path is reused by a different file (same size), which the user deletes outside the app later.
    let mine = rec.locate(&victim, 70_000).unwrap();
    fs::write(&victim, vec![9u8; 70_000]).unwrap();
    let later = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
        + 3600;
    rec.recycle_at(Path::new(&victim), later).unwrap();
    let newest = rec.locate(&victim, 70_000).unwrap();
    assert_ne!(
        newest.data_path, mine.data_path,
        "locate không cửa sổ chọn mục mới nhất (nguy cơ)"
    );
    let u = undo(&mut e.store, sum.batch_id, &rec).unwrap();
    assert_eq!(u.restored, 3);
    assert_eq!(
        fs::read(&victim).unwrap(),
        vec![1u8; 70_000],
        "khôi phục đúng file của thao tác"
    );
}

#[test]
fn bin_entry_deleted_before_the_op_does_not_make_a_permanent_delete_look_recycled() {
    use bo_core::testing::DirRecycler;
    struct Permanent<'a>(&'a DirRecycler);
    impl Recycler for Permanent<'_> {
        fn recycle(&self, p: &Path) -> io::Result<()> {
            fs::remove_file(p)
        }
        fn locate(&self, p: &str, s: u64) -> Option<BinEntry> {
            self.0.locate(p, s)
        }
        fn locate_in(&self, p: &str, s: u64, w: Option<bo_core::executor::BinWindow>) -> Option<BinEntry> {
            self.0.locate_in(p, s, w)
        }
        fn restore(&self, e: &BinEntry, t: &Path) -> Result<(), RestoreError> {
            self.0.restore(e, t)
        }
    }
    let (mut e, p) = env();
    let rec = DirRecycler::new(e.bin.clone()).unwrap();
    // Every victim path already has an old same-size entry in the bin (deleted outside the app long ago).
    for o in p.executable() {
        let keep = fs::read(&o.path).unwrap();
        let mtime = fs::metadata(&o.path).unwrap().modified().unwrap();
        rec.recycle_at(Path::new(&o.path), 1_000_000).unwrap();
        fs::write(&o.path, keep).unwrap();
        fs::File::options()
            .write(true)
            .open(&o.path)
            .unwrap()
            .set_modified(mtime)
            .unwrap();
    }
    let sum = apply(&mut e.store, &p, &Permanent(&rec), &ScanControl::new()).unwrap();
    assert_eq!(
        (sum.done, sum.failed),
        (0, 3),
        "mục cũ trong Thùng rác không được tính là của thao tác"
    );
    assert!(
        states(&e.store)
            .iter()
            .all(|(_, st, r)| st == "failed" && r.as_deref() == Some("not_recycled"))
    );
}
