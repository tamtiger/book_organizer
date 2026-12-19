mod common;

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use bo_core::control::ScanControl;
use bo_core::csv::{cell, document};
use bo_core::service::{AssignDto, Service, SuggestionFilterDto};
use bo_core::testing::DirRecycler;
use common::*;

#[test]
fn cells_are_quoted_and_formulas_neutralised() {
    assert_eq!(cell("plain"), "plain");
    assert_eq!(cell("a,b"), "\"a,b\"");
    assert_eq!(cell("say \"hi\""), "\"say \"\"hi\"\"\"");
    assert_eq!(cell("two\nlines"), "\"two\nlines\"");
    assert_eq!(cell("=SUM(A1)"), "'=SUM(A1)");
    assert_eq!(cell("-1+1"), "'-1+1");
    assert_eq!(cell("@cmd"), "'@cmd");
    assert_eq!(cell("+84 123"), "'+84 123");
    assert_eq!(cell("Đắc nhân tâm"), "Đắc nhân tâm");
    let d = document(&["A", "B"], &[vec!["1".into(), "x,y".into()]]);
    assert_eq!(d, "\u{feff}A,B\r\n1,\"x,y\"\r\n");
}

struct Env {
    tmp: tempfile::TempDir,
    root: PathBuf,
    svc: Service,
}

fn env() -> Env {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("lib");
    fs::create_dir_all(&root).unwrap();
    let svc = bo_core::testing::with_test_extensions(Service::new(
        tmp.path().join("bo.db"),
        Arc::new(DirRecycler::new(tmp.path().join("bin")).unwrap()),
    ));
    Env { tmp, root, svc }
}

fn scan(e: &Env) {
    e.svc
        .scan(std::slice::from_ref(&e.root), &[], &ScanControl::new(), &mut |_| {})
        .unwrap();
}

fn dest(e: &Env, name: &str) -> String {
    e.tmp.path().join(name).to_string_lossy().into_owned()
}

fn read(path: &str) -> String {
    String::from_utf8(fs::read(path).unwrap()).unwrap()
}

#[test]
fn exports_books_with_topic_and_honours_the_filter() {
    let e = env();
    fs::write(e.root.join("a.epub"), epub_full("Nấu ăn, gia đình", "Au", "a", "", "")).unwrap();
    fs::write(e.root.join("b.epub"), epub_full("=HYPERLINK(\"x\")", "Au", "b", "", "")).unwrap();
    scan(&e);
    let topic = e.svc.add_topic("Ẩm thực", None, &[]).unwrap().id;
    let id = e
        .svc
        .suggestions(&Default::default())
        .unwrap()
        .items
        .iter()
        .find(|i| i.path.ends_with("a.epub"))
        .unwrap()
        .file_id;
    e.svc
        .assign(&AssignDto {
            file_ids: vec![id],
            topic_id: Some(topic),
            remember: None,
        })
        .unwrap();
    let out = dest(&e, "books.csv");
    let r = e
        .svc
        .export_csv("books", &out, &SuggestionFilterDto::default(), false)
        .unwrap();
    assert_eq!(r.rows, 2);
    let text = read(&out);
    assert!(text.starts_with('\u{feff}'), "BOM cho Excel");
    assert!(text.contains("Đường dẫn,Tiêu đề,Tác giả"), "{text}");
    assert!(text.contains("\"Nấu ăn, gia đình\""), "{text}");
    assert!(text.contains("Ẩm thực,assigned,1.00"), "{text}");
    assert!(text.contains("'=HYPERLINK"), "công thức bị vô hiệu: {text}");
    assert!(text.ends_with("\r\n"));
    assert!(
        !e.tmp
            .path()
            .join(format!(".bo-export-{}.part", std::process::id()))
            .exists()
    );
    // only the assigned book
    let out2 = dest(&e, "assigned.csv");
    let f = SuggestionFilterDto {
        level: Some("assigned".into()),
        ..Default::default()
    };
    assert_eq!(e.svc.export_csv("books", &out2, &f, false).unwrap().rows, 1);
}

#[test]
fn exports_more_than_one_page_of_books() {
    let e = env();
    for i in 0..620 {
        fs::write(
            e.root.join(format!("f{i:03}.epub")),
            epub_full(&format!("T{i}"), "Au", &format!("f{i}"), "", ""),
        )
        .unwrap();
    }
    scan(&e);
    let out = dest(&e, "all.csv");
    assert_eq!(
        e.svc
            .export_csv("books", &out, &Default::default(), false)
            .unwrap()
            .rows,
        620
    );
    assert_eq!(read(&out).matches("\r\n").count(), 621);
}

#[test]
fn exports_duplicate_groups_marking_the_kept_copy() {
    let e = env();
    let body = vec![7u8; 60_000];
    fs::write(e.root.join("one.bin"), &body).unwrap();
    fs::write(e.root.join("two.bin"), &body).unwrap();
    scan(&e);
    let out = dest(&e, "dup.csv");
    let r = e
        .svc
        .export_csv("duplicates", &out, &Default::default(), false)
        .unwrap();
    assert_eq!(r.rows, 2);
    let text = read(&out);
    assert_eq!(text.matches(",có,").count(), 1, "đúng một bản được giữ: {text}");
    assert_eq!(text.matches(",không").count(), 1, "{text}");
    assert!(text.contains("60000"));
}

#[test]
fn refuses_unsafe_or_wrong_destinations_and_never_overwrites_silently() {
    let e = env();
    scan(&e);
    let f = SuggestionFilterDto::default();
    let code = |d: &str, k: &str, o: bool| e.svc.export_csv(k, d, &f, o).unwrap_err().code;
    assert_eq!(code("relative.csv", "books", false), "bad_export");
    assert_eq!(code(&dest(&e, "x.txt"), "books", false), "bad_export");
    assert_eq!(code(&dest(&e, "no_dir/x.csv"), "books", false), "bad_export");
    assert_eq!(code(&dest(&e, "x.csv"), "other", false), "bad_export");
    fs::create_dir(e.tmp.path().join("folder.csv")).unwrap();
    assert_eq!(code(&dest(&e, "folder.csv"), "books", true), "bad_export");
    let out = dest(&e, "keep.csv");
    fs::write(&out, "mine").unwrap();
    assert_eq!(code(&out, "books", false), "export_exists");
    assert_eq!(read(&out), "mine", "không ghi đè khi chưa cho phép");
    assert_eq!(e.svc.export_csv("books", &out, &f, true).unwrap().rows, 0);
    assert!(read(&out).starts_with('\u{feff}'));
}
