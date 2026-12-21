mod common;

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use bo_core::classify::*;
use bo_core::control::ScanControl;
use bo_core::service::{AssignDto, Service, SuggestionFilterDto};
use bo_core::testing::DirRecycler;
use common::*;

fn topics() -> Vec<TopicDef> {
    vec![
        TopicDef {
            id: 1,
            name: "Nấu ăn".into(),
            parent_id: None,
            keywords: vec![],
        },
        TopicDef {
            id: 2,
            name: "Máy tính".into(),
            parent_id: None,
            keywords: vec![],
        },
    ]
}

fn facts(sem: Vec<Semantic>) -> Facts {
    Facts {
        title: Some("x".into()),
        semantic: sem,
        ..Default::default()
    }
}

#[test]
fn semantic_signal_scales_with_similarity_and_explains_itself() {
    let t = Thresholds::default();
    let s = |sim, n| {
        suggest(
            &facts(vec![Semantic {
                topic_id: 1,
                similarity: sim,
                examples: n,
            }]),
            &topics(),
            &[],
            &t,
        )
    };
    let none = s(SEM_FLOOR, 10);
    assert_eq!(
        (none.topic_id, none.confidence),
        (None, 0.0),
        "ở ngưỡng sàn thì không có tín hiệu"
    );
    assert_eq!(s(0.9, 2).topic_id, None, "chưa đủ ví dụ");
    let weak = s((SEM_FLOOR + SEM_FULL) / 2.0, 5);
    assert!(
        (weak.confidence - W_SEMANTIC_MAX * 0.5).abs() < 1e-9,
        "{}",
        weak.confidence
    );
    assert_eq!(weak.level, Level::Low, "yếu thì vào hàng chờ Cần xem");
    let full = s(0.95, 5);
    assert!((full.confidence - W_SEMANTIC_MAX).abs() < 1e-9);
    assert_eq!(
        full.level,
        Level::Medium,
        "tín hiệu ngữ nghĩa một mình tối đa chỉ Trung bình"
    );
    assert_eq!(full.reasons[0].signal, "semantic");
    assert!(
        full.reasons[0].text.contains("3 sách")
            && full.reasons[0].text.contains("Nấu ăn")
            && full.reasons[0].text.contains("95%"),
        "{}",
        full.reasons[0].text
    );
}

#[test]
fn semantic_combines_with_keywords_and_picks_the_better_topic() {
    let tps = vec![
        TopicDef {
            id: 1,
            name: "A".into(),
            parent_id: None,
            keywords: vec!["rust".into()],
        },
        TopicDef {
            id: 2,
            name: "B".into(),
            parent_id: None,
            keywords: vec![],
        },
    ];
    let f = Facts {
        title: Some("Rust cơ bản".into()),
        semantic: vec![
            Semantic {
                topic_id: 1,
                similarity: 0.5,
                examples: 4,
            },
            Semantic {
                topic_id: 2,
                similarity: 0.7,
                examples: 4,
            },
        ],
        ..Default::default()
    };
    let s = suggest(&f, &tps, &[], &Thresholds::default());
    // A: title 0.65 plus semantic (0.5 -> full 0.6) beats B's semantic alone (0.6)
    assert_eq!(s.topic_id, Some(1));
    assert_eq!(
        s.reasons.iter().map(|r| r.signal).collect::<Vec<_>>(),
        ["title", "semantic"]
    );
}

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

fn put(e: &Env, name: &str, title: &str) {
    fs::write(e.root.join(name), epub_full(title, "Au", name, "", "")).unwrap();
}

fn scan(e: &Env) {
    e.svc
        .scan(std::slice::from_ref(&e.root), &[], &ScanControl::new(), &mut |_| {})
        .unwrap();
}

fn items(e: &Env) -> Vec<bo_core::service::SuggestionDto> {
    e.svc
        .suggestions(&SuggestionFilterDto {
            limit: 500,
            ..Default::default()
        })
        .unwrap()
        .items
}

fn by(items: &[bo_core::service::SuggestionDto], name: &str) -> bo_core::service::SuggestionDto {
    items.iter().find(|i| i.path.ends_with(name)).unwrap().clone()
}

fn library(e: &Env) {
    for (i, t) in [
        "Công thức nấu ăn gia đình đơn giản",
        "Nấu ăn ngon mỗi ngày đơn giản",
        "Món ăn Việt nấu ăn đơn giản",
        "Bí quyết nấu ăn đơn giản",
    ]
    .iter()
    .enumerate()
    {
        put(e, &format!("cook{i}.epub"), t);
    }
    for (i, t) in [
        "Lập trình máy tính cơ bản",
        "Máy tính và lập trình",
        "Giáo trình lập trình máy tính",
    ]
    .iter()
    .enumerate()
    {
        put(e, &format!("code{i}.epub"), t);
    }
    put(e, "new_cook.epub", "Nấu ăn đơn giản cho người mới");
    put(e, "new_code.epub", "Lập trình máy tính nâng cao");
    put(e, "other.epub", "Lịch sử thế giới cổ đại");
}

