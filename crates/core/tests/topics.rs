mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use bo_core::classify::template_child_count;
use bo_core::control::ScanControl;
use bo_core::service::{AssignDto, Service, SuggestionFilterDto, TagDto};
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
    fs::write(&p, data).unwrap();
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
fn template_is_created_once_with_keywords_and_fiction_genres() {
    let e = env();
    assert!(e.svc.topics().unwrap().is_empty());
    let r = e.svc.apply_template().unwrap();
    let total = 52 + template_child_count() as u64;
    assert_eq!(r.created_topics, total);
    let names: Vec<&str> = r.topics.iter().map(|x| x.name.as_str()).collect();
    assert_eq!(r.topics.len() as u64, total);
    assert!(names.contains(&"Văn học"));
    assert!(names.contains(&"Công nghệ thông tin - Lập trình"));
    assert!(names.contains(&"Khác"));
    assert!(names.contains(&"Thể loại truyện"));
    assert!(names.contains(&"Kiếm hiệp"));
    assert!(names.contains(&"Khoa huyễn"));
    assert!(names.contains(&"Đầu tư - Chứng khoán"));
    let kinh_te = r.topics.iter().find(|t| t.name == "Kinh tế - Quản trị").unwrap();
    let dau_tu = r.topics.iter().find(|t| t.name == "Đầu tư - Chứng khoán").unwrap();
    assert_eq!(dau_tu.parent_id, Some(kinh_te.id));
    let fiction_parent = r.topics.iter().find(|t| t.name == "Thể loại truyện").unwrap();
    assert!(fiction_parent.keywords.is_empty());
    let tien = r.topics.iter().find(|t| t.name == "Tiên hiệp").unwrap();
    assert_eq!(tien.parent_id, Some(fiction_parent.id));
    assert!(tien.keywords.iter().any(|k| k == "tu tiên"));
    let van = r.topics.iter().find(|t| t.name == "Văn học").unwrap();
    assert!(van.keywords.iter().any(|k| k == "văn học"));
    let again = e.svc.apply_template().unwrap();
    assert_eq!(again.created_topics, 0);
    assert_eq!(again.topics.len() as u64, total, "áp dụng lần hai không nhân đôi");
}

#[test]
fn apply_template_adds_new_keywords_and_keeps_custom_ones() {
    let e = env();
    e.svc.apply_template().unwrap();
    let van = topic_id(&e, "Văn học");
    e.svc
        .set_topic_keywords(van, &["từ khóa riêng".into(), "văn học".into()])
        .unwrap();
    let r = e.svc.apply_template().unwrap();
    assert_eq!(r.created_topics, 0);
    let t = e.svc.topics().unwrap().into_iter().find(|t| t.id == van).unwrap();
    assert!(t.keywords.iter().any(|k| k == "từ khóa riêng"), "{:?}", t.keywords);
    assert!(t.keywords.iter().any(|k| k == "truyện"), "{:?}", t.keywords);
    let n = t.keywords.len();
    e.svc.apply_template().unwrap();
    let t2 = e.svc.topics().unwrap().into_iter().find(|t| t.id == van).unwrap();
    assert_eq!(t2.keywords.len(), n, "gọi lại không nhân đôi từ khóa");
}

#[test]
fn add_rename_delete_with_validation() {
    let e = env();
    e.svc.apply_template().unwrap();
    let prog = topic_id(&e, "Công nghệ thông tin - Lập trình");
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
    assert_eq!(
        e.svc.rename_topic(prog, "kinh tế - quản trị").unwrap_err().code,
        "topic_exists"
    );
    assert_eq!(e.svc.rename_topic(9999, "A").unwrap_err().code, "unknown_topic");
    // a topic with children cannot be deleted; the child can, then the parent
    let custom = e.svc.add_topic("Cha", None, &[]).unwrap();
    let kid = e.svc.add_topic("Con", Some(custom.id), &[]).unwrap();
    assert_eq!(e.svc.delete_topic(custom.id).unwrap_err().code, "topic_has_children");
    e.svc.delete_topic(kid.id).unwrap();
    e.svc.delete_topic(custom.id).unwrap();
    assert_eq!(e.svc.delete_topic(custom.id).unwrap_err().code, "unknown_topic");
    e.svc.delete_topic(sub.id).unwrap();
    e.svc
        .set_topic_keywords(topic_id(&e, "Y học - Sức khỏe"), &["a, b".into(), "  ".into()])
        .unwrap();
    let y = e
        .svc
        .topics()
        .unwrap()
        .into_iter()
        .find(|t| t.name == "Y học - Sức khỏe")
        .unwrap();
    assert_eq!(y.keywords, ["a b"]);
}

