mod common;

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use bo_core::control::ScanControl;
use bo_core::service::{Service, SuggestionFilterDto};
use bo_core::testing::DirRecycler;
use common::*;

struct Env {
    _tmp: tempfile::TempDir,
    root: PathBuf,
    svc: Service,
}

fn env() -> Env {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("lib");
    fs::create_dir_all(&root).unwrap();
    let svc = Service::new(
        tmp.path().join("bo.db"),
        Arc::new(DirRecycler::new(tmp.path().join("bin")).unwrap()),
    );
    Env { _tmp: tmp, root, svc }
}

fn put(e: &Env, name: &str) {
    fs::write(e.root.join(name), epub_full(name, "Au", name, "", "")).unwrap();
}

fn scan(e: &Env) {
    e.svc
        .scan(std::slice::from_ref(&e.root), &[], &ScanControl::new(), &mut |_| {})
        .unwrap();
}

fn page(e: &Env, only_new: bool) -> bo_core::service::SuggestionPageDto {
    e.svc
        .suggestions(&SuggestionFilterDto {
            only_new,
            limit: 500,
            ..Default::default()
        })
        .unwrap()
}

fn names(p: &bo_core::service::SuggestionPageDto) -> Vec<String> {
    p.items
        .iter()
        .map(|i| i.path.rsplit('\\').next().unwrap().to_string())
        .collect()
}

#[test]
fn the_first_scan_is_the_baseline_and_nothing_is_new() {
    let e = env();
    assert_eq!(page(&e, false).new_count, 0);
    put(&e, "a.epub");
    put(&e, "b.epub");
    scan(&e);
    let p = page(&e, false);
    assert_eq!((p.total, p.new_count), (2, 0));
    assert!(p.items.iter().all(|i| !i.is_new));
    assert_eq!(page(&e, true).total, 0);
}

#[test]
fn books_added_later_are_new_until_cleared() {
    let e = env();
    put(&e, "a.epub");
    scan(&e);
    put(&e, "n1.epub");
    put(&e, "n2.epub");
    scan(&e);
    let p = page(&e, false);
    assert_eq!((p.total, p.new_count), (3, 2));
    let only = page(&e, true);
    assert_eq!(only.total, 2);
    let mut n = names(&only);
    n.sort();
    assert_eq!(n, ["n1.epub", "n2.epub"]);
    assert!(only.items.iter().all(|i| i.is_new));
    // a rescan does not make an existing new book old or an old book new
    scan(&e);
    assert_eq!(page(&e, false).new_count, 2);
    e.svc.mark_new_reviewed().unwrap();
    let after = page(&e, false);
    assert_eq!((after.total, after.new_count), (3, 0));
    assert_eq!(page(&e, true).total, 0);
    put(&e, "n3.epub");
    scan(&e);
    assert_eq!(names(&page(&e, true)), ["n3.epub"]);
}

#[test]
fn a_modified_book_is_not_new_and_a_cancelled_first_scan_sets_no_baseline() {
    let e = env();
    put(&e, "a.epub");
    let ctl = ScanControl::new();
    ctl.cancel();
    e.svc
        .scan(std::slice::from_ref(&e.root), &[], &ctl, &mut |_| {})
        .unwrap();
    assert!(
        e.svc.last_scan_roots().unwrap().is_empty(),
        "quét bị hủy không ghi nhớ thư mục"
    );
    scan(&e);
    fs::write(e.root.join("a.epub"), epub_full("changed", "Au", "a", "", "")).unwrap();
    scan(&e);
    assert_eq!(page(&e, false).new_count, 0, "sửa nội dung không làm sách thành mới");
}

#[test]
fn the_text_filter_applies_to_the_new_count_and_only_new_composes_with_it() {
    let e = env();
    put(&e, "a.epub");
    scan(&e);
    put(&e, "rust_book.epub");
    put(&e, "cook_book.epub");
    scan(&e);
    let p = e
        .svc
        .suggestions(&SuggestionFilterDto {
            only_new: true,
            query: Some("RUST".into()),
            limit: 500,
            ..Default::default()
        })
        .unwrap();
    assert_eq!((p.total, p.new_count), (1, 1));
}

#[test]
fn the_last_scan_folders_are_remembered() {
    let e = env();
    assert!(e.svc.last_scan_roots().unwrap().is_empty());
    put(&e, "a.epub");
    scan(&e);
    assert_eq!(
        e.svc.last_scan_roots().unwrap(),
        vec![e.root.to_string_lossy().into_owned()]
    );
}
