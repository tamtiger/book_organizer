use bo_core::classify::*;
use bo_core::normalize::fold_tokens;
use unicode_normalization::UnicodeNormalization;

fn topics() -> Vec<TopicDef> {
    TEMPLATE_VI
        .iter()
        .enumerate()
        .map(|(i, (name, kws))| TopicDef {
            id: i as i64 + 1,
            name: (*name).to_string(),
            parent_id: None,
            keywords: kws.iter().map(|k| (*k).to_string()).collect(),
        })
        .collect()
}

fn all_topics() -> Vec<TopicDef> {
    let mut out = topics();
    let mut next = out.len() as i64 + 1;
    let fiction_parent = next;
    next += 1;
    out.push(TopicDef {
        id: fiction_parent,
        name: FICTION_GROUP_NAME.to_string(),
        parent_id: None,
        keywords: Vec::new(),
    });
    for (name, kws) in TEMPLATE_FICTION_VI {
        out.push(TopicDef {
            id: next,
            name: (*name).to_string(),
            parent_id: Some(fiction_parent),
            keywords: kws.iter().map(|k| (*k).to_string()).collect(),
        });
        next += 1;
    }
    for (parent_name, children) in TEMPLATE_CHILDREN_VI {
        let parent_id = out
            .iter()
            .find(|t| t.parent_id.is_none() && t.name == *parent_name)
            .map(|t| t.id);
        for (name, kws) in *children {
            out.push(TopicDef {
                id: next,
                name: (*name).to_string(),
                parent_id,
                keywords: kws.iter().map(|k| (*k).to_string()).collect(),
            });
            next += 1;
        }
    }
    out
}

fn id_of(name: &str) -> i64 {
    all_topics().iter().find(|t| t.name == name).unwrap().id
}

fn facts(title: &str, subject: &str, folder: &str, author: &str) -> Facts {
    let opt = |s: &str| (!s.is_empty()).then(|| s.to_string());
    Facts {
        title: opt(title),
        subject: opt(subject),
        folder: opt(folder),
        author: opt(author),
        is_scan: false,
        semantic: vec![],
    }
}

fn run(f: &Facts) -> Suggestion {
    suggest(f, &topics(), &[], &Thresholds::default())
}

#[test]
fn embedded_subject_is_a_strong_signal_with_a_reason() {
    let s = run(&facts("Some Book", "Programming", "", ""));
    assert_eq!(s.topic_id, Some(id_of("Công nghệ thông tin - Lập trình")));
    assert!((s.confidence - W_SUBJECT).abs() < 1e-9);
    assert_eq!(s.level, Level::High);
    assert_eq!(s.reasons.len(), 1);
    assert_eq!(s.reasons[0].signal, "subject");
    assert!(s.reasons[0].text.contains("programming"));
}

#[test]
fn vietnamese_diacritics_and_case_do_not_matter() {
    let s = run(&facts("GIẢI TÍCH TOÁN HỌC cho sinh viên", "", "", ""));
    assert_eq!(s.topic_id, Some(id_of("Khoa học - Toán học")));
    assert_eq!(s.level, Level::Medium, "tiêu đề một mình: 0,65");
    let t = run(&facts("giai tich toan hoc", "", "", ""));
    assert_eq!(t.topic_id, s.topic_id);
}

#[test]
fn signals_combine_as_noisy_or_and_list_every_contributor() {
    let s = run(&facts("Lập trình Python cơ bản", "programming", "Lập trình", ""));
    let expected = 1.0 - (1.0 - W_SUBJECT) * (1.0 - W_TITLE) * (1.0 - W_FOLDER);
    assert!((s.confidence - expected).abs() < 1e-9, "{}", s.confidence);
    let signals: Vec<&str> = s.reasons.iter().map(|r| r.signal).collect();
    assert_eq!(signals, ["subject", "title", "folder"]);
    assert_eq!(s.level, Level::High);
}

