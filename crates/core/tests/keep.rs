use bo_core::keep::{Contender, KeepRules, explain, rank};

const DAY: i64 = 86_400_000_000_000;

fn c(path: &str, ext: &str, size: i64, mtime: i64, ctime: Option<i64>) -> Contender {
    Contender {
        path: path.into(),
        ext: ext.into(),
        size,
        mtime,
        ctime,
        meta_score: 0,
    }
}

fn order(items: &mut Vec<Contender>, rules: &KeepRules) -> (Vec<String>, String) {
    let why = rank(items, rules);
    (items.iter().map(|i| i.path.clone()).collect(), why)
}

#[test]
fn preferred_folder_beats_everything_else() {
    let rules = KeepRules {
        preferred_roots: vec!["D:/Library/".into()],
        ..KeepRules::default()
    };
    let mut v = vec![
        c("E:\\x\\a.epub", "epub", 9_000, 1, Some(1)),
        c("d:\\library\\b.pdf", "pdf", 1, 99, Some(99)),
    ];
    let (o, why) = order(&mut v, &rules);
    assert_eq!(o[0], "d:\\library\\b.pdf");
    assert!(why.contains("thư mục ưu tiên"), "{why}");
}

#[test]
fn a_folder_that_merely_shares_a_prefix_is_not_preferred() {
    let rules = KeepRules {
        preferred_roots: vec!["D:\\Lib".into()],
        ..KeepRules::default()
    };
    let mut v = vec![
        c("D:\\Library2\\a.pdf", "pdf", 5, 1, None),
        c("D:\\Lib\\b.pdf", "pdf", 5, 2, None),
    ];
    assert_eq!(order(&mut v, &rules).0[0], "D:\\Lib\\b.pdf");
}

#[test]
fn format_order_decides_next_and_unlisted_formats_rank_last() {
    let rules = KeepRules::default();
    let mut v = vec![
        c("x\\a.djvu", "djvu", 99, 1, None),
        c("x\\b.pdf", "pdf", 1, 5, None),
        c("x\\c.epub", "epub", 1, 9, None),
    ];
    let (o, why) = order(&mut v, &rules);
    assert_eq!(o, ["x\\c.epub", "x\\b.pdf", "x\\a.djvu"]);
    assert!(why.contains("EPUB"), "{why}");
}

#[test]
fn larger_size_wins_only_when_the_format_is_the_same() {
    let rules = KeepRules::default();
    let mut same = vec![
        c("x\\small.pdf", "pdf", 10, 1, None),
        c("x\\big.pdf", "pdf", 20, 9, None),
    ];
    let (o, why) = order(&mut same, &rules);
    assert_eq!(o[0], "x\\big.pdf");
    assert!(why.contains("dung lượng"), "{why}");
    // different formats ranked equal (both unlisted): size must not decide, age does
    let mut mixed = vec![c("x\\a.djvu", "djvu", 99, 9, None), c("x\\b.chm", "chm", 1, 1, None)];
    assert_eq!(order(&mut mixed, &rules).0[0], "x\\b.chm");
}

#[test]
fn older_creation_date_wins_when_trustworthy() {
    let rules = KeepRules::default();
    // mtime says b is older, ctime says a is older; both ctimes are sane, so ctime decides
    let mut v = vec![
        c("x\\a.pdf", "pdf", 5, 2 * DAY, Some(2 * DAY - 1)),
        c("x\\b.pdf", "pdf", 5, DAY, Some(2 * DAY)),
    ];
    let (o, why) = order(&mut v, &rules);
    assert_eq!(o[0], "x\\a.pdf");
    assert!(why.contains("ngày tạo"), "{why}");
}

