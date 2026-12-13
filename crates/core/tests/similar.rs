use std::collections::HashSet;
use std::time::Instant;

use bo_core::keep::KeepRules;
use bo_core::normalize::normalize_name;
use bo_core::similar::{Candidate, Kind, Params, cluster, similar_groups};
use bo_core::store::Store;

struct Db(Store, i64);

impl Db {
    fn new() -> Db {
        let s = Store::open_in_memory().unwrap();
        s.conn().execute("INSERT INTO roots (path) VALUES ('R')", []).unwrap();
        Db(s, 0)
    }
    /// Adds a file row; `hash` of None means not hashed. Returns its file id string.
    fn add(&mut self, name: &str, size: i64, hash: Option<u8>) -> String {
        self.add_full(name, size, hash, None, 0, "ok")
    }
    fn add_full(
        &mut self,
        name: &str,
        size: i64,
        hash: Option<u8>,
        file_id: Option<&str>,
        links: i64,
        status: &str,
    ) -> String {
        self.1 += 1;
        let fid = file_id.map(String::from).unwrap_or_else(|| format!("{:016X}", self.1));
        let ext = name.rsplit('.').next().unwrap_or("").to_lowercase();
        self.0
            .conn()
            .execute(
                "INSERT INTO files (root_id, path, name_nfc, size, mtime, ext, volume_id, file_id, link_count, status, hash_full)
                 VALUES (1, ?1, ?2, ?3, ?4, ?5, 'V', ?6, ?7, ?8, ?9)",
                rusqlite::params![
                    format!("R\\d{}\\{name}", self.1),
                    name,
                    size,
                    self.1,
                    ext,
                    fid,
                    links.max(1),
                    status,
                    hash.map(|h| vec![h; 32])
                ],
            )
            .unwrap();
        fid
    }
    fn groups(&self) -> Vec<bo_core::similar::SimilarGroup> {
        similar_groups(&self.0, &Params::default(), &KeepRules::default(), &HashSet::new())
            .unwrap()
            .groups
    }
}

fn names(g: &bo_core::similar::SimilarGroup) -> Vec<String> {
    let mut v: Vec<String> = g
        .members
        .iter()
        .map(|m| m.path.rsplit('\\').next().unwrap().to_string())
        .collect();
    v.sort();
    v
}

#[test]
fn same_name_different_content_is_a_name_group() {
    let mut d = Db::new();
    d.add("Clean Code.pdf", 5_000_000, Some(1));
    d.add("clean_code (1).pdf", 9_000_000, Some(2));
    d.add("Unrelated Cooking Guide.pdf", 5_000_000, Some(3));
    let g = d.groups();
    assert_eq!(g.len(), 1);
    assert_eq!(g[0].kind, Kind::Name);
    assert_eq!(names(&g[0]), ["Clean Code.pdf", "clean_code (1).pdf"]);
    assert!(g[0].reason.contains("duyệt tay") && g[0].score >= 0.85);
    assert!(!g[0].keep_all);
}

#[test]
fn nearly_equal_sizes_make_a_size_group() {
    let mut d = Db::new();
    d.add("Design Patterns.pdf", 10_000_000, Some(1));
    d.add("Design Patterns copy.pdf", 10_050_000, Some(2));
    let g = d.groups();
    assert_eq!((g.len(), g[0].kind), (1, Kind::Size));
    assert!(g[0].reason.contains('%'));
}

#[test]
fn same_name_other_format_is_a_format_group_that_keeps_all() {
    let mut d = Db::new();
    d.add("Dune.epub", 1_000_000, Some(1));
    d.add("Dune.pdf", 9_000_000, Some(2));
    let g = d.groups();
    assert_eq!((g.len(), g[0].kind), (1, Kind::Format));
    assert!(g[0].keep_all && g[0].reason.contains("EPUB") && g[0].reason.contains("PDF"));
    assert!(g[0].members[0].path.ends_with(".epub"), "định dạng ưu tiên đứng đầu");
}

#[test]
fn different_editions_are_a_version_group_that_keeps_all() {
    let mut d = Db::new();
    d.add("Clean Code 2008.pdf", 3_000_000, Some(1));
    d.add("Clean Code 2019.pdf", 6_000_000, Some(2));
    d.add("Clean Code 2nd edition.pdf", 6_000_001, Some(3));
    let g = d.groups();
    assert_eq!((g.len(), g[0].kind), (1, Kind::Version));
    assert_eq!(g[0].members.len(), 3);
    assert!(g[0].keep_all);
}

