use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use bo_core::control::ScanControl;
use bo_core::dedupe::exact_groups;
use bo_core::hasher::hash_pending;
use bo_core::scanner::{ScanOptions, scan};
use bo_core::store::Store;
use unicode_normalization::UnicodeNormalization;

fn at(secs: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(secs)
}

fn w(root: &Path, name: &str, data: &[u8], mtime: u64) {
    let p = root.join(name);
    if let Some(d) = p.parent() {
        fs::create_dir_all(d).unwrap();
    }
    fs::write(&p, data).unwrap();
    fs::File::options()
        .write(true)
        .open(&p)
        .unwrap()
        .set_modified(at(mtime))
        .unwrap();
}

fn indexed(root: &Path) -> Store {
    let mut store = Store::open_in_memory().unwrap();
    let ctl = ScanControl::new();
    scan(
        &mut store,
        &[root.to_path_buf()],
        &ScanOptions::default(),
        &ctl,
        &mut |_| {},
    )
    .unwrap();
    hash_pending(&mut store, &ctl, &mut |_| {}).unwrap();
    store
}

fn names(g: &bo_core::dedupe::Group) -> Vec<String> {
    g.members
        .iter()
        .map(|m| m.path.rsplit('\\').next().unwrap().to_string())
        .collect()
}

#[test]
fn groups_only_real_duplicates() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    let same = vec![7u8; 70_000];
    w(r, "a/one.pdf", &same, 3000);
    w(r, "b/two.pdf", &same, 1000);
    w(r, "c/three.pdf", &same, 2000);
    w(r, "empty1.pdf", b"", 10);
    w(r, "empty2.pdf", b"", 10);
    w(r, "unique.pdf", b"only me", 10);
    // same size, same head/tail, different middle
    let mut x = vec![1u8; 200_000];
    let mut y = x.clone();
    x[100_000] = 9;
    y[100_000] = 8;
    w(r, "x.bin", &x, 10);
    w(r, "y.bin", &y, 10);
    // a hardlink pair is one physical file, not a duplicate
    w(r, "h/orig.bin", &vec![5u8; 30_000], 10);
    fs::hard_link(r.join("h/orig.bin"), r.join("h/link.bin")).unwrap();

    let groups = exact_groups(&indexed(r)).unwrap();
    assert_eq!(groups.len(), 1, "{:?}", groups.iter().map(names).collect::<Vec<_>>());
    let g = &groups[0];
    assert_eq!(g.size, 70_000);
    assert_eq!(g.members.len(), 3);
    assert_eq!(
        names(g),
        ["two.pdf", "three.pdf", "one.pdf"],
        "thứ tự ưu tiên: cũ nhất trước"
    );
    assert_eq!(g.keep, 0);
    assert!(g.keep_reason.contains("cũ nhất"), "{}", g.keep_reason);
    let total: u64 = g.reclaimable_by_volume.values().sum();
    assert_eq!(total, 2 * 70_000);
    assert_eq!(g.reclaimable_by_volume.len(), 1);
}

#[test]
fn hardlinked_member_does_not_inflate_reclaimable_space() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    let data = vec![3u8; 50_000];
    w(r, "orig.bin", &data, 1000); // oldest: kept
    fs::hard_link(r.join("orig.bin"), r.join("link.bin")).unwrap();
    w(r, "copy.bin", &data, 2000);
    let g = &exact_groups(&indexed(r)).unwrap()[0];
    assert_eq!(g.members.len(), 3);
    assert_eq!(
        g.reclaimable_by_volume.values().sum::<u64>(),
        50_000,
        "chỉ bản copy thật sự giải phóng chỗ"
    );
}

#[test]
fn names_equal_after_nfc_still_group() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    let nfd: String = "Lập trình.pdf".nfd().collect();
    let nfc: String = "Lập trình.pdf".nfc().collect();
    let data = vec![4u8; 9_000];
    w(r, &nfd, &data, 100);
    w(r, &format!("sub/{nfc}"), &data, 200);
    let groups = exact_groups(&indexed(r)).unwrap();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].members.len(), 2);
}

#[test]
fn error_cloud_only_and_reparse_rows_are_never_grouped() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    let data = vec![6u8; 8_000];
    for n in ["a.bin", "b.bin", "c.bin", "d.bin", "e.bin"] {
        w(r, n, &data, 100);
    }
    let store = indexed(r);
    // a, b stay normal; poison c (error), d (cloud_only), e (reparse) but keep their hashes
    for (name, set) in [
        ("c.bin", "status = 'error'"),
        ("d.bin", "flags = 2"),
        ("e.bin", "flags = 1"),
    ] {
        store
            .conn()
            .execute(
                &format!("UPDATE files SET {set} WHERE path LIKE ?1"),
                [format!("%{name}")],
            )
            .unwrap();
    }
    let g = exact_groups(&store).unwrap();
    assert_eq!(g.len(), 1);
    assert_eq!(names(&g[0]), ["a.bin", "b.bin"]);
}

#[test]
fn keep_choice_breaks_ties_by_shorter_path_then_alphabet_and_is_stable() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    let data = vec![2u8; 6_000];
    w(r, "zz/long_name_copy.bin", &data, 500);
    w(r, "b.bin", &data, 500);
    w(r, "a.bin", &data, 500);
    let store = indexed(r);
    let g1 = exact_groups(&store).unwrap();
    assert_eq!(names(&g1[0]), ["a.bin", "b.bin", "long_name_copy.bin"]);
    assert!(g1[0].keep_reason.contains("chữ cái"), "{}", g1[0].keep_reason);
    let g2 = exact_groups(&store).unwrap();
    assert_eq!(names(&g1[0]), names(&g2[0]));
}

#[test]
fn reclaimable_is_split_by_volume() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    let data = vec![8u8; 10_000];
    w(r, "a.bin", &data, 100);
    w(r, "b.bin", &data, 200);
    w(r, "c.bin", &data, 300);
    let store = indexed(r);
    // pretend c.bin lives on another volume
    store
        .conn()
        .execute("UPDATE files SET volume_id = 'OTHER000' WHERE path LIKE '%c.bin'", [])
        .unwrap();
    let g = &exact_groups(&store).unwrap()[0];
    assert_eq!(g.reclaimable_by_volume.len(), 2);
    assert_eq!(g.reclaimable_by_volume["OTHER000"], 10_000);
}

#[test]
fn shorter_path_is_the_reason_when_dates_tie_and_lengths_differ() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    let data = vec![2u8; 6_000];
    w(r, "zz/long_name_copy.bin", &data, 500);
    w(r, "b.bin", &data, 500);
    let g = &exact_groups(&indexed(r)).unwrap()[0];
    assert_eq!(names(g), ["b.bin", "long_name_copy.bin"]);
    assert!(g.keep_reason.contains("đường dẫn ngắn nhất"), "{}", g.keep_reason);
}