#[test]
fn creation_date_is_ignored_when_it_looks_like_a_copy() {
    let rules = KeepRules::default();
    // b was created 5 days after its mtime (a copied file): fall back to mtime for everyone
    let mut v = vec![
        c("x\\a.pdf", "pdf", 5, 4 * DAY, Some(4 * DAY)),
        c("x\\b.pdf", "pdf", 5, DAY, Some(6 * DAY)),
    ];
    let (o, why) = order(&mut v, &rules);
    assert_eq!(o[0], "x\\b.pdf");
    assert!(why.contains("ngày sửa"), "{why}");
    // a missing ctime also forces mtime
    let mut w = vec![
        c("x\\a.pdf", "pdf", 5, 4 * DAY, Some(DAY)),
        c("x\\b.pdf", "pdf", 5, 3 * DAY, None),
    ];
    assert_eq!(order(&mut w, &rules).0[0], "x\\b.pdf");
}

#[test]
fn ties_fall_back_to_shorter_path_then_alphabetical() {
    let rules = KeepRules::default();
    let mut v = vec![
        c("x\\longer-name.pdf", "pdf", 5, 1, None),
        c("x\\a.pdf", "pdf", 5, 1, None),
    ];
    let (o, why) = order(&mut v, &rules);
    assert_eq!(o[0], "x\\a.pdf");
    assert!(why.contains("ngắn"), "{why}");
    let mut t = vec![c("x\\b.pdf", "pdf", 5, 1, None), c("x\\a.pdf", "pdf", 5, 1, None)];
    let (o, why) = order(&mut t, &rules);
    assert_eq!(o[0], "x\\a.pdf");
    assert!(why.contains("chữ cái"), "{why}");
}

#[test]
fn ranking_is_a_total_order_for_many_mixed_items() {
    // would panic in sort_by if the comparator were inconsistent
    let rules = KeepRules::default();
    let exts = ["pdf", "epub", "djvu", "chm", "mobi"];
    let mut v: Vec<Contender> = (0..200)
        .map(|i| {
            c(
                &format!("x\\f{i}.{}", exts[i % 5]),
                exts[i % 5],
                (i * 7 % 13) as i64,
                (i * 3 % 11) as i64,
                if i % 4 == 0 { None } else { Some(i as i64) },
            )
        })
        .collect();
    rank(&mut v, &rules);
    assert_eq!(v.len(), 200);
}

#[test]
fn single_item_has_no_reason() {
    let mut v = vec![c("x\\a.pdf", "pdf", 1, 1, None)];
    assert_eq!(rank(&mut v, &KeepRules::default()), "");
}

#[test]
fn categorized_folder_beats_uncategorized_even_when_older_or_larger() {
    let rules = KeepRules::default();
    for category in ["Selfhelp", "Kien thuc"] {
        let mut v = vec![
            c("D:\\ProjectAcer\\Other\\Sach.pdf", "pdf", 9_000, 1, Some(1)),
            c(
                &format!("D:\\ProjectAcer\\Other\\{category}\\Sach.pdf"),
                "pdf",
                5,
                99,
                Some(99),
            ),
        ];
        let (o, why) = order(&mut v, &rules);
        assert!(o[0].contains(category), "{category}: {o:?}");
        assert!(o[1].contains("Other\\Sach.pdf"), "{category}: {o:?}");
        assert!(why.contains("thư mục đã phân loại"), "{category}: {why}");
    }
}

#[test]
fn ranked_generic_folders_are_uncategorized() {
    for generic in ["Other", "Downloads", "Inbox", "Chưa phân loại", "Tải về"] {
        let rules = KeepRules::default();
        let mut v = vec![
            c(&format!("D:/Books/{generic}/Sach.pdf"), "pdf", 5, 1, None),
            c("D:/Books/Selfhelp/Sach.pdf", "pdf", 5, 99, None),
        ];
        let (o, why) = order(&mut v, &rules);
        assert!(o[0].contains("Selfhelp"), "{generic}: {o:?}");
        assert!(why.contains("thư mục đã phân loại"), "{generic}: {why}");
    }
}

#[test]
fn explicitly_preferred_root_still_beats_an_automatic_category_folder() {
    let rules = KeepRules {
        preferred_roots: vec!["D:/Other".into()],
        ..KeepRules::default()
    };
    let mut v = vec![
        c("D:/Other/Sach.pdf", "pdf", 5, 99, None),
        c("D:/Selfhelp/Sach.pdf", "pdf", 5, 1, None),
    ];
    let (o, why) = order(&mut v, &rules);
    assert!(o[0].contains("Other"), "{o:?}");
    assert!(why.contains("thư mục ưu tiên"), "{why}");
}

