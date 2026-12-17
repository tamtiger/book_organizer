//! Hashing and metadata extraction write in batches: few commits (fsyncs), same results.

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use bo_core::bookmeta::extract_pending;
use bo_core::control::ScanControl;
use bo_core::hasher::hash_pending;
use bo_core::namehint::NameOrder;
use bo_core::scanner::{ScanOptions, scan};
use bo_core::store::Store;

const N: usize = 1200;

fn commit_counter(store: &mut Store) -> Arc<AtomicU64> {
    let n = Arc::new(AtomicU64::new(0));
    let n2 = n.clone();
    let _ = store.conn_mut().commit_hook(Some(move || {
        n2.fetch_add(1, Ordering::SeqCst);
        false
    }));
    n
}

/// N files of the same size and different content, so every one needs a head+tail hash.
fn library(n: usize) -> (tempfile::TempDir, Store) {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("lib");
    fs::create_dir_all(&root).unwrap();
    for i in 0..n {
        let mut data = format!("book number {i:06}").into_bytes();
        data.resize(3000, (i % 251) as u8);
        fs::write(root.join(format!("Tac Gia - Sach {i}.bin")), data).unwrap();
    }
    let mut store = Store::open(&tmp.path().join("bo.db")).unwrap();
    scan(
        &mut store,
        &[root],
        &ScanOptions::default(),
        &ScanControl::new(),
        &mut |_| {},
    )
    .unwrap();
    (tmp, store)
}

fn max_commits(rows: usize) -> u64 {
    rows.div_ceil(500) as u64 + 1
}

#[test]
fn hashing_commits_in_batches_with_identical_hashes() {
    let (_tmp, mut store) = library(N);
    let commits = commit_counter(&mut store);
    let stats = hash_pending(&mut store, &ScanControl::new(), &mut |_| {}).unwrap();
    assert_eq!(stats.head_tail_hashed, N as u64);
    let c = commits.load(Ordering::SeqCst);
    assert!(c <= max_commits(N), "{c} commits for {N} rows");

    let mut st = store
        .conn()
        .prepare("SELECT path, hash_head, hash_tail FROM files")
        .unwrap();
    let rows: Vec<(String, Vec<u8>, Vec<u8>)> = st
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(rows.len(), N);
    for (path, head, tail) in rows {
        let data = fs::read(Path::new(&path)).unwrap();
        assert_eq!(head, blake3::hash(&data[..(64 * 1024).min(data.len())]).as_bytes());
        assert_eq!(
            tail,
            blake3::hash(&data[data.len() - (64 * 1024).min(data.len())..]).as_bytes()
        );
    }
}

#[test]
fn cancelled_hashing_keeps_every_finished_row() {
    let (_tmp, mut store) = library(N);
    let ctl = ScanControl::new();
    let mut seen = 0;
    let stats = hash_pending(&mut store, &ctl, &mut |_| {
        seen += 1;
        if seen == 700 {
            ctl.cancel();
        }
    })
    .unwrap();
    assert_eq!(stats.head_tail_hashed, 700);
    let done: i64 = store
        .conn()
        .query_row("SELECT COUNT(*) FROM files WHERE hash_head IS NOT NULL", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(done, 700, "rows hashed before the cancel are committed");
    assert!(store.conn().is_autocommit(), "no transaction is left open");
    // a second run finishes the rest
    let again = hash_pending(&mut store, &ScanControl::new(), &mut |_| {}).unwrap();
    assert_eq!(again.head_tail_hashed, (N - 700) as u64);
}

#[test]
fn metadata_commits_in_batches_with_identical_rows() {
    let (_tmp, mut store) = library(N);
    let commits = commit_counter(&mut store);
    let st = extract_pending(&mut store, &ScanControl::new(), NameOrder::default(), &mut |_| {}).unwrap();
    assert_eq!(st.read, N as u64);
    let c = commits.load(Ordering::SeqCst);
    assert!(c <= max_commits(N), "{c} commits for {N} rows");
    let (rows, titled): (i64, i64) = store
        .conn()
        .query_row(
            "SELECT COUNT(*), SUM(title_src = 'filename' AND author_src = 'filename') FROM book_meta",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!((rows, titled), (N as i64, N as i64));
    let t: String = store
        .conn()
        .query_row(
            "SELECT title FROM book_meta b JOIN files f ON f.id = b.file_id WHERE f.name_nfc = 'Tac Gia - Sach 7.bin'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(t, "Tac Gia"); // default name order: title first, as before batching
}

#[test]
fn cancelled_metadata_keeps_every_finished_row() {
    let (_tmp, mut store) = library(N);
    let ctl = ScanControl::new();
    let st = extract_pending(&mut store, &ctl, NameOrder::default(), &mut |n| {
        if n == 300 {
            ctl.cancel();
        }
    })
    .unwrap();
    assert!(st.cancelled);
    let rows: i64 = store
        .conn()
        .query_row("SELECT COUNT(*) FROM book_meta", [], |r| r.get(0))
        .unwrap();
    assert_eq!(rows as u64, st.read);
    assert_eq!(st.read, 300);
    assert!(store.conn().is_autocommit());
}