fn teach(e: &Env) -> (i64, i64) {
    let cook = e.svc.add_topic("Nấu ăn", None, &[]).unwrap().id;
    let code = e.svc.add_topic("Máy tính", None, &[]).unwrap().id;
    let it = items(e);
    let ids = |prefix: &str| {
        it.iter()
            .filter(|i| i.path.contains(&format!("\\{prefix}")))
            .map(|i| i.file_id)
            .collect::<Vec<_>>()
    };
    e.svc
        .assign(&AssignDto {
            file_ids: ids("cook"),
            topic_id: Some(cook),
            remember: None,
        })
        .unwrap();
    e.svc
        .assign(&AssignDto {
            file_ids: ids("code"),
            topic_id: Some(code),
            remember: None,
        })
        .unwrap();
    (cook, code)
}

#[test]
fn old_untrusted_assignments_do_not_teach_semantic_neighbours() {
    let e = env();
    let topic = e
        .svc
        .add_topic("Khoa học - Toán học", None, &["toán".into()])
        .unwrap()
        .id;
    for (i, title) in [
        "Sherlock Holmes Toàn Tập",
        "Tư duy như Sherlock Holmes",
        "Sherlock Holmes Toàn Tập 2",
    ]
    .iter()
    .enumerate()
    {
        put(&e, &format!("old{i}.epub"), title);
    }
    put(&e, "target.epub", "The Sherlock Holmes Book");
    scan(&e);
    let old: Vec<i64> = items(&e)
        .iter()
        .filter(|i| i.path.contains("\\old"))
        .map(|i| i.file_id)
        .collect();
    e.svc
        .assign(&AssignDto {
            file_ids: old,
            topic_id: Some(topic),
            remember: None,
        })
        .unwrap();
    let target = by(&items(&e), "target.epub");
    assert_ne!(
        target.topic_id,
        Some(topic),
        "assignment chỉ khớp nhờ lỗi dấu cũ không được kéo sách khác vào: {target:?}"
    );
}

#[test]
fn unassigned_books_are_suggested_from_the_content_of_assigned_ones() {
    let e = env();
    library(&e);
    scan(&e);
    let (cook, code) = teach(&e);
    let it = items(&e);
    let nc = by(&it, "new_cook.epub");
    assert_eq!(nc.topic_id, Some(cook), "{nc:?}");
    assert!(
        nc.reasons
            .iter()
            .any(|r| r.signal == "semantic" && r.text.contains("Nấu ăn"))
    );
    assert_eq!(by(&it, "new_code.epub").topic_id, Some(code));
    let o = by(&it, "other.epub");
    assert!(
        o.topic_id.is_none() || o.level == "low",
        "sách lạ không được gán bừa: {o:?}"
    );
}

#[test]
fn topics_with_too_few_examples_give_no_content_signal() {
    let e = env();
    library(&e);
    scan(&e);
    let cook = e.svc.add_topic("Nấu ăn", None, &[]).unwrap().id;
    let it = items(&e);
    let two: Vec<i64> = it
        .iter()
        .filter(|i| i.path.contains("\\cook"))
        .take(2)
        .map(|i| i.file_id)
        .collect();
    e.svc
        .assign(&AssignDto {
            file_ids: two,
            topic_id: Some(cook),
            remember: None,
        })
        .unwrap();
    let nc = by(&items(&e), "new_cook.epub");
    assert!(nc.reasons.iter().all(|r| r.signal != "semantic"), "{nc:?}");
}

#[test]
fn the_report_measures_leave_one_out_accuracy_and_coverage() {
    let e = env();
    library(&e);
    scan(&e);
    let empty = e.svc.classification_report().unwrap();
    assert_eq!(
        (empty.labelled, empty.predicted, empty.accuracy, empty.coverage),
        (0, 0, None, None)
    );
    teach(&e);
    let r = e.svc.classification_report().unwrap();
    assert_eq!((r.labelled, r.topics_with_examples), (7, 2));
    // 4 cooking books keep 3 examples without themselves; the 3 programming books drop to 2 and so
    // give no content signal (no cheating on their own label).
    assert!(r.predicted >= 3, "{r:?}");
    assert_eq!(r.accuracy, Some(1.0), "{r:?}");
    assert!((r.coverage.unwrap() - r.predicted as f64 / 7.0).abs() < 1e-9);
    assert!(r.by_level.values().map(|l| l.n).sum::<u64>() >= r.predicted);
    let json = serde_json::to_value(&r).unwrap();
    assert!(json.get("topicsWithExamples").is_some() && json["byLevel"].is_object() && json.get("accuracy").is_some());
}

#[test]
fn the_report_does_not_count_a_book_as_its_own_neighbour() {
    // Two topics of three identical-looking books each: with leave-one-out they still match their
    // topic, but a topic of exactly three examples drops to two and loses the signal (no cheating).
    let e = env();
    for i in 0..3 {
        put(&e, &format!("cook{i}.epub"), "Nấu ăn gia đình");
    }
    scan(&e);
    let cook = e.svc.add_topic("Nấu ăn", None, &[]).unwrap().id;
    let ids: Vec<i64> = items(&e).iter().map(|i| i.file_id).collect();
    e.svc
        .assign(&AssignDto {
            file_ids: ids,
            topic_id: Some(cook),
            remember: None,
        })
        .unwrap();
    let r = e.svc.classification_report().unwrap();
    assert_eq!(
        (r.labelled, r.predicted),
        (3, 0),
        "mỗi cuốn chỉ còn 2 ví dụ khi bỏ chính nó"
    );
}
