mod common;

use std::fs;
use std::sync::Arc;

use bo_core::cluster::*;
use bo_core::control::ScanControl;
use bo_core::service::{AssignDto, Service, SuggestionFilterDto};
use bo_core::testing::DirRecycler;
use common::*;

fn texts(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

const COOK: [&str; 4] = [
    "Công thức nấu ăn gia đình",
    "Nấu ăn ngon mỗi ngày",
    "Món ăn Việt nấu ăn",
    "Bí quyết nấu ăn",
];
const CODE: [&str; 3] = [
    "Lập trình máy tính cơ bản",
    "Máy tính và lập trình",
    "Giáo trình lập trình máy tính",
];

#[test]
fn groups_similar_titles_and_drops_small_or_unrelated_ones() {
    let mut v: Vec<&str> = COOK.to_vec();
    v.extend(CODE);
    v.push("Lịch sử thế giới cổ đại");
    v.push("");
    let t = texts(&v);
    let cs = cluster(&t);
    assert_eq!(cs.len(), 2, "{cs:?}");
    assert_eq!(cs[0].members, vec![0, 1, 2, 3], "nhóm lớn nhất đứng đầu");
    assert_eq!(cs[1].members, vec![4, 5, 6]);
    assert!(!cs.iter().any(|c| c.members.contains(&7) || c.members.contains(&8)));
}

#[test]
fn labels_use_distinctive_words_with_their_diacritics() {
    let mut v: Vec<&str> = COOK.to_vec();
    v.extend(CODE);
    let cs = cluster(&texts(&v));
    assert!(cs[0].keywords.contains(&"nấu".to_string()), "{:?}", cs[0].keywords);
    assert!(
        cs[1].keywords.iter().any(|k| k == "lập" || k == "trình" || k == "máy"),
        "{:?}",
        cs[1].keywords
    );
    assert!(cs[0].keywords.len() <= LABEL_WORDS);
    // words shared by every group are not distinctive
    assert!(!cs[0].keywords.iter().any(|k| k == "và"));
}

#[test]
fn clustering_is_deterministic_and_handles_degenerate_input() {
    let t = texts(&COOK);
    assert_eq!(cluster(&t), cluster(&t));
    assert!(cluster(&[]).is_empty());
    assert!(cluster(&texts(&["", "the and", "2019"])).is_empty());
    assert!(
        cluster(&texts(&["Nấu ăn", "Nấu ăn"])).is_empty(),
        "dưới {MIN_CLUSTER} cuốn thì không thành nhóm"
    );
}

#[test]
fn the_service_clusters_only_unassigned_books_and_the_group_can_be_assigned() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("lib");
    fs::create_dir_all(&root).unwrap();
    let svc = Service::new(
        tmp.path().join("bo.db"),
        Arc::new(DirRecycler::new(tmp.path().join("bin")).unwrap()),
    );
    for (i, t) in COOK.iter().chain(CODE.iter()).enumerate() {
        fs::write(
            root.join(format!("b{i}.epub")),
            epub_full(t, "Au", &format!("b{i}"), "", ""),
        )
        .unwrap();
    }
    svc.scan(std::slice::from_ref(&root), &[], &ScanControl::new(), &mut |_| {})
        .unwrap();
    let r = svc.clusters().unwrap();
    assert_eq!((r.considered, r.skipped, r.clusters.len()), (7, 0, 2));
    let first = &r.clusters[0];
    assert_eq!(first.size, 4);
    assert_eq!(first.samples.len(), 4);
    assert!(first.keywords.contains(&"nấu".to_string()));
    // naming a group = creating a topic and assigning its books; afterwards they leave the clusters
    let topic = svc.add_topic("Nấu ăn", None, &first.keywords).unwrap().id;
    svc.assign(&AssignDto {
        file_ids: first.file_ids.clone(),
        topic_id: Some(topic),
        remember: None,
    })
    .unwrap();
    let after = svc.clusters().unwrap();
    assert_eq!((after.considered, after.clusters.len()), (3, 1));
    let page = svc
        .suggestions(&SuggestionFilterDto {
            limit: 500,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(page.items.iter().filter(|i| i.assigned).count(), 4);
    let json = serde_json::to_value(&r).unwrap();
    assert!(json["clusters"][0].get("fileIds").is_some() && json.get("considered").is_some());
}
