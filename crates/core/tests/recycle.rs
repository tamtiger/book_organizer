//! Uses the real Windows Recycle Bin, but only with small files these tests create in a temp
//! folder. Each test cleans the bin entries it made.

use std::fs;
use std::path::{Path, PathBuf};

use bo_core::control::ScanControl;
use bo_core::executor::{Recycler, apply, undo};
use bo_core::planner::{OpStatus, Plan, PlannedOp};
use bo_core::recycle::{WinRecycler, volume_caps};
use bo_core::scanner::mtime_nanos;
use bo_core::store::Store;

/// Content of the keeper every test registers; the executor re-hashes it before recycling.
const KEEPER_DATA: &[u8] = b"x";

/// Register an untouched copy of `data` in the store (with its real hash) so the executor sees a
/// surviving copy.
fn keeper(store: &Store, dir: &Path, data: &[u8]) {
    let p = dir.join("bo_recycle_keeper.bin");
    fs::write(&p, data).unwrap();
    let m = fs::metadata(&p).unwrap();
    store
        .conn()
        .execute("INSERT INTO roots (path) VALUES ('R')", [])
        .unwrap();
    store
        .conn()
        .execute(
            "INSERT INTO files (root_id, path, name_nfc, size, mtime, hash_full, status) VALUES (1, ?1, 'k', ?2, ?3, ?4, 'ok')",
            rusqlite::params![p.to_string_lossy(), m.len() as i64, mtime_nanos(&m), blake3::hash(data).as_bytes().to_vec()],
        )
        .unwrap();
}

fn make(dir: &Path, name: &str, data: &[u8]) -> (PathBuf, PlannedOp) {
    let p = dir.join(name);
    fs::write(&p, data).unwrap();
    let m = fs::metadata(&p).unwrap();
    let op = PlannedOp {
        file_row_id: 0,
        path: p.to_string_lossy().into_owned(),
        group_hash: blake3::hash(KEEPER_DATA).as_bytes().to_vec(),
        volume_id: None,
        pre_size: m.len() as i64,
        pre_mtime: mtime_nanos(&m),
        status: OpStatus::Planned,
    };
    (p, op)
}

/// Remove the bin entry (data + info) for a path this test deleted.
fn purge(path: &Path, size: u64) {
    if let Some(e) = WinRecycler.locate(&path.to_string_lossy(), size) {
        let _ = fs::remove_file(&e.data_path);
        if let Some(i) = e.info_path {
            let _ = fs::remove_file(i);
        }
    }
}

