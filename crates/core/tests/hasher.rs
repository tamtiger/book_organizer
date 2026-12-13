use std::fs;
use std::path::{Path, PathBuf};

use bo_core::control::ScanControl;
use bo_core::hasher::{HashStats, hash_pending};
use bo_core::scanner::{ScanOptions, scan};
use bo_core::store::Store;

fn bytes(seed: u8, n: usize) -> Vec<u8> {
    (0..n).map(|i| (i as u8).wrapping_mul(31).wrapping_add(seed)).collect()
}

fn scan_and_hash(store: &mut Store, root: &Path) -> HashStats {
    let ctl = ScanControl::new();
    scan(store, &[root.to_path_buf()], &ScanOptions::default(), &ctl, &mut |_| {}).unwrap();
    hash_pending(store, &ctl, &mut |_| {}).unwrap()
}

struct H {
    head: Option<Vec<u8>>,
    tail: Option<Vec<u8>>,
    full: Option<Vec<u8>>,
}

fn hashes(store: &Store, suffix: &str) -> H {
    store
        .conn()
        .query_row(
            "SELECT hash_head, hash_tail, hash_full FROM files WHERE path LIKE ?1",
            [format!("%{suffix}")],
            |r| {
                Ok(H {
                    head: r.get(0)?,
                    tail: r.get(1)?,
                    full: r.get(2)?,
                })
            },
        )
        .unwrap_or_else(|_| panic!("không thấy {suffix}"))
}

fn w(root: &Path, name: &str, data: &[u8]) -> PathBuf {
    let p = root.join(name);
    fs::write(&p, data).unwrap();
    p
}

/// Builds the funnel scenario used by several tests.
fn funnel_tree(root: &Path) {
    w(root, "unique.bin", &bytes(1, 5_001)); // unique size
    w(root, "empty.bin", b"");
    w(root, "empty2.bin", b"");
    let same = bytes(2, 70_000);
    w(root, "same1.bin", &same);
    w(root, "same2.bin", &same);
    // same size, same first/last 64 KB, different middle (needs size > 128 KB)
    let (head, tail) = (bytes(3, 64 * 1024), bytes(4, 64 * 1024));
    let mid_a = vec![0xAA; 40_000];
    let mid_b = vec![0xBB; 40_000];
    w(root, "mid1.bin", &[head.clone(), mid_a, tail.clone()].concat());
    w(root, "mid2.bin", &[head, mid_b, tail].concat());
    // same size, different first bytes: stops after the head/tail stage
    let mut d1 = bytes(5, 9_000);
    let mut d2 = d1.clone();
    d1[0] = 1;
    d2[0] = 2;
    w(root, "diffhead1.bin", &d1);
    w(root, "diffhead2.bin", &d2);
    // a hardlink pair plus an independent copy: 3 paths, 2 physical files
    let hl = bytes(6, 30_000);
    let orig = w(root, "hl_orig.bin", &hl);
    fs::hard_link(&orig, root.join("hl_link.bin")).unwrap();
    w(root, "hl_copy.bin", &hl);
}

#[test]
fn funnel_hashes_only_what_is_needed() {
    let dir = tempfile::tempdir().unwrap();
    funnel_tree(dir.path());
    let mut store = Store::open_in_memory().unwrap();
    let stats = scan_and_hash(&mut store, dir.path());

    for name in ["unique.bin", "empty.bin", "empty2.bin"] {
        let h = hashes(&store, name);
        assert!(
            h.head.is_none() && h.tail.is_none() && h.full.is_none(),
            "{name} không được hash"
        );
    }
    let (s1, s2) = (hashes(&store, "same1.bin"), hashes(&store, "same2.bin"));
    assert!(s1.full.is_some());
    assert_eq!(s1.full, s2.full);

    let (m1, m2) = (hashes(&store, "mid1.bin"), hashes(&store, "mid2.bin"));
    assert_eq!((&m1.head, &m1.tail), (&m2.head, &m2.tail));
    assert!(m1.full.is_some() && m2.full.is_some());
    assert_ne!(m1.full, m2.full, "khác ở giữa thì hash_full phải khác");

    let (d1, d2) = (hashes(&store, "diffhead1.bin"), hashes(&store, "diffhead2.bin"));
    assert!(d1.head.is_some() && d1.head != d2.head);
    assert!(
        d1.full.is_none() && d2.full.is_none(),
        "đầu khác nhau thì không cần hash toàn bộ"
    );

    let (o, l, c) = (
        hashes(&store, "hl_orig.bin"),
        hashes(&store, "hl_link.bin"),
        hashes(&store, "hl_copy.bin"),
    );
    assert!(o.full.is_some());
    assert_eq!(o.full, c.full);
    assert_eq!(l.full, c.full);
    // physical files hashed: same1, same2, mid1, mid2, hl(1 for orig+link), hl_copy = 6 full;
    // head/tail: those 6 + diffhead1, diffhead2 = 8
    assert_eq!(stats.full_hashed, 6, "{stats:?}");
    assert_eq!(stats.head_tail_hashed, 8, "{stats:?}");
    assert_eq!(stats.files_read, 14, "{stats:?}");
}

