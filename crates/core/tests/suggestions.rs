mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use bo_core::control::ScanControl;
use bo_core::service::{AssignDto, Service, SuggestionFilterDto};
use bo_core::testing::DirRecycler;
use common::*;

struct Env {
    _tmp: tempfile::TempDir,
    root: PathBuf,
    svc: Service,
    db_dir: PathBuf,
}

fn put(root: &Path, name: &str, data: &[u8]) {
    let p = root.join(name);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, data).unwrap();
}

fn env() -> Env {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("lib");
    fs::create_dir_all(&root).unwrap();
    let rec = DirRecycler::new(tmp.path().join("bin")).unwrap();
    let db_dir = tmp.path().to_path_buf();
    let svc = bo_core::testing::with_test_extensions(Service::new(db_dir.join("bo.db"), Arc::new(rec)));
    svc.apply_template().unwrap();
    Env {
        _tmp: tmp,
        root,
        svc,
        db_dir,
    }
}

fn scan(e: &Env) {
    e.svc
        .scan(std::slice::from_ref(&e.root), &[], &ScanControl::new(), &mut |_| {})
        .unwrap();
}

fn filter(f: impl FnOnce(&mut SuggestionFilterDto)) -> SuggestionFilterDto {
    let mut d = SuggestionFilterDto::default();
    f(&mut d);
    d
}

/// 3 high (subject Programming), 2 medium (folder "Kinh tế - Quản trị"), 3 low (no signal, one is a scan).
fn library(e: &Env) {
    for i in 0..3 {
        put(
            &e.root,
            &format!("p{i}.epub"),
            &epub_full(&format!("P{i}"), "Au", &format!("id{i}"), "", "Programming"),
        );
    }
    for i in 0..2 {
        put(
            &e.root,
            &format!("Kinh tế - Quản trị/k{i}.bin"),
            format!("kt{i}").as_bytes(),
        );
    }
    put(&e.root, "q1.bin", b"qqq1");
    put(&e.root, "q2.bin", b"qqq2");
    put(&e.root, "scan.pdf", &scan_pdf(8, 8, &[0x80; 64]));
}

#[test]
fn counts_total_and_levels_cover_the_whole_filtered_set() {
    let e = env();
    library(&e);
    scan(&e);
    let all = e.svc.suggestions(&filter(|f| f.limit = 3)).unwrap();
    assert_eq!(all.total, 8);
    assert_eq!(
        (all.counts.high, all.counts.medium, all.counts.low, all.counts.assigned),
        (3, 2, 3, 0)
    );
    assert_eq!(all.items.len(), 3, "một trang");
    let high = e.svc.suggestions(&filter(|f| f.level = Some("high".into()))).unwrap();
    assert_eq!(
        (high.total, high.items.len(), high.counts.low),
        (3, 3, 3),
        "các tab luôn đếm đủ mọi mức"
    );
    assert_eq!(high.counts.high, 3);
    let scans = e.svc.suggestions(&filter(|f| f.only_scans = true)).unwrap();
    assert_eq!(scans.total, 1);
    assert!(scans.items[0].is_scan && scans.items[0].level == "low" && scans.items[0].topic_id.is_none());
    let lt = e
        .svc
        .topics()
        .unwrap()
        .into_iter()
        .find(|t| t.name == "Công nghệ thông tin - Lập trình")
        .unwrap()
        .id;
    let by_topic = e.svc.suggestions(&filter(|f| f.topic_id = Some(lt))).unwrap();
    assert_eq!(by_topic.total, 3);
    assert_eq!(
        by_topic.topic_counts.get(&lt),
        Some(&3),
        "đếm chủ đề bỏ qua bộ lọc chủ đề"
    );
    assert_eq!(all.topic_counts.get(&lt), Some(&3));
}

