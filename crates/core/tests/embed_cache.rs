//! Content vectors are reused between suggestion pages, reports and clusters, and never go stale.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use bo_core::control::ScanControl;
use bo_core::service::{AssignDto, Service, SuggestionFilterDto};
use bo_core::store::Store;
use bo_core::testing::DirRecycler;

struct Env {
    _tmp: tempfile::TempDir,
    root: PathBuf,
    db: PathBuf,
    svc: Service,
}

fn env() -> Env {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("lib");
    fs::create_dir_all(&root).unwrap();
    let db = tmp.path().join("bo.db");
    let svc = bo_core::testing::with_test_extensions(Service::new(
        db.clone(),
        Arc::new(DirRecycler::new(tmp.path().join("bin")).unwrap()),
    ));
    svc.apply_template().unwrap();
    for (i, t) in [
        "rust lap trinh",
        "python lap trinh",
        "nau an mon viet",
        "banh ngot nau an",
        "lich su the gioi",
    ]
    .iter()
    .enumerate()
    {
        fs::write(root.join(format!("{t}.bin")), format!("content {i}")).unwrap();
    }
    let e = Env {
        _tmp: tmp,
        root,
        db,
        svc,
    };
    scan(&e);
    e
}

fn scan(e: &Env) {
    e.svc
        .scan(std::slice::from_ref(&e.root), &[], &ScanControl::new(), &mut |_| {})
        .unwrap();
}

fn page(svc: &Service) -> bo_core::service::SuggestionPageDto {
    svc.suggestions(&SuggestionFilterDto {
        limit: 100,
        ..Default::default()
    })
    .unwrap()
}

/// A service with an empty cache over the same database: what the uncached code returns.
fn fresh(e: &Env) -> Service {
    bo_core::testing::with_test_extensions(Service::new(
        e.db.clone(),
        Arc::new(DirRecycler::new(e.db.with_file_name("bin2")).unwrap()),
    ))
}

fn same_as_uncached(e: &Env) {
    assert_eq!(page(&e.svc), page(&fresh(e)));
    assert_eq!(e.svc.clusters().unwrap(), fresh(e).clusters().unwrap());
    assert_eq!(
        e.svc.classification_report().unwrap(),
        fresh(e).classification_report().unwrap()
    );
}

fn sql(e: &Env, q: &str) {
    Store::open(&e.db).unwrap().conn().execute_batch(q).unwrap();
}

#[test]
fn second_page_report_and_clusters_do_not_embed_again() {
    let e = env();
    let first = page(&e.svc);
    let n = e.svc.embed_computations();
    assert_eq!(n, 5, "one vector per distinct book text");
    assert_eq!(page(&e.svc), first);
    e.svc.classification_report().unwrap();
    e.svc.clusters().unwrap();
    assert_eq!(e.svc.embed_computations(), n);
    same_as_uncached(&e);
}

#[test]
fn assign_and_unassign_change_results_without_stale_data() {
    let e = env();
    page(&e.svc);
    let topic = e.svc.topics().unwrap()[0].id;
    let ids: Vec<i64> = page(&e.svc).items.iter().map(|i| i.file_id).take(2).collect();
    let a = |t| AssignDto {
        file_ids: ids.clone(),
        topic_id: t,
        remember: None,
    };
    e.svc.assign(&a(Some(topic))).unwrap();
    let after = page(&e.svc);
    assert_eq!(after.counts.assigned, 2);
    same_as_uncached(&e);
    e.svc.assign(&a(None)).unwrap();
    assert_eq!(page(&e.svc).counts.assigned, 0);
    same_as_uncached(&e);
}

#[test]
fn topic_edits_are_seen() {
    let e = env();
    page(&e.svc);
    let t = e.svc.add_topic("Lập trình mới", None, &["rust".to_string()]).unwrap();
    same_as_uncached(&e);
    e.svc.set_topic_keywords(t.id, &["python".to_string()]).unwrap();
    same_as_uncached(&e);
    e.svc.rename_topic(t.id, "Tên khác").unwrap();
    same_as_uncached(&e);
    e.svc.delete_topic(t.id).unwrap();
    same_as_uncached(&e);
}

#[test]
fn metadata_edit_recomputes_only_that_book() {
    let e = env();
    page(&e.svc);
    let n = e.svc.embed_computations();
    sql(
        &e,
        "UPDATE book_meta SET title = 'hoan toan moi' WHERE file_id = (SELECT MIN(id) FROM files)",
    );
    let p = page(&e.svc);
    assert_eq!(e.svc.embed_computations(), n + 1);
    assert!(p.items.iter().any(|i| i.title.as_deref() == Some("hoan toan moi")));
    same_as_uncached(&e);
}

#[test]
fn rescan_with_new_and_renamed_files_is_seen() {
    let e = env();
    page(&e.svc);
    let n = e.svc.embed_computations();
    fs::write(e.root.join("sach moi hoan toan.bin"), "zzz").unwrap();
    fs::rename(e.root.join("rust lap trinh.bin"), e.root.join("rust nang cao.bin")).unwrap();
    scan(&e);
    let p = page(&e.svc);
    assert_eq!(p.total, 6);
    assert_eq!(e.svc.embed_computations(), n + 2, "the new file and the renamed one");
    same_as_uncached(&e);
    fs::remove_file(e.root.join(Path::new("python lap trinh.bin"))).unwrap();
    scan(&e);
    same_as_uncached(&e);
}

#[test]
fn settings_that_change_thresholds_are_seen() {
    let e = env();
    page(&e.svc);
    let mut s = e.svc.settings().unwrap();
    s.threshold_high = 0.99;
    e.svc.save_settings(&s).unwrap();
    same_as_uncached(&e);
    s.threshold_high = 0.3;
    s.threshold_low = 0.1;
    e.svc.save_settings(&s).unwrap();
    same_as_uncached(&e);
}