#[test]
fn exact_duplicates_are_not_reported_as_suspicions() {
    let mut d = Db::new();
    d.add("Clean Code.pdf", 5_000_000, Some(7));
    d.add("Clean Code (1).pdf", 5_000_000, Some(7));
    assert!(d.groups().is_empty());
    // but one exact pair plus a different file with the same name is still a group of three
    d.add("Clean Code - Copy.pdf", 6_000_000, Some(8));
    let g = d.groups();
    assert_eq!(g.len(), 1);
    assert_eq!(g[0].members.len(), 3);
}

#[test]
fn hardlinks_empty_and_error_rows_never_form_groups() {
    let mut d = Db::new();
    d.add_full("Dune.pdf", 5, Some(1), Some("AAAA"), 2, "ok");
    d.add_full("Dune hardlink.pdf", 5, Some(1), Some("AAAA"), 2, "ok");
    assert!(d.groups().is_empty(), "một file vật lý qua hai đường dẫn");
    d.add("Dune empty.pdf", 0, None);
    d.add_full("Dune broken.pdf", 7, None, None, 1, "error");
    assert!(d.groups().is_empty());
}

#[test]
fn unhashed_files_can_still_be_suspected() {
    let mut d = Db::new();
    d.add("Atlas of Anatomy.pdf", 5_000_000, None);
    d.add("Atlas of Anatomy (1).pdf", 8_000_000, None);
    assert_eq!(d.groups().len(), 1);
}

#[test]
fn threshold_and_dismissals_are_respected() {
    let mut d = Db::new();
    d.add("Python Cookbook Third Edition Recipes.pdf", 1_000_000, Some(1));
    d.add("Python Cookbook Recipes For Masters.pdf", 2_000_000, Some(2));
    let loose = Params {
        name_threshold: 0.6,
        ..Params::default()
    };
    let strict = Params {
        name_threshold: 0.95,
        ..Params::default()
    };
    let rules = KeepRules::default();
    assert_eq!(
        similar_groups(&d.0, &loose, &rules, &HashSet::new())
            .unwrap()
            .groups
            .len(),
        1
    );
    assert!(
        similar_groups(&d.0, &strict, &rules, &HashSet::new())
            .unwrap()
            .groups
            .is_empty()
    );
    let id = similar_groups(&d.0, &loose, &rules, &HashSet::new()).unwrap().groups[0]
        .id
        .clone();
    let dismissed: HashSet<String> = [id].into();
    assert!(
        similar_groups(&d.0, &loose, &rules, &dismissed)
            .unwrap()
            .groups
            .is_empty()
    );
}

#[test]
fn oversize_blocks_are_skipped_and_counted() {
    let mut d = Db::new();
    for i in 0..30 {
        d.add(
            &format!("Common Title Alpha Beta Gamma Delta {i}.pdf"),
            1_000 + i,
            Some(i as u8),
        );
    }
    let p = Params {
        max_block: 10,
        ..Params::default()
    };
    let r = similar_groups(&d.0, &p, &KeepRules::default(), &HashSet::new()).unwrap();
    assert!(
        r.stats.skipped_blocks >= 1 && r.stats.skipped_files >= 30,
        "{:?}",
        r.stats
    );
}

fn lcg(s: &mut u64) -> u64 {
    *s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *s >> 33
}

#[test]
fn fifty_thousand_names_cluster_fast_with_few_comparisons() {
    let mut seed = 42u64;
    let vocab: Vec<String> = (0..6000).map(|i| format!("w{i}x")).collect();
    let n = 50_000usize;
    let cands: Vec<Candidate> = (0..n)
        .map(|i| {
            let words = 3 + (lcg(&mut seed) % 3) as usize;
            let mut name = String::new();
            for _ in 0..words {
                // skewed: a few very common words, many rare ones
                let r = lcg(&mut seed) % 100;
                let idx = if r < 20 {
                    lcg(&mut seed) % 30
                } else {
                    lcg(&mut seed) % 6000
                };
                name.push_str(&vocab[idx as usize]);
                name.push(' ');
            }
            Candidate {
                id: i as i64,
                identity: format!("f{i}"),
                ext: "pdf".into(),
                size: 1_000 + i as i64,
                hash: Some(vec![(i % 251) as u8; 32]),
                name: normalize_name(&format!("{name}.pdf")),
            }
        })
        .collect();
    let t = Instant::now();
    let (_, stats) = cluster(&cands, &Params::default());
    let elapsed = t.elapsed();
    let all_pairs = (n as u64) * (n as u64 - 1) / 2;
    assert!(
        stats.comparisons * 100 < all_pairs,
        "so quá nhiều cặp: {} / {all_pairs}",
        stats.comparisons
    );
    assert!(elapsed.as_secs() < 20, "quá chậm: {elapsed:?}");
    eprintln!(
        "50k names: {} comparisons, {} skipped blocks, {elapsed:?}",
        stats.comparisons, stats.skipped_blocks
    );
}