#[test]
fn paging_is_stable_complete_and_capped() {
    let e = env();
    library(&e);
    scan(&e);
    let mut seen = vec![];
    for off in (0..8).step_by(3) {
        let page = e.svc.suggestions(&filter(|f| (f.limit, f.offset) = (3, off))).unwrap();
        seen.extend(page.items.iter().map(|i| i.file_id));
    }
    let mut dedup = seen.clone();
    dedup.sort();
    dedup.dedup();
    assert_eq!((seen.len(), dedup.len()), (8, 8), "mỗi mục đúng một lần qua các trang");
    let past = e.svc.suggestions(&filter(|f| f.offset = 100)).unwrap();
    assert!(past.items.is_empty() && past.total == 8);
    // limit 0 means the default page and huge limits are capped at 500
    assert_eq!(
        e.svc.suggestions(&SuggestionFilterDto::default()).unwrap().items.len(),
        8
    );
    assert!(e.svc.suggestions(&filter(|f| f.limit = 1_000_000)).unwrap().items.len() <= 500);
}

#[test]
fn items_carry_metadata_and_readable_reasons() {
    let e = env();
    library(&e);
    scan(&e);
    let page = e
        .svc
        .suggestions(&SuggestionFilterDto {
            limit: 500,
            ..Default::default()
        })
        .unwrap();
    let p0 = page.items.iter().find(|i| i.path.ends_with("p0.epub")).unwrap();
    assert_eq!(
        (p0.title.as_deref(), p0.author.as_deref(), p0.level.as_str()),
        (Some("P0"), Some("Au"), "high")
    );
    assert!(p0.confidence >= 0.8 && p0.reasons[0].signal == "subject" && p0.reasons[0].text.contains("programming"));
    let k0 = page.items.iter().find(|i| i.path.ends_with("k0.bin")).unwrap();
    assert_eq!(k0.level, "medium");
    assert!(k0.reasons[0].text.contains("kinh tế"));
}

#[test]
fn thumbnail_of_a_scan_pdf_is_a_cached_png_data_url() {
    let e = env();
    let gray: Vec<u8> = (0..64u32 * 48).map(|i| (i % 251) as u8).collect();
    put(&e.root, "scan.pdf", &scan_pdf(64, 48, &gray));
    put(
        &e.root,
        "text.pdf",
        &text_pdf("T", "A", "plenty of text on this first page of the document"),
    );
    put(&e.root, "x.bin", b"not a pdf");
    scan(&e);
    let page = e
        .svc
        .suggestions(&SuggestionFilterDto {
            limit: 500,
            ..Default::default()
        })
        .unwrap();
    let id = |n: &str| page.items.iter().find(|i| i.path.ends_with(n)).unwrap().file_id;
    let url = e.svc.thumbnail(id("scan.pdf")).unwrap();
    let b64 = url.strip_prefix("data:image/png;base64,").expect("data URL");
    assert!(b64.starts_with("iVBOR"), "PNG base64: {}", &b64[..10]);
    // cached file exists under thumbs/ next to the DB
    let cached: Vec<_> = fs::read_dir(e.db_dir.join("thumbs")).unwrap().collect();
    assert_eq!(cached.len(), 1);
    // second call is served from the cache even if the source is gone
    fs::remove_file(e.root.join("scan.pdf")).unwrap();
    assert_eq!(e.svc.thumbnail(id("scan.pdf")).unwrap(), url);
    assert_eq!(e.svc.thumbnail(id("text.pdf")).unwrap_err().code, "no_thumbnail");
    assert_eq!(e.svc.thumbnail(id("x.bin")).unwrap_err().code, "no_thumbnail");
    assert_eq!(e.svc.thumbnail(999_999).unwrap_err().code, "unknown_file");
    // the scanned folder holds no thumbs directory
    assert!(!e.root.join("thumbs").exists());
}