#[test]
fn folder_hint_alone_is_medium_and_the_best_topic_wins_conflicts() {
    let s = run(&facts("", "", "Kinh tế - Quản trị", ""));
    assert_eq!(
        (s.topic_id, s.level),
        (Some(id_of("Kinh tế - Quản trị")), Level::Medium)
    );
    // a title about programming outweighs a weaker folder guess for another topic
    let c = run(&facts("Lập trình Rust", "", "Văn học", ""));
    assert_eq!(c.topic_id, Some(id_of("Công nghệ thông tin - Lập trình")));
}

#[test]
fn no_signal_means_no_topic_and_the_review_queue() {
    let s = run(&facts("Zzz Qqq", "", "Misc", "Someone"));
    assert_eq!((s.topic_id, s.confidence, s.level), (None, 0.0, Level::Low));
    assert!(s.reasons.is_empty());
}

#[test]
fn scan_without_signals_is_low_and_flagged() {
    let mut f = facts("", "", "", "");
    f.is_scan = true;
    let s = run(&f);
    assert_eq!((s.level, s.is_scan, s.topic_id), (Level::Low, true, None));
}

#[test]
fn thresholds_decide_the_level() {
    let f = facts("Lập trình Rust", "", "", ""); // 0.65
    let strict = Thresholds { high: 0.9, low: 0.7 };
    let loose = Thresholds { high: 0.6, low: 0.3 };
    assert_eq!(suggest(&f, &topics(), &[], &strict).level, Level::Low);
    assert_eq!(suggest(&f, &topics(), &[], &loose).level, Level::High);
    assert_eq!(level_for(0.8, &Thresholds::default()), Level::High);
    assert_eq!(level_for(0.5, &Thresholds::default()), Level::Medium);
    assert_eq!(level_for(0.4999, &Thresholds::default()), Level::Low);
}

#[test]
fn learned_rules_match_author_and_folder_after_folding() {
    let rules = vec![
        Rule {
            kind: RuleKind::Author,
            pattern: rule_key("Nguyễn Văn Bình"),
            topic_id: id_of("Văn học"),
        },
        Rule {
            kind: RuleKind::Folder,
            pattern: rule_key("Sách Cũ"),
            topic_id: id_of("Lịch sử - Địa lý"),
        },
    ];
    let t = Thresholds::default();
    let a = suggest(&facts("Mắt biếc", "", "", "NGUYEN VAN BINH"), &topics(), &rules, &t);
    assert_eq!((a.topic_id, a.level), (Some(id_of("Văn học")), Level::High));
    assert!((a.confidence - W_RULE_AUTHOR).abs() < 1e-9);
    assert_eq!(a.reasons[0].signal, "rule_author");
    assert!(a.reasons[0].text.contains("Văn học"));
    let f = suggest(&facts("x", "", "sach cu", ""), &topics(), &rules, &t);
    assert_eq!(
        (f.topic_id, f.reasons[0].signal),
        (Some(id_of("Lịch sử - Địa lý")), "rule_folder")
    );
    // an empty author never matches a rule
    let none = suggest(&facts("x", "", "", ""), &topics(), &rules, &t);
    assert_eq!(none.topic_id, None);
}

#[test]
fn a_rule_beats_a_conflicting_keyword_and_keywords_need_whole_words() {
    let rules = vec![Rule {
        kind: RuleKind::Author,
        pattern: rule_key("Robert Martin"),
        topic_id: id_of("Văn học"),
    }];
    let s = suggest(
        &facts("Clean Code", "programming", "", "Robert Martin"),
        &topics(),
        &rules,
        &Thresholds::default(),
    );
    // rule 0.95 beats subject+title for another topic: 1 - 0.15 * 0.35 = 0.9475
    assert_eq!(s.topic_id, Some(id_of("Văn học")));
    // "java" must not match inside "javanese"
    let j = run(&facts("javanese gamelan", "", "", ""));
    assert_eq!(j.topic_id, None);
}