#[test]
fn rescan_of_an_unchanged_tree_reads_and_hashes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    funnel_tree(dir.path());
    let mut store = Store::open_in_memory().unwrap();
    scan_and_hash(&mut store, dir.path());
    let again = scan_and_hash(&mut store, dir.path());
    assert_eq!(
        (again.full_hashed, again.head_tail_hashed, again.files_read),
        (0, 0, 0),
        "{again:?}"
    );
}

#[test]
fn renamed_and_moved_files_keep_their_hash() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    let data = bytes(9, 50_000);
    let a = w(r, "a.bin", &data);
    w(r, "b.bin", &data);
    let mut store = Store::open_in_memory().unwrap();
    scan_and_hash(&mut store, r);
    let before = hashes(&store, "a.bin").full.unwrap();
    fs::create_dir(r.join("moved")).unwrap();
    fs::rename(&a, r.join("moved").join("renamed.bin")).unwrap();
    let stats = scan_and_hash(&mut store, r);
    assert_eq!((stats.full_hashed, stats.files_read), (0, 0), "{stats:?}");
    assert_eq!(hashes(&store, "renamed.bin").full.unwrap(), before);
    let n: i64 = store
        .conn()
        .query_row("SELECT COUNT(*) FROM files", [], |x| x.get(0))
        .unwrap();
    assert_eq!(n, 2, "bản ghi đường dẫn cũ phải biến mất");
}

#[test]
fn changed_content_is_hashed_again() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    let data = bytes(8, 40_000);
    w(r, "x1.bin", &data);
    let x2 = w(r, "x2.bin", &data);
    let mut store = Store::open_in_memory().unwrap();
    scan_and_hash(&mut store, r);
    assert_eq!(hashes(&store, "x1.bin").full, hashes(&store, "x2.bin").full);
    fs::write(&x2, bytes(7, 40_001)).unwrap(); // new size and mtime
    let stats = scan_and_hash(&mut store, r);
    assert!(hashes(&store, "x2.bin").full.is_none() || hashes(&store, "x1.bin").full != hashes(&store, "x2.bin").full);
    assert_eq!(
        stats.files_read, 0,
        "x2 không còn cùng size với file nào: không cần hash {stats:?}"
    );
    // add a third same-size file so x2 is hashed again
    w(r, "x3.bin", &bytes(7, 40_001));
    let stats = scan_and_hash(&mut store, r);
    assert_eq!(stats.full_hashed, 2, "{stats:?}");
    assert_eq!(hashes(&store, "x2.bin").full, hashes(&store, "x3.bin").full);
}

#[test]
fn hasher_defaults_to_one_read_thread_and_reports_monotonic_progress() {
    assert_eq!(bo_core::hasher::DEFAULT_READ_THREADS, 1);
    let dir = tempfile::tempdir().unwrap();
    funnel_tree(dir.path());
    let mut store = Store::open_in_memory().unwrap();
    let ctl = ScanControl::new();
    scan(
        &mut store,
        &[dir.path().to_path_buf()],
        &ScanOptions::default(),
        &ctl,
        &mut |_| {},
    )
    .unwrap();
    let mut seen = vec![];
    hash_pending(&mut store, &ctl, &mut |p| seen.push(p.files_hashed)).unwrap();
    assert!(!seen.is_empty() && seen.windows(2).all(|w| w[0] <= w[1]), "{seen:?}");
}

#[test]
fn cancelled_hashing_can_be_resumed() {
    let dir = tempfile::tempdir().unwrap();
    funnel_tree(dir.path());
    let mut store = Store::open_in_memory().unwrap();
    let ctl = ScanControl::new();
    scan(
        &mut store,
        &[dir.path().to_path_buf()],
        &ScanOptions::default(),
        &ctl,
        &mut |_| {},
    )
    .unwrap();
    let c2 = ctl.clone();
    let first = hash_pending(&mut store, &ctl, &mut |p| {
        if p.files_hashed >= 2 {
            c2.cancel();
        }
    })
    .unwrap();
    assert!(first.head_tail_hashed < 8);
    let fresh = ScanControl::new();
    let rest = hash_pending(&mut store, &fresh, &mut |_| {}).unwrap();
    assert_eq!(first.head_tail_hashed + rest.head_tail_hashed, 8);
    assert_eq!(first.full_hashed + rest.full_hashed, 6);
}
