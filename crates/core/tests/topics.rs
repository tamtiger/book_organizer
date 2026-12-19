mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use bo_core::control::ScanControl;
use bo_core::service::{AssignDto, Service, SuggestionFilterDto};
use bo_core::testing::DirRecycler;
use common::*;

pub struct Env {
    pub tmp: tempfile::TempDir,
    pub root: PathBuf,
    pub svc: Service,
}

pub fn put(root: &Path, name: &str, data: &[u8]) {
    let p = root.join(name);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, data).unwrap();
}

fn env() -> Env {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("lib");
    fs::create_dir_all(&root).unwrap();
    let rec = DirRecycler::new(tmp.path().join("bin")).unwrap();
    let svc = bo_core::testing::with_test_extensions(Service::new(tmp.path().join("bo.db"), Arc::new(rec)));
    Env { tmp, root, svc }
}

fn scan(e: &Env) {
    e.svc
        .scan(std::slice::from_ref(&e.root), &[], &ScanControl::new(), &mut |_| {})
        .unwrap();
}

fn topic_id(e: &Env, name: &str) -> i64 {
    e.svc.topics().unwrap().into_iter().find(|t| t.name == name).unwrap().id
}

fn file_id(e: &Env, name: &str) -> i64 {
    let page = e
        .svc
        .suggestions(&SuggestionFilterDto {
            limit: 500,
            ..Default::default()
        })
        .unwrap();
    page.items.iter().find(|i| i.path.ends_with(name)).unwrap().file_id
}

#[test]
fn template_is_created_once_with_keywords() {
    let e = env();
    assert!(e.svc.topics().unwrap().is_empty());
    let t = e.svc.apply_template().unwrap();
    let names: Vec<&str> = t.iter().map(|x| x.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "Lập trình",
            "Kinh tế",
            "Văn học",
            "Khoa học",
            "Kỹ năng sống",
            "Giáo khoa",
            "Lịch sử",
            "Ngoại ngữ",
            "Y học",
            "Khác"
        ]
    );
    assert!(t[0].keywords.iter().any(|k| k == "lập trình"));
    assert_eq!(
        e.svc.apply_template().unwrap().len(),
        10,
        "áp dụng lần hai không nhân đôi"
    );
}

#[test]
fn add_rename_delete_with_validation() {
    let e = env();
    e.svc.apply_template().unwrap();
    let prog = topic_id(&e, "Lập trình");
    let sub = e
        .svc
        .add_topic("Rust", Some(prog), &["rust".into(), "cargo".into()])
        .unwrap();
    assert_eq!(
        (sub.parent_id, sub.keywords.clone()),
        (Some(prog), vec!["rust".to_string(), "cargo".to_string()])
    );
    assert_eq!(e.svc.add_topic("   ", None, &[]).unwrap_err().code, "bad_topic");
    assert_eq!(
        e.svc.add_topic(&"x".repeat(81), None, &[]).unwrap_err().code,
        "bad_topic"
    );
    assert_eq!(
        e.svc.add_topic("rust", Some(prog), &[]).unwrap_err().code,
        "topic_exists",
        "không phân biệt hoa thường"
    );
    e.svc.add_topic("Rust", None, &[]).unwrap(); // same name under another parent is fine
    assert_eq!(e.svc.add_topic("Z", Some(9999), &[]).unwrap_err().code, "unknown_topic");
    e.svc.rename_topic(sub.id, "Rust nâng cao").unwrap();
    assert!(
        e.svc.rename_topic(sub.id, "Khoa học").is_ok(),
        "tên trùng ở cấp khác thì được"
    );
    assert_eq!(e.svc.rename_topic(prog, "kinh tế").unwrap_err().code, "topic_exists");
    assert_eq!(e.svc.rename_topic(9999, "A").unwrap_err().code, "unknown_topic");
    // a topic with children cannot be deleted; the child can, then the parent
    assert_eq!(e.svc.delete_topic(prog).unwrap_err().code, "topic_has_children");
    e.svc.delete_topic(sub.id).unwrap();
    e.svc.delete_topic(prog).unwrap();
    assert_eq!(e.svc.delete_topic(prog).unwrap_err().code, "unknown_topic");
    e.svc
        .set_topic_keywords(topic_id(&e, "Y học"), &["a, b".into(), "  ".into()])
        .unwrap();
    let y = e.svc.topics().unwrap().into_iter().find(|t| t.name == "Y học").unwrap();
    assert_eq!(y.keywords, ["a b"]);
}

fn library(e: &Env) {
    put(
        &e.root,
        "Lập trình/Clean Code - Robert Martin (2008).bin",
        b"clean code body",
    );
    put(
        &e.root,
        "Lập trình/a.epub",
        &epub_full("Sách A", "Tác Giả Một", "x", "", "Programming"),
    );
    put(
        &e.root,
        "Lập trình/b.epub",
        &epub_full("Sách B", "Tác Giả Một", "y", "", ""),
    );
    put(
        &e.root,
        "Lập trình/c.epub",
        &epub_full("Sách C", "Tác Giả Hai", "z", "", ""),
    );
    put(&e.root, "Khác/Zzz.bin", b"zzz");
    put(&e.root, "scan.pdf", &scan_pdf(8, 8, &[0x80; 64]));
}