#[test]
fn ties_go_to_the_lower_topic_id() {
    let tps = vec![
        TopicDef {
            id: 5,
            name: "B".into(),
            parent_id: None,
            keywords: vec!["alpha".into()],
        },
        TopicDef {
            id: 2,
            name: "A".into(),
            parent_id: None,
            keywords: vec!["alpha".into()],
        },
    ];
    let s = suggest(&facts("alpha", "", "", ""), &tps, &[], &Thresholds::default());
    assert_eq!(s.topic_id, Some(2));
}

#[test]
fn templates_have_unique_names_and_keywords() {
    assert_eq!(TEMPLATE_VI.len(), 23);
    assert_eq!(FICTION_GROUP_NAME, "Thể loại truyện");
    assert_eq!(TEMPLATE_FICTION_VI.len(), 28);
    let fold = |s: &str| s.nfc().collect::<String>().to_lowercase();
    let mut names = std::collections::HashSet::new();
    for (i, (name, kws)) in TEMPLATE_VI.iter().enumerate() {
        assert!(names.insert(fold(name)), "trùng tên chủ đề: {name}");
        if i + 1 == TEMPLATE_VI.len() {
            assert_eq!(*name, "Khác");
            assert!(kws.is_empty());
        } else {
            assert!(!kws.is_empty(), "thiếu từ khóa cho {name}");
            assert!(kws.iter().all(|k| !fold_tokens(k).is_empty()), "từ khóa rỗng ở {name}");
        }
    }
    let mut genres = std::collections::HashSet::new();
    for (name, kws) in TEMPLATE_FICTION_VI {
        assert!(genres.insert(fold(name)), "trùng thể loại: {name}");
        assert!(!kws.is_empty(), "thiếu từ khóa cho {name}");
        assert!(kws.iter().all(|k| !fold_tokens(k).is_empty()), "từ khóa rỗng ở {name}");
    }
    for wanted in [
        "Kiếm hiệp",
        "Tiên hiệp",
        "Huyền huyễn",
        "Khoa huyễn",
        "Ngôn tình",
        "Đam mỹ",
    ] {
        assert!(genres.contains(&fold(wanted)), "thiếu thể loại {wanted}");
    }
    let mut child_names = std::collections::HashSet::new();
    for (parent, children) in TEMPLATE_CHILDREN_VI {
        assert!(
            TEMPLATE_VI.iter().any(|(name, _)| name == parent),
            "chủ đề cha không có trong bộ mẫu: {parent}"
        );
        for (name, kws) in *children {
            assert!(child_names.insert(fold(name)), "trùng tên chủ đề con: {name}");
            assert!(!kws.is_empty(), "thiếu từ khóa cho chủ đề con {name}");
            assert!(
                kws.iter().all(|k| !fold_tokens(k).is_empty()),
                "từ khóa rỗng ở chủ đề con {name}"
            );
        }
    }
    assert_eq!(child_names.len(), template_child_count());
}

#[test]
fn author_and_child_topics_are_recognized() {
    let t = Thresholds::default();
    let stine = suggest(
        &facts(
            "[Những chuyện kì bí] Chúng từ phương Đông tới",
            "Thieu nhi",
            "Những Chuyện Kỳ Bí",
            "R. L. Stine",
        ),
        &all_topics(),
        &[],
        &t,
    );
    assert_eq!(stine.topic_id, Some(id_of("Linh dị - Kinh dị")), "{stine:?}");
    assert_eq!(stine.level, Level::High);

    let insurance = suggest(
        &facts("Cẩm nang bảo hiểm nhân thọ", "", "Other", ""),
        &all_topics(),
        &[],
        &t,
    );
    assert_eq!(
        insurance.topic_id,
        Some(id_of("Tài chính - Ngân hàng - Bảo hiểm")),
        "{insurance:?}"
    );
    let stock = suggest(
        &facts("hop dong mo tk chung khoan vndirect", "", "Docs", ""),
        &all_topics(),
        &[],
        &t,
    );
    assert_eq!(stock.topic_id, Some(id_of("Đầu tư - Chứng khoán")), "{stock:?}");
}