fn state_and_reason(store: &Store) -> (String, Option<String>) {
    store
        .conn()
        .query_row("SELECT state, reason FROM ops ORDER BY id LIMIT 1", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap()
}

#[test]
fn file_goes_to_the_real_bin_and_undo_restores_the_same_bytes() {
    let tmp = tempfile::tempdir().unwrap();
    let data: Vec<u8> = (0..4096u32).map(|i| (i * 7 % 251) as u8).collect();
    let (p, op) = make(tmp.path(), "bo_recycle_test.bin", &data);
    let plan = Plan { ops: vec![op] };
    let mut store = Store::open_in_memory().unwrap();
    keeper(&store, tmp.path(), KEEPER_DATA);
    let s = apply(&mut store, &plan, &WinRecycler, &ScanControl::new()).unwrap();
    assert_eq!((s.done, s.failed), (1, 0), "{:?}", state_and_reason(&store));
    assert!(!p.exists(), "file gốc phải biến mất");
    let entry = WinRecycler
        .locate(&p.to_string_lossy(), data.len() as u64)
        .expect("phải thấy trong Thùng rác");
    assert!(entry.data_path.exists());
    assert_eq!(
        fs::read(&entry.data_path).unwrap(),
        data,
        "dữ liệu trong Thùng rác phải nguyên vẹn"
    );

    let u = undo(&mut store, s.batch_id, &WinRecycler).unwrap();
    assert_eq!((u.restored, u.skipped), (1, 0));
    assert_eq!(fs::read(&p).unwrap(), data, "khôi phục đúng nội dung");
    assert!(
        WinRecycler.locate(&p.to_string_lossy(), data.len() as u64).is_none(),
        "mục Thùng rác đã được dọn"
    );
}

#[test]
fn undo_never_overwrites_an_occupied_path() {
    let tmp = tempfile::tempdir().unwrap();
    let (p, op) = make(tmp.path(), "bo_recycle_occupied.bin", b"original bytes");
    let size = op.pre_size as u64;
    let mut store = Store::open_in_memory().unwrap();
    keeper(&store, tmp.path(), KEEPER_DATA);
    let s = apply(&mut store, &Plan { ops: vec![op] }, &WinRecycler, &ScanControl::new()).unwrap();
    assert_eq!(s.done, 1);
    fs::write(&p, b"someone else").unwrap();
    let u = undo(&mut store, s.batch_id, &WinRecycler).unwrap();
    assert_eq!((u.restored, u.skipped), (0, 1));
    assert_eq!(fs::read(&p).unwrap(), b"someone else");
    assert_eq!(
        state_and_reason(&store),
        ("undo_skipped".into(), Some("occupied".into()))
    );
    // owner leaves, retry restores
    fs::remove_file(&p).unwrap();
    assert_eq!(undo(&mut store, s.batch_id, &WinRecycler).unwrap().restored, 1);
    assert_eq!(fs::read(&p).unwrap(), b"original bytes");
    purge(&p, size);
}

#[test]
fn item_missing_from_the_bin_is_skipped_not_invented() {
    let tmp = tempfile::tempdir().unwrap();
    let (p, op) = make(tmp.path(), "bo_recycle_gone.bin", b"will be emptied");
    let size = op.pre_size;
    let mut store = Store::open_in_memory().unwrap();
    keeper(&store, tmp.path(), KEEPER_DATA);
    let s = apply(&mut store, &Plan { ops: vec![op] }, &WinRecycler, &ScanControl::new()).unwrap();
    assert_eq!(s.done, 1);
    purge(&p, size as u64); // user emptied the bin
    let u = undo(&mut store, s.batch_id, &WinRecycler).unwrap();
    assert_eq!((u.restored, u.skipped), (0, 1));
    assert_eq!(
        state_and_reason(&store),
        ("undo_skipped".into(), Some("not_in_bin".into()))
    );
    assert!(!p.exists());
}

#[test]
fn file_changed_since_the_plan_is_not_deleted_by_the_real_recycler() {
    let tmp = tempfile::tempdir().unwrap();
    let (p, op) = make(tmp.path(), "bo_recycle_changed.bin", b"before");
    fs::write(&p, b"after, longer").unwrap();
    let mut store = Store::open_in_memory().unwrap();
    let s = apply(&mut store, &Plan { ops: vec![op] }, &WinRecycler, &ScanControl::new()).unwrap();
    assert_eq!((s.done, s.skipped), (0, 1));
    assert_eq!(fs::read(&p).unwrap(), b"after, longer");
}

#[test]
fn volume_caps_block_network_paths_and_allow_local_fixed_drives() {
    assert!(!volume_caps(Path::new(r"\\server\share\books\a.pdf")).recycle_ok);
    assert!(!volume_caps(Path::new(r"\\?\UNC\server\share\a.pdf")).recycle_ok);
    let tmp = tempfile::tempdir().unwrap();
    assert!(volume_caps(tmp.path()).recycle_ok, "ổ cố định cục bộ có Thùng rác");
}

#[test]
fn lookup_is_bound_to_the_time_window_of_the_op() {
    use bo_core::executor::BinWindow;
    let tmp = tempfile::tempdir().unwrap();
    let (p, op) = make(tmp.path(), "bo_recycle_window.bin", b"window bytes");
    let plan = Plan { ops: vec![op] };
    let mut store = Store::open_in_memory().unwrap();
    keeper(&store, tmp.path(), KEEPER_DATA);
    let s = apply(&mut store, &plan, &WinRecycler, &ScanControl::new()).unwrap();
    assert_eq!(s.done, 1, "{:?}", state_and_reason(&store));
    let (a, b): (i64, i64) = store
        .conn()
        .query_row("SELECT started_at, ended_at FROM ops", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    assert!(a > 0 && b >= a, "nhật ký ghi cửa sổ thời gian của thao tác");
    let path = p.to_string_lossy();
    let inside = BinWindow {
        from: a as u64,
        to: Some(b as u64),
    };
    assert!(WinRecycler.locate_in(&path, 12, Some(inside)).is_some());
    let before = BinWindow {
        from: 1,
        to: Some(a as u64 - 3600),
    };
    assert!(
        WinRecycler.locate_in(&path, 12, Some(before)).is_none(),
        "mục xóa ngoài cửa sổ bị từ chối"
    );
    let after = BinWindow {
        from: b as u64 + 3600,
        to: None,
    };
    assert!(WinRecycler.locate_in(&path, 12, Some(after)).is_none());
    purge(&p, 12);
}

#[test]
fn path_longer_than_max_path_goes_through_the_recycler_with_a_long_path() {
    let tmp = tempfile::tempdir().unwrap();
    let mut dir = tmp.path().to_path_buf();
    while dir.as_os_str().len() < 280 {
        dir.push("long_segment_for_the_recycle_test_xx");
    }
    fs::create_dir_all(bo_core::scanner::long_path(&dir)).unwrap();
    let p = dir.join("bo_recycle_long.bin");
    fs::write(bo_core::scanner::long_path(&p), b"long bytes").unwrap();
    assert!(p.as_os_str().len() > 260);
    WinRecycler.recycle(&p).expect("đường dẫn dài phải qua được recycler");
    assert!(
        fs::symlink_metadata(bo_core::scanner::long_path(&p)).is_err(),
        "file đã rời chỗ cũ"
    );
    let e = WinRecycler
        .locate(&p.to_string_lossy(), 10)
        .expect("tìm thấy mục đường dẫn dài trong Thùng rác");
    WinRecycler.restore(&e, &p).unwrap();
    assert_eq!(fs::read(bo_core::scanner::long_path(&p)).unwrap(), b"long bytes");
    let _ = fs::remove_dir_all(bo_core::scanner::long_path(
        &tmp.path().join("long_segment_for_the_recycle_test_xx"),
    ));
}