#[test]
fn informative_filename_beats_plain_name_even_when_older_or_larger() {
    let rules = KeepRules::default();
    let mut v = vec![
        c("D:\\Books\\Selfhelp\\Sach.pdf", "pdf", 9_000, 1, Some(1)),
        c(
            "D:\\Books\\Selfhelp\\Sach (scan) - Nguyen Van A.pdf",
            "pdf",
            5,
            99,
            Some(99),
        ),
    ];
    let (o, why) = order(&mut v, &rules);
    assert!(o[0].contains("(scan)"), "{o:?}");
    assert!(why.contains("tên file"), "{why}");
}

#[test]
fn author_or_year_makes_the_filename_more_informative() {
    let rules = KeepRules::default();
    let mut author = vec![
        c("D:/Books/Selfhelp/Sach.pdf", "pdf", 5, 1, None),
        c("D:/Books/Selfhelp/Sach - Tac Gia.pdf", "pdf", 5, 1, None),
    ];
    let (o, why) = order(&mut author, &rules);
    assert!(o[0].contains("Tac Gia"), "{o:?}");
    assert!(why.contains("tên file"), "{why}");

    let mut year = vec![
        c("D:/Books/Selfhelp/Sach.pdf", "pdf", 5, 1, None),
        c("D:/Books/Selfhelp/Sach (2008).pdf", "pdf", 5, 1, None),
    ];
    let (o, why) = order(&mut year, &rules);
    assert!(o[0].contains("2008"), "{o:?}");
    assert!(why.contains("tên file"), "{why}");
}

#[test]
fn copy_suffix_loses_when_a_filename_carries_useful_information() {
    let rules = KeepRules::default();
    let mut v = vec![
        c("D:/Books/Selfhelp/Sach (scan).pdf", "pdf", 5, 50, None),
        c("D:/Books/Selfhelp/Sach (scan) (1).pdf", "pdf", 5, 1, None),
    ];
    let (o, why) = order(&mut v, &rules);
    assert_eq!(o[0], "D:/Books/Selfhelp/Sach (scan).pdf");
    assert!(why.contains("tên file"), "{why}");
}

#[test]
fn categorized_folder_outranks_format_and_filename_cues() {
    let rules = KeepRules::default();
    let mut v = vec![
        c(
            "D:/ProjectAcer/Other/Sach (scan) - Tac Gia.epub",
            "epub",
            9_000,
            1,
            Some(1),
        ),
        c("D:/ProjectAcer/Other/Selfhelp/Sach.pdf", "pdf", 5, 99, Some(99)),
    ];
    let (o, why) = order(&mut v, &rules);
    assert!(o[0].contains("Selfhelp"), "{o:?}");
    assert!(why.contains("thư mục đã phân loại"), "{why}");
}

#[test]
fn custom_uncategorized_folders_replace_the_default_list() {
    let rules = KeepRules {
        uncategorized_folders: vec!["Selfhelp".into()],
        ..KeepRules::default()
    };
    let mut v = vec![
        c("D:/Books/Selfhelp/Sach.pdf", "pdf", 5, 1, None),
        c("D:/Books/Other/Sach.pdf", "pdf", 5, 99, Some(99)),
    ];
    let (o, why) = order(&mut v, &rules);
    assert!(o[0].contains("Other"), "{o:?}");
    assert!(why.contains("thư mục đã phân loại"), "{why}");
}