#[test]
fn detective_series_stays_in_mystery_not_short_story_collection() {
    let t = Thresholds::default();
    let d = suggest(
        &facts(
            "Vết Tay Trên Trần",
            "Tập truyện ngắn",
            "Thám tử Kỳ Phát",
            "Phạm Cao Củng",
        ),
        &all_topics(),
        &[],
        &t,
    );
    assert_eq!(d.topic_id, Some(id_of("Trinh thám")), "{d:?}");
    let lupin = suggest(
        &facts("Arsène Lupin đối địch Herlock Sholmes", "", "", "Maurice Leblanc"),
        &all_topics(),
        &[],
        &t,
    );
    assert_eq!(lupin.topic_id, Some(id_of("Trinh thám")), "{lupin:?}");
    let tan = suggest(
        &facts("Người Giải Mã Tử Thi", "", "Pháp y Tần Minh", "Tần Minh"),
        &all_topics(),
        &[],
        &t,
    );
    assert_eq!(tan.topic_id, Some(id_of("Trinh thám")), "{tan:?}");
}

#[test]
fn a_generic_parent_subject_does_not_beat_a_child_title() {
    let t = Thresholds::default();
    let s = suggest(
        &facts("Lập trình Windows", "Khoa học", "Khoa học", ""),
        &all_topics(),
        &[],
        &t,
    );
    assert_eq!(s.topic_id, Some(id_of("Lập trình - Phần mềm")), "{s:?}");
    assert!(
        s.reasons.iter().any(|r| r.signal == "title") && !s.reasons.iter().any(|r| r.signal == "subject"),
        "subject cha chung không nên là lý do: {:?}",
        s.reasons
    );
}

#[test]
fn fiction_genres_match_and_general_history_is_not_stolen() {
    let t = Thresholds::default();
    let matches = suggest_matches(
        &facts("Tiên hiệp Huyền huyễn: Hành trình", "", "", ""),
        &all_topics(),
        &[],
        &t,
    );
    let ids: Vec<i64> = matches.iter().filter_map(|s| s.topic_id).collect();
    assert!(ids.contains(&id_of("Tiên hiệp")), "{ids:?}");
    assert!(ids.contains(&id_of("Huyền huyễn")), "{ids:?}");
    assert_eq!(ids[0], id_of("Tiên hiệp"), "cùng điểm thì id thấp hơn đứng trước");

    let history = suggest(&facts("Lịch sử Việt Nam", "", "", ""), &all_topics(), &[], &t);
    assert_eq!(history.topic_id, Some(id_of("Lịch sử Việt Nam")));
    let matches = suggest_matches(&facts("Lịch sử Việt Nam", "", "", ""), &all_topics(), &[], &t);
    assert!(!matches.iter().any(|m| m.topic_id == Some(id_of("Lịch sử"))));
}

#[test]
fn diacritics_distinguish_words_that_fold_alike_but_unaccented_text_still_matches() {
    // "thở" and "thọ" must not match the keyword "thơ" when the text carries diacritics.
    assert_eq!(run(&facts("Phương pháp thở", "", "", "")).topic_id, None);
    assert_eq!(run(&facts("Bí quyết kéo dài tuổi thọ", "", "", "")).topic_id, None);
    // "toàn" must not match "toán".
    let only_toan = suggest(
        &facts("Toàn cầu hóa", "", "", ""),
        &topics(),
        &[],
        &Thresholds::default(),
    );
    assert_ne!(only_toan.topic_id, Some(id_of("Khoa học - Toán học")));
    // "đang" must not match "đảng".
    let dang = suggest(
        &facts("Đang làm việc", "", "", ""),
        &topics(),
        &[],
        &Thresholds::default(),
    );
    assert_ne!(dang.topic_id, Some(id_of("Chính trị - Pháp lý - Triết học")));
    // An unaccented source is still accepted (common for file names typed without marks).
    let unaccented = suggest(
        &facts("tuyen tap thi ca", "", "", ""),
        &topics(),
        &[],
        &Thresholds::default(),
    );
    assert_eq!(unaccented.topic_id, Some(id_of("Văn học")));
    let tuoi_tho = suggest(
        &facts("Cho tôi xin một vé đi tuổi thơ", "", "", ""),
        &all_topics(),
        &[],
        &Thresholds::default(),
    );
    assert_ne!(tuoi_tho.topic_id, Some(id_of("Thơ - Thi ca")));
    assert_eq!(
        run(&facts("giai tich toan hoc", "", "", "")).topic_id,
        Some(id_of("Khoa học - Toán học"))
    );
}

