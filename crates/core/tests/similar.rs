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

/// Shapes of the false reports found in a review of 50 real groups, with made-up titles.
#[test]
fn different_volumes_and_swapped_words_are_not_suspected_duplicates() {
    let apart: &[&[&str]] = &[
        &[
            "Chuyen lang toi - Tap 100.mobi",
            "Chuyen lang toi - Tap 102.mobi",
            "Chuyen lang toi T001.mobi",
            "Chuyen lang toi T002.mobi",
        ],
        &[
            "Ngai vang gay - Tap 1 - A. Tac Gia.azw3",
            "Ngai vang gay - Tap 2 - A. Tac Gia.azw3",
        ],
        &[
            "Vuon, 3 cay co thu - 1 - Lam An.azw3",
            "Vuon, 3 cay co thu - 3 - Lam An.azw3",
        ],
        &["Bach khoa lam vuon - Tập 3.pdf", "Bach khoa lam vuon -Tập 4.pdf"],
        &["Gan lì 1 (scan) - Vu Hoa.pdf", "Gan lì 2 (scan) - Vu Hoa.pdf"],
        &[
            "SPCB 2 - Se chia tam tinh cuoc song - Mai Lan.azw3",
            "SPCB 3 - Se chia tam tinh cuoc song - Mai Lan.azw3",
        ],
        &[
            "Rong lua 1 - Nguoi cuoi rong (Phan 1) - K. Paul.mobi",
            "Rong lua 1 - Nguoi cuoi rong (Phan 2) - K. Paul.mobi",
        ],
        &[
            "HUONG-DAN-CHOI-DAN-CHO-TRE-EM-LE-AN-p1.pdf",
            "HUONG-DAN-CHOI-DAN-CHO-TRE-EM-LE-AN-p2.pdf",
        ],
        &[
            "Cam nang ren luyen Viết - R. Paul, L. Elder.pdf",
            "Cam nang ren luyen Đọc - R. Paul, L. Elder.pdf",
        ],
        &["Nghĩ ngược lại - Tran Van Binh.epub", "Nghĩ Mở ra - Tran Van Binh.epub"],
    ];
    for names_apart in apart {
        let mut db = Db::new();
        for (i, n) in names_apart.iter().enumerate() {
            db.add(n, 1000 + i as i64 * 500, Some(i as u8 + 1));
        }
        assert!(
            db.groups().is_empty(),
            "{names_apart:?}: {:?}",
            db.groups().iter().map(names).collect::<Vec<_>>()
        );
    }
}

#[test]
fn same_book_under_slightly_different_names_is_still_reported() {
    let together: &[&[&str]] = &[
        &["10. Loi thu cua nguoi giu kho.epub", "Lời thú của người giữ kho.pdf"],
        &["38 la thu gui con trai (scan).pdf", "38 Lá Thư Gửi Con Trai.pdf"],
        &["Mot tu duy moi la - D. Pink.epub", "Mot tu duy moi la - D. Pink.mobi"],
        &["De thi chung chi moi gioi.pdf", "De thi chung chi moi gioi_2.pdf"],
        // a cut-off last word, and a typo in the author
        &[
            "Tim hieu lich su kien truc co do thanh p - Tran V. Lam.mobi",
            "Tim hieu lich su kien truc do thanh pho - Tran V. Lam.pdf",
        ],
        &[
            "Cach trong rau sach tai nha khong bao gio lo - Daniel Howard.epub",
            "cach trong rau sach tai nha khong bao gio -danel howard.pdf",
        ],
        &["Ngai vang gay - Tap 2.azw3", "Ngai vang gay - Tập 2.epub"],
        &[
            "Trieu do cuoi tuan ENG - N. Ka.epub",
            "Trieu do cuoi tuan VIE - N. Ka.epub",
        ],
    ];
    for same in together {
        let mut db = Db::new();
        for (i, n) in same.iter().enumerate() {
            db.add(n, 1000 + i as i64 * 500, Some(i as u8 + 1));
        }
        assert_eq!(db.groups().len(), 1, "{same:?}");
    }
}

#[test]
fn an_unnumbered_name_does_not_chain_two_volumes_together() {
    let mut db = Db::new();
    db.add("Ngai vang gay.pdf", 1000, Some(1));
    db.add("Ngai vang gay - Tap 1.pdf", 2000, Some(2));
    db.add("Ngai vang gay - Tap 2.pdf", 3000, Some(3));
    for g in db.groups() {
        let n = names(&g);
        assert!(
            !(n.iter().any(|x| x.contains("Tap 1")) && n.iter().any(|x| x.contains("Tap 2"))),
            "{n:?}"
        );
    }
}