#[test]
fn explain_reports_rank_factors_and_member_summaries() {
    let rules = KeepRules {
        preferred_roots: vec!["Selfhelp".into()],
        uncategorized_folders: vec!["other".into()],
        ..KeepRules::default()
    };
    let mut v = vec![
        c("D:/Other/Sach (scan) - Tac Gia.pdf", "pdf", 5, 1, Some(1)),
        c("D:/Selfhelp/Sach - Tac Gia.pdf", "pdf", 5, 99, Some(99)),
    ];
    rank(&mut v, &rules);
    let details = explain(&v, &rules);
    assert_eq!(details.len(), 2);
    let kept = details.iter().find(|d| d.path.contains("Selfhelp")).unwrap();
    assert_eq!(kept.rank, 0);
    assert_eq!(kept.summary, "Được đề xuất giữ");
    assert!(
        kept.factors.iter().any(|f| f == "Thư mục ưu tiên"),
        "{:?}",
        kept.factors
    );
    assert!(
        kept.factors.iter().any(|f| f == "Thư mục đã phân loại"),
        "{:?}",
        kept.factors
    );
    let other = details.iter().find(|d| d.path.contains("Other")).unwrap();
    assert_eq!(other.rank, 1);
    assert!(other.summary.contains("thư mục ưu tiên"), "{}", other.summary);
    assert!(
        other.factors.iter().any(|f| f.contains("Tên file")),
        "{:?}",
        other.factors
    );
}

#[test]
fn preferred_folder_name_matches_a_path_component_case_insensitively() {
    let rules = KeepRules {
        preferred_roots: vec!["Selfhelp".into()],
        ..KeepRules::default()
    };
    let mut v = vec![
        c("D:/ProjectAcer/Other/Sach.pdf", "pdf", 9_000, 1, Some(1)),
        c("D:/ProjectAcer/Other/selfhelp/Sach.pdf", "pdf", 5, 99, Some(99)),
    ];
    let (o, why) = order(&mut v, &rules);
    assert!(o[0].contains("selfhelp"), "{o:?}");
    assert!(why.contains("thư mục ưu tiên"), "{why}");
}

#[test]
fn preferred_folder_name_does_not_match_a_prefix_or_the_file_name() {
    let rules = KeepRules {
        preferred_roots: vec!["Selfhelp".into()],
        ..KeepRules::default()
    };
    let mut v = vec![
        c("D:/Books/Selfhelp2/Sach.pdf", "pdf", 5, 1, None),
        c("D:/Books/Alpha/Sach.pdf", "pdf", 5, 99, Some(99)),
    ];
    let (_, why) = order(&mut v, &rules);
    assert!(!why.contains("thư mục ưu tiên"), "{why}");

    let mut w = vec![
        c("D:/Books/Alpha/Selfhelp.pdf", "pdf", 5, 1, None),
        c("D:/Books/Alpha/Other.pdf", "pdf", 5, 99, Some(99)),
    ];
    let (_, why) = order(&mut w, &rules);
    assert!(!why.contains("thư mục ưu tiên"), "{why}");
}

#[test]
fn preferred_folder_names_keep_their_configured_order() {
    let rules = KeepRules {
        preferred_roots: vec!["Selfhelp".into(), "Kien thuc".into()],
        ..KeepRules::default()
    };
    let mut v = vec![
        c("D:/ProjectAcer/Other/Kien thuc/Sach.pdf", "pdf", 5, 1, None),
        c("D:/ProjectAcer/Other/Selfhelp/Sach.pdf", "pdf", 5, 99, Some(99)),
    ];
    let (o, why) = order(&mut v, &rules);
    assert!(o[0].contains("Selfhelp"), "{o:?}");
    assert!(why.contains("thư mục ưu tiên"), "{why}");
}

#[test]
fn scan_preference_can_prefer_the_non_scan_copy() {
    let rules = KeepRules {
        prefer_scan_names: false,
        ..KeepRules::default()
    };
    let mut v = vec![
        c("D:/Books/Selfhelp/Sach (scan) - Tac Gia.pdf", "pdf", 9_000, 1, Some(1)),
        c("D:/Books/Selfhelp/Sach - Tac Gia.pdf", "pdf", 5, 99, Some(99)),
    ];
    let (o, why) = order(&mut v, &rules);
    assert_eq!(o[0], "D:/Books/Selfhelp/Sach - Tac Gia.pdf");
    assert!(why.contains("không scan"), "{why}");
}