#[test]
fn valid_tone_placement_variants_still_match() {
    let t = Thresholds::default();
    let hoa = suggest(&facts("Hoá học cơ bản", "", "", ""), &topics(), &[], &t);
    assert_eq!(hoa.topic_id, Some(id_of("Khoa học - Toán học")), "{hoa:?}");
    let khoe = suggest(&facts("Sức khoẻ cộng đồng", "", "", ""), &topics(), &[], &t);
    assert_eq!(khoe.topic_id, Some(id_of("Y học - Sức khỏe")), "{khoe:?}");
    let thuy = suggest(&facts("Thuỷ sản Việt Nam", "", "", ""), &topics(), &[], &t);
    assert_eq!(
        thuy.topic_id,
        Some(id_of("Nông nghiệp - Làm vườn - Thú nuôi")),
        "{thuy:?}"
    );
}

#[test]
fn a_longer_keyword_phrase_beats_a_general_topic() {
    let t = Thresholds::default();
    let sf = suggest(
        &facts("Khoa học viễn tưởng: Hành trình", "", "", ""),
        &all_topics(),
        &[],
        &t,
    );
    assert_eq!(sf.topic_id, Some(id_of("Khoa huyễn")), "{sf:?}");
    let children = suggest(&facts("Văn học thiếu nhi", "", "", ""), &all_topics(), &[], &t);
    assert_eq!(children.topic_id, Some(id_of("Truyện thiếu nhi")), "{children:?}");
    let comic = suggest(&facts("Truyện tranh Conan", "", "", ""), &all_topics(), &[], &t);
    assert_eq!(comic.topic_id, Some(id_of("Truyện tranh - Comic")), "{comic:?}");
    let fairy = suggest(&facts("Truyện cổ tích Việt Nam", "", "", ""), &all_topics(), &[], &t);
    assert_eq!(fairy.topic_id, Some(id_of("Truyện cổ tích - Ngụ ngôn")), "{fairy:?}");
}

#[test]
fn effective_title_uses_the_file_name_when_the_title_is_missing_or_a_placeholder() {
    assert_eq!(
        effective_title(Some("Tài liệu không có tiêu đề"), r"D:\Sach\200+ lời nhắc chatGPT.epub").as_deref(),
        Some("200+ lời nhắc chatGPT")
    );
    assert_eq!(
        effective_title(Some("  "), r"D:\Sach\Deep Learning cơ bản.pdf").as_deref(),
        Some("Deep Learning cơ bản")
    );
    assert_eq!(
        effective_title(None, r"D:\Sach\untitled.epub").as_deref(),
        Some("untitled")
    );
    assert_eq!(
        effective_title(Some("Mắt biếc"), r"D:\Sach\mat-biec.pdf").as_deref(),
        Some("Mắt biếc")
    );
    let nfd: String = "Tài liệu không có tiêu đề".nfd().collect();
    assert_eq!(
        effective_title(Some(&nfd), r"D:\Sach\that.epub").as_deref(),
        Some("that")
    );
    assert_eq!(
        effective_title(Some("Untitled Document"), r"D:\Sach\doc.epub").as_deref(),
        Some("doc")
    );
    assert_eq!(
        effective_title(Some("Tài liệu chưa có tiêu đề"), r"D:\Sach\new.epub").as_deref(),
        Some("new")
    );
}