/// Takes every high and medium suggestion, as the "Gán gợi ý" button does.
fn accept(e: &Env) -> bo_core::service::SuggestionApplyDto {
    e.svc.apply_suggestions(&Default::default()).unwrap()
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
    let kinh_te = topic_id(&e, "Kinh tế - Quản trị");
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
    for child in e
        .svc
        .topics()
        .unwrap()
        .into_iter()
        .filter(|t| t.parent_id == Some(kinh_te))
    {
        e.svc.delete_topic(child.id).unwrap();
    }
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
            topic_id: Some(topic_id(&e, "Lịch sử - Địa lý")),
            remember: Some("author".into()),
        })
        .unwrap();
    assert_eq!(r.rules_added, 0, "file không có tác giả không tạo quy tắc");
    let f = e
        .svc
        .assign(&AssignDto {
            file_ids: vec![z],
            topic_id: Some(topic_id(&e, "Lịch sử - Địa lý")),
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
    let r = e.svc.assign_folder(a, Some(topic_id(&e, "Y học - Sức khỏe"))).unwrap();
    assert_eq!(r.assigned, 4, "bốn file trong thư mục Lập trình");
    let it = all(&e);
    assert!(find(&it, "c.epub").assigned && find(&it, "Clean Code - Robert Martin (2008).bin").assigned);
    assert!(!find(&it, "Zzz.bin").assigned && !find(&it, "scan.pdf").assigned);
    assert_eq!(e.svc.assign_folder(999_999, None).unwrap_err().code, "unknown_file");
}

#[test]
fn parent_topic_filter_and_counts_include_child_topics() {
    let e = env();
    put(
        &e.root,
        "stock.epub",
        &epub_full("Chứng khoán cơ bản", "Au", "1", "", ""),
    );
    put(
        &e.root,
        "insurance.epub",
        &epub_full("Bảo hiểm nhân thọ", "Au", "2", "", ""),
    );
    put(&e.root, "econ.epub", &epub_full("Kinh tế", "Au", "3", "", ""));
    scan(&e);
    e.svc.apply_template().unwrap();
    let parent = topic_id(&e, "Kinh tế - Quản trị");
    let stock = topic_id(&e, "Đầu tư - Chứng khoán");
    let finance = topic_id(&e, "Tài chính - Ngân hàng - Bảo hiểm");
    let page = e
        .svc
        .suggestions(&SuggestionFilterDto {
            topic_id: Some(parent),
            limit: 500,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(page.total, 3, "lọc chủ đề cha gồm cả chủ đề con");
    assert_eq!(page.topic_counts.get(&parent), Some(&3));
    assert_eq!(page.topic_counts.get(&stock), Some(&1));
    assert_eq!(page.topic_counts.get(&finance), Some(&1));
    let only_stock = e
        .svc
        .suggestions(&SuggestionFilterDto {
            topic_id: Some(stock),
            limit: 500,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(only_stock.total, 1);
}

#[test]
fn apply_template_assigns_primary_and_tags_without_touching_disk() {
    let e = env();
    let story = "Truyện/Tiên hiệp Huyền huyễn - Hành trình.epub";
    let history = "Sử/Lịch sử Việt Nam.epub";
    let prog = "Code/Lập trình Python.epub";
    let none = "Misc/Zzz Qqq.epub";
    put(
        &e.root,
        story,
        &epub_full("Tiên hiệp Huyền huyễn - Hành trình", "Au", "1", "", ""),
    );
    put(&e.root, history, &epub_full("Lịch sử Việt Nam", "Au", "2", "", ""));
    put(&e.root, prog, &epub_full("Lập trình Python", "Au", "3", "", ""));
    put(&e.root, none, &epub_full("Zzz Qqq", "Au", "4", "", ""));
    let before = fs::read(e.root.join(story)).unwrap();
    scan(&e);
    e.svc.apply_template().unwrap();
    let r = accept(&e);
    assert_eq!((r.assigned, r.tagged), (3, 1));
    let it = all(&e);
    let s = find(&it, "Hành trình.epub");
    assert_eq!(s.topic_id, Some(topic_id(&e, "Tiên hiệp")));
    assert_eq!(s.tag_ids, vec![topic_id(&e, "Huyền huyễn")]);
    assert!(s.assigned);
    assert_eq!(
        find(&it, "Lịch sử Việt Nam.epub").topic_id,
        Some(topic_id(&e, "Lịch sử Việt Nam"))
    );
    assert_eq!(
        find(&it, "Lập trình Python.epub").topic_id,
        Some(topic_id(&e, "Lập trình - Phần mềm"))
    );
    assert!(!find(&it, "Zzz Qqq.epub").assigned);
    assert_eq!(fs::read(e.root.join(story)).unwrap(), before, "file trên đĩa không đổi");
    assert_eq!(e.svc.apply_template().unwrap().created_topics, 0);
    let again = accept(&e);
    assert_eq!((again.assigned, again.tagged), (0, 0));
}

#[test]
fn apply_template_tags_only_from_title() {
    let e = env();
    put(
        &e.root,
        "TRUYEN/Trinh thám/Thám tử Kỳ Phát/vet.epub",
        &epub_full("Vết Tay Trên Trần", "Phạm Cao Củng", "1", "", "Tập truyện ngắn"),
    );
    scan(&e);
    e.svc.apply_template().unwrap();
    let r = accept(&e);
    assert_eq!(r.assigned, 1);
    let it = all(&e);
    let item = find(&it, "vet.epub");
    assert_eq!(item.topic_id, Some(topic_id(&e, "Trinh thám")));
    assert!(
        item.tag_ids.is_empty(),
        "subject Tập truyện ngắn không được sinh thẻ phụ: {:?}",
        item.tag_ids
    );
}

#[test]
fn placeholder_title_uses_file_name_for_auto_assignment_and_suggestions() {
    let e = env();
    put(
        &e.root,
        "AI/200+ lời nhắc chatGPT.epub",
        &epub_full("Tài liệu không có tiêu đề", "Au", "1", "", ""),
    );
    scan(&e);
    e.svc.apply_template().unwrap();
    let r = accept(&e);
    assert_eq!(r.assigned, 1);
    let it = all(&e);
    let item = find(&it, "chatGPT.epub");
    assert_eq!(item.topic_id, Some(topic_id(&e, "Trí tuệ nhân tạo - Dữ liệu")));
    assert_eq!(item.title.as_deref(), Some("200+ lời nhắc chatGPT"));
}

#[test]
fn apply_template_uses_user_topics_and_custom_keywords() {
    let e = env();
    put(&e.root, "a.epub", &epub_full("Sách đặc biệt", "Au", "1", "", ""));
    scan(&e);
    let mine = e.svc.add_topic("Của tôi", None, &["đặc biệt".into()]).unwrap();
    e.svc.apply_template().unwrap();
    let r = accept(&e);
    assert_eq!(r.assigned, 1);
    assert_eq!(find(&all(&e), "a.epub").topic_id, Some(mine.id));
}

#[test]
fn apply_template_keeps_existing_topics_assignments_and_tags() {
    let e = env();
    put(
        &e.root,
        "a.epub",
        &epub_full("Tiên hiệp Huyền huyễn", "Au", "1", "", ""),
    );
    put(&e.root, "b.epub", &epub_full("Lập trình Python", "Au", "2", "", ""));
    put(
        &e.root,
        "Tiên hiệp/Zzz Qqq.epub",
        &epub_full("Zzz Qqq", "Au", "3", "", ""),
    );
    scan(&e);
    let mine = e.svc.add_topic("Của tôi", None, &["của tôi".into()]).unwrap();
    let extra = e.svc.add_topic("Thẻ tôi", None, &[]).unwrap();
    let b = file_id(&e, "b.epub");
    e.svc
        .assign(&AssignDto {
            file_ids: vec![b],
            topic_id: Some(mine.id),
            remember: None,
        })
        .unwrap();
    e.svc
        .tag_files(&TagDto {
            file_ids: vec![b],
            topic_id: extra.id,
            add: true,
        })
        .unwrap();
    let template = e.svc.apply_template().unwrap();
    let r = accept(&e);
    assert_eq!(template.created_topics, 52 + template_child_count() as u64);
    assert_eq!(r.assigned, 2, "chỉ gán file chưa có chủ đề");
    let it = all(&e);
    let b_item = find(&it, "b.epub");
    assert_eq!(b_item.topic_id, Some(mine.id));
    assert_eq!(b_item.tag_ids, vec![extra.id], "thẻ cũ được giữ nguyên");
    assert!(find(&it, "a.epub").assigned);
    let folder_only = find(&it, "Zzz Qqq.epub");
    assert_eq!(folder_only.topic_id, Some(topic_id(&e, "Tiên hiệp")));
    assert!(folder_only.tag_ids.is_empty(), "khớp chỉ từ thư mục không sinh thẻ phụ");
    assert!(template.topics.iter().any(|t| t.name == "Của tôi"));
}

#[test]
fn tags_add_remove_filter_counts_clear_and_cascade() {
    let e = env();
    put(
        &e.root,
        "a.epub",
        &epub_full("Tiên hiệp Huyền huyễn", "Au", "1", "", ""),
    );
    put(&e.root, "b.epub", &epub_full("Lập trình Python", "Au", "2", "", ""));
    scan(&e);
    e.svc.apply_template().unwrap();
    accept(&e);
    let a = file_id(&e, "a.epub");
    let b = file_id(&e, "b.epub");
    let tien = topic_id(&e, "Tiên hiệp");
    let huyen = topic_id(&e, "Huyền huyễn");
    let prog = topic_id(&e, "Công nghệ thông tin - Lập trình");

    // a was auto-assigned Tiên hiệp with tag Huyền huyễn; b got primary CNTT
    assert_eq!(find(&all(&e), "a.epub").tag_ids, vec![huyen]);
    let filtered = e
        .svc
        .suggestions(&SuggestionFilterDto {
            topic_id: Some(huyen),
            limit: 500,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(filtered.total, 1);
    assert_eq!(filtered.items[0].file_id, a);
    assert_eq!(filtered.topic_counts.get(&huyen), Some(&1));
    assert_eq!(filtered.topic_counts.get(&tien), Some(&1));

    // add duplicate tag / tag equal to primary are no-ops; missing primary is refused
    assert_eq!(
        e.svc
            .tag_files(&TagDto {
                file_ids: vec![a],
                topic_id: huyen,
                add: true
            })
            .unwrap()
            .updated,
        0
    );
    assert_eq!(
        e.svc
            .tag_files(&TagDto {
                file_ids: vec![a],
                topic_id: tien,
                add: true
            })
            .unwrap()
            .updated,
        0
    );
    assert_eq!(
        e.svc
            .tag_files(&TagDto {
                file_ids: vec![b],
                topic_id: huyen,
                add: true
            })
            .unwrap()
            .updated,
        1
    );
    assert_eq!(
        e.svc
            .tag_files(&TagDto {
                file_ids: vec![999_999],
                topic_id: huyen,
                add: true
            })
            .unwrap()
            .updated,
        0
    );
    assert_eq!(
        e.svc
            .tag_files(&TagDto {
                file_ids: vec![a],
                topic_id: huyen,
                add: false
            })
            .unwrap()
            .updated,
        1
    );
    assert!(find(&all(&e), "a.epub").tag_ids.is_empty());

    // clearing the primary clears tags too
    e.svc
        .tag_files(&TagDto {
            file_ids: vec![a],
            topic_id: huyen,
            add: true,
        })
        .unwrap();
    assert_eq!(find(&all(&e), "a.epub").tag_ids, vec![huyen]);
    e.svc
        .assign(&AssignDto {
            file_ids: vec![a],
            topic_id: None,
            remember: None,
        })
        .unwrap();
    assert!(find(&all(&e), "a.epub").tag_ids.is_empty());

    // unassigned file cannot be tagged
    assert_eq!(
        e.svc
            .tag_files(&TagDto {
                file_ids: vec![a],
                topic_id: huyen,
                add: true
            })
            .unwrap_err()
            .code,
        "no_assignment"
    );

    // deleting a topic cascades its tag
    e.svc
        .assign(&AssignDto {
            file_ids: vec![a],
            topic_id: Some(tien),
            remember: None,
        })
        .unwrap();
    e.svc
        .tag_files(&TagDto {
            file_ids: vec![a],
            topic_id: huyen,
            add: true,
        })
        .unwrap();
    e.svc.delete_topic(huyen).unwrap();
    assert!(find(&all(&e), "a.epub").tag_ids.is_empty());
    assert_eq!(
        e.svc
            .tag_files(&TagDto {
                file_ids: vec![b],
                topic_id: 424242,
                add: true
            })
            .unwrap_err()
            .code,
        "unknown_topic"
    );
    let _ = prog;
}

#[test]
fn exclusions_hide_file_and_folder_from_classification_and_restore() {
    let e = env();
    put(
        &e.root,
        "Work/a.epub",
        &epub_full("Lập trình Python", "Au", "1", "", ""),
    );
    put(
        &e.root,
        "Work/sub/b.epub",
        &epub_full("Kinh tế kinh doanh", "Au", "2", "", ""),
    );
    put(&e.root, "Work2/c.epub", &epub_full("Kinh tế", "Au", "3", "", ""));
    put(&e.root, "Other/d.epub", &epub_full("Lập trình", "Au", "4", "", ""));
    scan(&e);
    let a = file_id(&e, "a.epub");
    let b = file_id(&e, "b.epub");
    let c = file_id(&e, "c.epub");
    let d = file_id(&e, "d.epub");

    let r = e.svc.exclude_file(a).unwrap();
    assert!(r.added);
    assert_eq!((r.kind.as_str(), r.hidden_files), ("file", 1));
    assert!(!e.svc.exclude_file(a).unwrap().added);
    let ids = |e: &Env| all(e).iter().map(|i| i.file_id).collect::<Vec<_>>();
    assert_eq!(ids(&e).len(), 3);
    assert!(!ids(&e).contains(&a));

    let r = e.svc.exclude_folder(b).unwrap();
    assert_eq!((r.kind.as_str(), r.hidden_files), ("folder", 1));
    assert_eq!(ids(&e).len(), 2);

    // excluding the parent folder hides its whole subtree, not the look-alike sibling "Work2"
    let r = e.svc.exclude_folder(a).unwrap();
    assert_eq!(r.hidden_files, 2);
    assert_eq!(ids(&e).len(), 2);
    assert!(ids(&e).contains(&c) && ids(&e).contains(&d));

    // excluded files are not auto-assigned by the template
    e.svc.apply_template().unwrap();
    let applied = accept(&e);
    assert_eq!(applied.assigned, 2);
    assert!(!all(&e).iter().any(|i| i.file_id == a || i.file_id == b));

    let list = e.svc.classification_exclusions().unwrap();
    assert_eq!(list.len(), 3);
    for item in &list {
        e.svc.restore_classification_exclusion(item.id).unwrap();
    }
    assert!(e.svc.classification_exclusions().unwrap().is_empty());
    assert_eq!(ids(&e).len(), 4);
    assert_eq!(
        e.svc.restore_classification_exclusion(999_999).unwrap_err().code,
        "unknown_exclusion"
    );
    assert_eq!(e.svc.exclude_file(999_999).unwrap_err().code, "unknown_file");
    assert_eq!(e.svc.exclude_folder(999_999).unwrap_err().code, "unknown_file");
}

#[test]
fn exclusions_survive_rescan_and_hide_from_clusters_and_report() {
    let e = env();
    for i in 0..4 {
        put(
            &e.root,
            &format!("Cook/c{i}.epub"),
            &epub_full("Nấu ăn món Việt", "Au", &format!("id{i}"), "", ""),
        );
    }
    scan(&e);
    assert_eq!(e.svc.clusters().unwrap().considered, 4);
    let c0 = file_id(&e, "c0.epub");
    let topic = e.svc.add_topic("Món ăn", None, &[]).unwrap();
    e.svc
        .assign(&AssignDto {
            file_ids: vec![c0],
            topic_id: Some(topic.id),
            remember: None,
        })
        .unwrap();
    assert_eq!(e.svc.classification_report().unwrap().labelled, 1);
    e.svc.exclude_file(c0).unwrap();
    assert_eq!(e.svc.clusters().unwrap().considered, 3);
    assert_eq!(e.svc.classification_report().unwrap().labelled, 0);
    scan(&e);
    let it = all(&e);
    assert_eq!(it.len(), 3);
    assert!(!it.iter().any(|i| i.file_id == c0));
    assert_eq!(e.svc.clusters().unwrap().considered, 3);
}

#[test]
fn exclusions_are_case_insensitive_and_respect_directory_boundaries() {
    let e = env();
    put(&e.root, "Books/Sub/a.epub", &epub_full("A", "Au", "1", "", ""));
    put(&e.root, "Books/Subway/b.epub", &epub_full("B", "Au", "2", "", ""));
    scan(&e);
    let a = file_id(&e, "a.epub");
    let r = e.svc.exclude_folder(a).unwrap();
    assert_eq!(r.hidden_files, 1);
    let left = all(&e);
    assert_eq!(left.len(), 1);
    assert!(left[0].path.ends_with("b.epub"));
    let file = left[0].file_id;
    let r = e.svc.exclude_file(file).unwrap();
    assert_eq!(r.hidden_files, 1);
    assert!(all(&e).is_empty());
}