fn find<'a>(items: &'a [bo_core::service::SuggestionDto], name: &str) -> &'a bo_core::service::SuggestionDto {
    items.iter().find(|i| i.path.ends_with(name)).unwrap()
}

fn all(e: &Env) -> Vec<bo_core::service::SuggestionDto> {
    e.svc
        .suggestions(&SuggestionFilterDto {
            limit: 500,
            ..Default::default()
        })
        .unwrap()
        .items
}

#[test]
fn manual_assignment_wins_survives_rescan_and_can_be_cleared() {
    let e = env();
    e.svc.apply_template().unwrap();
    library(&e);
    scan(&e);
    let c = file_id(&e, "c.epub");
    let van_hoc = topic_id(&e, "Văn học");
    let r = e
        .svc
        .assign(&AssignDto {
            file_ids: vec![c, 999_999],
            topic_id: Some(van_hoc),
            remember: None,
        })
        .unwrap();
    assert_eq!((r.assigned, r.rules_added), (1, 0), "id lạ bị bỏ qua");
    let it = all(&e);
    let s = find(&it, "c.epub");
    assert_eq!(
        (s.assigned, s.level.as_str(), s.topic_id),
        (true, "assigned", Some(van_hoc))
    );
    scan(&e);
    assert!(find(&all(&e), "c.epub").assigned, "giữ qua lần quét lại");
    e.svc
        .assign(&AssignDto {
            file_ids: vec![c],
            topic_id: None,
            remember: None,
        })
        .unwrap();
    let it = all(&e);
    let s = find(&it, "c.epub");
    assert!(!s.assigned && s.topic_id != Some(van_hoc));
    let err = e
        .svc
        .assign(&AssignDto {
            file_ids: vec![c],
            topic_id: Some(424242),
            remember: None,
        })
        .unwrap_err();
    assert_eq!(err.code, "unknown_topic");
    assert_eq!(
        e.svc
            .assign(&AssignDto {
                file_ids: vec![c],
                topic_id: Some(van_hoc),
                remember: Some("nope".into())
            })
            .unwrap_err()
            .code,
        "bad_remember"
    );
}

#[test]
fn remembering_an_author_teaches_the_rule_for_other_files() {
    let e = env();
    e.svc.apply_template().unwrap();
    library(&e);
    scan(&e);
    let a = file_id(&e, "a.epub");
    let kinh_te = topic_id(&e, "Kinh tế");
    // before: b has only the folder hint "Lập trình"
    let before = all(&e);
    assert_ne!(find(&before, "b.epub").topic_id, Some(kinh_te));
    let r = e
        .svc
        .assign(&AssignDto {
            file_ids: vec![a],
            topic_id: Some(kinh_te),
            remember: Some("author".into()),
        })
        .unwrap();
    assert_eq!((r.assigned, r.rules_added), (1, 1));
    let it = all(&e);
    let sb = find(&it, "b.epub");
    assert_eq!(
        (sb.topic_id, sb.level.as_str(), sb.assigned),
        (Some(kinh_te), "high", false)
    );
    assert!(sb.reasons.iter().any(|r| r.signal == "rule_author"));
    // another author is untouched
    assert_ne!(find(&it, "c.epub").topic_id, Some(kinh_te));
    // deleting the topic removes its rule and its assignments
    e.svc.delete_topic(kinh_te).unwrap();
    let it = all(&e);
    assert!(!find(&it, "a.epub").assigned);
    assert!(find(&it, "b.epub").reasons.iter().all(|r| r.signal != "rule_author"));
}

#[test]
fn remembering_a_folder_and_files_without_an_author_add_no_rule() {
    let e = env();
    e.svc.apply_template().unwrap();
    library(&e);
    scan(&e);
    let z = file_id(&e, "Zzz.bin");
    let r = e
        .svc
        .assign(&AssignDto {
            file_ids: vec![z],
            topic_id: Some(topic_id(&e, "Lịch sử")),
            remember: Some("author".into()),
        })
        .unwrap();
    assert_eq!(r.rules_added, 0, "file không có tác giả không tạo quy tắc");
    let f = e
        .svc
        .assign(&AssignDto {
            file_ids: vec![z],
            topic_id: Some(topic_id(&e, "Lịch sử")),
            remember: Some("folder".into()),
        })
        .unwrap();
    assert_eq!(f.rules_added, 1);
}

#[test]
fn assign_folder_covers_every_file_next_to_the_chosen_one() {
    let e = env();
    e.svc.apply_template().unwrap();
    library(&e);
    scan(&e);
    let a = file_id(&e, "a.epub");
    let r = e.svc.assign_folder(a, Some(topic_id(&e, "Y học"))).unwrap();
    assert_eq!(r.assigned, 4, "bốn file trong thư mục Lập trình");
    let it = all(&e);
    assert!(find(&it, "c.epub").assigned && find(&it, "Clean Code - Robert Martin (2008).bin").assigned);
    assert!(!find(&it, "Zzz.bin").assigned && !find(&it, "scan.pdf").assigned);
    assert_eq!(e.svc.assign_folder(999_999, None).unwrap_err().code, "unknown_file");
}