#[test]
fn semantic_candidate_needs_a_clear_margin_and_is_never_high_alone() {
    let sem = |id, sim| Semantic {
        topic_id: id,
        similarity: sim,
        examples: 10,
    };
    // Clearly ahead: kept.
    let kept = choose_semantic(vec![sem(2, 0.45), sem(1, 0.30)], 5);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].topic_id, 2);
    // Two close topics are ambiguous: no semantic suggestion.
    assert!(choose_semantic(vec![sem(2, 0.45), sem(1, 0.42)], 5).is_empty());
    // Below the floor: nothing.
    assert!(choose_semantic(vec![sem(2, 0.10)], 5).is_empty());
    // Weak matches stay unclassified rather than showing a low-confidence wrong guess.
    assert!(choose_semantic(vec![sem(2, 0.30)], 5).is_empty());
    // A short title needs a much stronger match to be trusted.
    assert!(choose_semantic(vec![sem(2, 0.45)], 2).is_empty());
    assert_eq!(choose_semantic(vec![sem(2, 0.60)], 2).len(), 1);
    // Full semantic similarity alone is medium, never high.
    let t = Thresholds::default();
    let full = suggest(
        &Facts {
            title: Some("x".into()),
            semantic: vec![sem(1, SEM_FULL)],
            ..Default::default()
        },
        &topics(),
        &[],
        &t,
    );
    assert!((full.confidence - W_SEMANTIC_MAX).abs() < 1e-9);
    assert_eq!(full.level, Level::Medium);
}

/// The topic the engine would act on: its best guess at level high or medium, else none.
fn confident(title: &str, subject: &str, folder: &str, author: &str) -> Option<String> {
    let topics = all_topics();
    let s = suggest(
        &facts(title, subject, folder, author),
        &topics,
        &[],
        &Thresholds::default(),
    );
    (s.level != Level::Low)
        .then(|| s.topic_id.and_then(|id| topics.iter().find(|t| t.id == id)))
        .flatten()
        .map(|t| t.name.clone())
}

#[test]
fn d_and_d_with_stroke_are_different_letters() {
    assert_ne!(
        confident("Diện tướng và ẩn tướng", "", "", "").as_deref(),
        Some("Điện - Điện tử - Tự động hóa")
    );
}

#[test]
fn one_accented_word_does_not_match_an_unaccented_name() {
    // "Do Dang Khoa" is a person, not "đảng"; "Tra Loi" is "trả lời", not "trà"
    assert_ne!(
        confident("Cam Nang Mua Ban Nha", "", "", "Do Dang Khoa").as_deref(),
        Some("Chính trị - Tư tưởng")
    );
    assert_ne!(
        confident("Tap 1", "", "Hay Tra Loi Em Tai Sao", "").as_deref(),
        Some("Đồ uống - Pha chế")
    );
}

#[test]
fn one_broad_word_alone_is_only_a_weak_hint() {
    for title in [
        "Setup environment to support migration",
        "Chip War",
        "horrible science con trung gom ghiec",
    ] {
        assert_eq!(confident(title, "", "", ""), None, "{title}");
    }
    assert_eq!(confident("Chong SPAM voi Postfix", "Khoa học", "", ""), None);
}

#[test]
fn a_placeholder_title_left_by_an_office_program_gives_way_to_the_file_name() {
    for junk in [
        "PowerPoint Presentation",
        "Microsoft Word - ban nhap.doc",
        "de_tre_em.doc",
        "Presentation1",
    ] {
        assert_eq!(
            effective_title(Some(junk), r"D:\lib\28 ngay long biet on.pdf").as_deref(),
            Some("28 ngay long biet on"),
            "{junk}"
        );
    }
}

#[test]
fn a_familiar_phrase_lets_an_unaccented_name_reach_a_one_syllable_keyword() {
    assert_eq!(confident("Toan cao cap A1", "", "", "").as_deref(), Some("Toán học"));
    assert_ne!(
        confident("Toan tap ve cuoc doi", "", "", "").as_deref(),
        Some("Khoa học - Toán học")
    );
}