#[test]
fn suggestion_and_topic_dtos_have_stable_json() {
    use bo_core::service::{AssignDto, LevelCountsDto, ReasonDto, SuggestionDto, SuggestionPageDto, TopicDto};
    let page = SuggestionPageDto {
        total: 1,
        counts: LevelCountsDto {
            high: 1,
            medium: 0,
            low: 0,
            assigned: 0,
        },
        topic_counts: std::collections::BTreeMap::from([(3, 1)]),
        new_count: 1,
        items: vec![SuggestionDto {
            file_id: 7,
            path: "C:\\a.pdf".into(),
            title: Some("T".into()),
            author: None,
            year: Some(2008),
            is_scan: true,
            is_new: true,
            topic_id: Some(3),
            tag_ids: vec![5],
            confidence: 0.9,
            level: "high".into(),
            assigned: false,
            source: None,
            reasons: vec![ReasonDto {
                signal: "subject".into(),
                text: "x".into(),
            }],
        }],
    };
    assert_eq!(
        serde_json::to_value(&page).unwrap(),
        serde_json::json!({
            "total": 1, "counts": {"high": 1, "medium": 0, "low": 0, "assigned": 0}, "topicCounts": {"3": 1}, "newCount": 1,
            "items": [{"fileId": 7, "path": "C:\\a.pdf", "title": "T", "author": null, "year": 2008, "isScan": true, "isNew": true,
                       "topicId": 3, "tagIds": [5], "confidence": 0.9, "level": "high", "assigned": false, "source": null,
                       "reasons": [{"signal": "subject", "text": "x"}]}]
        })
    );
    assert_eq!(
        serde_json::to_value(TopicDto {
            id: 1,
            name: "A".into(),
            parent_id: None,
            keywords: vec!["k".into()],
            position: 0
        })
        .unwrap(),
        serde_json::json!({"id": 1, "name": "A", "parentId": null, "keywords": ["k"], "position": 0})
    );
    let a: AssignDto = serde_json::from_str(r#"{"fileIds":[1,2],"topicId":null,"remember":"author"}"#).unwrap();
    assert_eq!(
        (a.file_ids, a.topic_id, a.remember),
        (vec![1, 2], None, Some("author".to_string()))
    );
    let f: SuggestionFilterDto = serde_json::from_str(r#"{"onlyScans":true,"topicId":4}"#).unwrap();
    assert_eq!((f.only_scans, f.topic_id, f.limit), (true, Some(4), 0));
}

#[test]
fn threshold_settings_move_suggestions_between_levels() {
    let e = env();
    library(&e);
    scan(&e);
    let mut s = e.svc.settings().unwrap();
    s.threshold_high = 0.9;
    s.threshold_low = 0.8;
    e.svc.save_settings(&s).unwrap();
    let r = e
        .svc
        .suggestions(&SuggestionFilterDto {
            limit: 500,
            ..Default::default()
        })
        .unwrap();
    assert_eq!((r.counts.high, r.counts.medium, r.counts.low), (0, 3, 5));
    for (hi, lo) in [(0.4, 0.6), (0.0, 0.0), (1.5, 0.5), (0.8, f64::NAN)] {
        s.threshold_high = hi;
        s.threshold_low = lo;
        assert_eq!(e.svc.save_settings(&s).unwrap_err().code, "bad_settings", "{hi} {lo}");
    }
}

#[test]
fn text_query_filters_by_path_and_updates_counts() {
    let e = env();
    library(&e);
    scan(&e);
    let r = e
        .svc
        .suggestions(&filter(|f| f.query = Some("  KINH ".into())))
        .unwrap();
    assert_eq!((r.total, r.counts.medium), (2, 2), "chỉ hai file trong thư mục Kinh tế");
    assert!(r.items.iter().all(|i| i.path.to_lowercase().contains("kinh")));
    assert_eq!(
        e.svc
            .suggestions(&filter(|f| f.query = Some("   ".into())))
            .unwrap()
            .total,
        8,
        "chuỗi rỗng là không lọc"
    );
    assert_eq!(
        e.svc
            .suggestions(&filter(|f| f.query = Some("zzzz-none".into())))
            .unwrap()
            .total,
        0
    );
}

#[test]
fn bulk_accepting_marks_the_books_as_automatic_and_can_be_undone() {
    let e = env();
    library(&e);
    scan(&e);
    let topics = e.svc.topics().unwrap();
    let mine = topics.iter().find(|t| t.name == "Khác").unwrap().id;
    let q1 = e
        .svc
        .suggestions(&filter(|f| f.limit = 500))
        .unwrap()
        .items
        .into_iter()
        .find(|i| i.path.ends_with("q1.bin"))
        .unwrap()
        .file_id;
    e.svc
        .assign(&AssignDto {
            file_ids: vec![q1],
            topic_id: Some(mine),
            remember: None,
        })
        .unwrap();

    let r = e.svc.apply_suggestions(&filter(|_| {})).unwrap();
    assert_eq!(r.assigned, 5, "3 high + 2 medium; low is left alone");
    let page = e.svc.suggestions(&filter(|f| f.limit = 500)).unwrap();
    for i in page.items.iter().filter(|i| i.assigned) {
        let (source, signal) = if i.file_id == q1 {
            ("manual", "manual")
        } else {
            ("auto", "auto")
        };
        assert_eq!(i.source.as_deref(), Some(source), "{}", i.path);
        assert_eq!(i.reasons[0].signal, signal);
    }
    assert!(page.items.iter().filter(|i| !i.assigned).all(|i| i.source.is_none()));
    let report = e.svc.classification_report().unwrap();
    assert_eq!(report.labelled, 1, "only what the user chose counts as truth");

    // one of the automatic books is then chosen by hand: undo must leave it alone
    let kept = page.items.iter().find(|i| i.source.as_deref() == Some("auto")).unwrap();
    e.svc
        .assign(&AssignDto {
            file_ids: vec![kept.file_id],
            topic_id: kept.topic_id,
            remember: None,
        })
        .unwrap();
    assert_eq!(e.svc.undo_suggestions(r.batch_id).unwrap(), 4);
    let after = e.svc.suggestions(&filter(|f| f.limit = 500)).unwrap();
    assert_eq!(after.counts.assigned, 2);
    assert_eq!((after.counts.high + after.counts.medium), 4);
    assert_eq!(
        e.svc.undo_suggestions(r.batch_id).unwrap(),
        0,
        "a second undo changes nothing"
    );
}

#[test]
fn bulk_accepting_follows_the_level_tab() {
    let e = env();
    library(&e);
    scan(&e);
    let r = e
        .svc
        .apply_suggestions(&filter(|f| f.level = Some("high".into())))
        .unwrap();
    assert_eq!(r.assigned, 3);
    let low = e
        .svc
        .apply_suggestions(&filter(|f| f.level = Some("low".into())))
        .unwrap();
    assert_eq!(low.assigned, 0, "weak guesses are never accepted in bulk");
}

#[test]
fn undoing_a_bulk_acceptance_keeps_a_tag_the_user_then_added_by_hand() {
    let e = env();
    library(&e);
    scan(&e);
    let applied = e.svc.apply_suggestions(&filter(|_| {})).unwrap();
    let assigned = e
        .svc
        .suggestions(&filter(|f| f.level = Some("assigned".into())))
        .unwrap();
    let book = &assigned.items[0];
    let other = e
        .svc
        .topics()
        .unwrap()
        .into_iter()
        .find(|t| Some(t.id) != book.topic_id)
        .unwrap()
        .id;
    // the bulk step tagged the book, then the user added the very same tag
    let store = bo_core::store::Store::open(&e.db_dir.join("bo.db")).unwrap();
    store
        .conn()
        .execute(
            "INSERT INTO file_tags (file_id, topic_id, created_at, batch) VALUES (?1, ?2, 0, ?3)",
            rusqlite::params![book.file_id, other, applied.batch_id],
        )
        .unwrap();
    e.svc
        .tag_files(&bo_core::service::TagDto {
            file_ids: vec![book.file_id],
            topic_id: other,
            add: true,
        })
        .unwrap();

    e.svc.undo_suggestions(applied.batch_id).unwrap();
    let kept: i64 = store
        .conn()
        .query_row(
            "SELECT COUNT(*) FROM file_tags WHERE file_id = ?1 AND topic_id = ?2",
            [book.file_id, other],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(kept, 1);
}

#[test]
fn the_whole_filtered_selection_comes_in_one_answer() {
    let e = env();
    library(&e);
    scan(&e);
    let high = e.svc.suggestions(&filter(|f| f.level = Some("high".into()))).unwrap();
    // paging fields of the list do not cut the selection short
    let all = e
        .svc
        .suggestion_ids(&filter(|f| {
            f.level = Some("high".into());
            f.limit = 1;
            f.offset = 2;
        }))
        .unwrap();
    let want: Vec<(i64, Option<i64>)> = high.items.iter().map(|i| (i.file_id, i.topic_id)).collect();
    assert_eq!(all.iter().map(|s| (s.file_id, s.topic_id)).collect::<Vec<_>>(), want);
}