#[test]
fn a_dismissed_group_can_be_listed_again_and_restored() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("Mot tu duy moi - D. Pink.epub"), b"one").unwrap();
    std::fs::write(dir.path().join("Mot tu duy moi - D. Pink.mobi"), b"other bytes").unwrap();
    let db = tempfile::tempdir().unwrap();
    let svc = service(db.path());
    svc.scan(&[dir.path().to_path_buf()], &[], &Default::default(), &mut |_| {})
        .unwrap();
    let id = svc.similar_groups().unwrap().groups[0].id.clone();

    svc.dismiss_similar(&id).unwrap();
    let r = svc.similar_groups().unwrap();
    assert!(r.groups.is_empty());
    assert_eq!(r.dismissed.iter().map(|g| &g.id).collect::<Vec<_>>(), [&id]);

    svc.restore_similar(&id).unwrap();
    let r = svc.similar_groups().unwrap();
    assert_eq!((r.groups.len(), r.dismissed.len()), (1, 0));
}

#[test]
fn identical_files_named_as_different_parts_are_flagged() {
    let dir = tempfile::tempdir().unwrap();
    for n in ["Giao trinh (Phan 6).pdf", "Giao trinh (Phan 7).pdf"] {
        std::fs::write(dir.path().join(n), b"same bytes").unwrap();
    }
    for n in ["Sach.pdf", "Sach (1).pdf"] {
        std::fs::write(dir.path().join(n), b"copy").unwrap();
    }
    let db = tempfile::tempdir().unwrap();
    let svc = service(db.path());
    svc.scan(&[dir.path().to_path_buf()], &[], &Default::default(), &mut |_| {})
        .unwrap();
    let mut flags: Vec<(usize, bool)> = svc
        .groups()
        .unwrap()
        .iter()
        .map(|g| (g.size as usize, g.name_warning))
        .collect();
    flags.sort();
    assert_eq!(flags, [(4, false), (10, true)]);
}

fn service(db: &std::path::Path) -> bo_core::service::Service {
    let bin = std::sync::Arc::new(bo_core::testing::DirRecycler::new(db.join("bin")).unwrap());
    bo_core::testing::with_test_extensions(bo_core::service::Service::new(db.join("bo.db"), bin))
}

#[test]
fn names_that_each_have_words_of_their_own_are_different_books() {
    let guide = "Cam nang cham soc cay canh trong nha";
    for (a, b) in [("dao", "hoa giay"), ("mai", "xuong rong")] {
        let one = normalize_name(&format!("{guide} {a} - Le Minh.pdf"));
        let two = normalize_name(&format!("{guide} {b} - Le Minh.pdf"));
        assert!(groups_of(&[one, two]).is_empty(), "{a} / {b}");
    }
}

#[test]
fn an_extra_number_on_one_side_still_groups_but_other_volumes_do_not() {
    let same = |a: &str, b: &str| !groups_of(&[normalize_name(a), normalize_name(b)]).is_empty();
    assert!(same(
        "Harry Potter va Hoang tu Lai 3 tap 1.pdf",
        "Harry Potter va Hoang tu Lai tap 1.epub"
    ));
    assert!(!same(
        "Toan cao cap dai so tuyen tinh tap 1.pdf",
        "Toan cao cap dai so tuyen tinh tap 2.pdf"
    ));
    assert!(!same(
        "Giao trinh toan 12 nang cao tap 1.pdf",
        "Giao trinh toan 11 nang cao tap 1.pdf"
    ));
    assert!(!same(
        "Sach giao khoa vat ly dai cuong tap 1.pdf",
        "Sach giao khoa vat ly dai cuong 2.pdf"
    ));
}

fn groups_of(names: &[bo_core::normalize::Normalized]) -> Vec<bo_core::similar::RawCluster> {
    let cands: Vec<Candidate> = names
        .iter()
        .enumerate()
        .map(|(i, n)| Candidate {
            id: i as i64,
            identity: i.to_string(),
            ext: "pdf".into(),
            size: 1000 * (i as i64 + 1),
            hash: None,
            name: n.clone(),
        })
        .collect();
    cluster(&cands, &Params::default()).0
}

#[test]
fn every_copy_of_one_volume_joins_the_same_group() {
    let names: Vec<_> = ["azw3", "epub", "mobi"]
        .iter()
        .map(|e| normalize_name(&format!("Ngai vang gay - Tap 2.{e}")))
        .collect();
    let groups = groups_of(&names);
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].members.len(), 3);
}
