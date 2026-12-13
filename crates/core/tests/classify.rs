use bo_core::classify::*;

fn topics() -> Vec<TopicDef> {
    TEMPLATE_VI
        .iter()
        .enumerate()
        .map(|(i, (name, kws))| TopicDef {
            id: i as i64 + 1,
            name: (*name).to_string(),
            keywords: kws.iter().map(|k| (*k).to_string()).collect(),
        })
        .collect()
}

fn id_of(name: &str) -> i64 {
    topics().iter().find(|t| t.name == name).unwrap().id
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
    assert_eq!(s.topic_id, Some(id_of("Lập trình")));
    assert!((s.confidence - W_SUBJECT).abs() < 1e-9);
    assert_eq!(s.level, Level::High);
    assert_eq!(s.reasons.len(), 1);
    assert_eq!(s.reasons[0].signal, "subject");
    assert!(s.reasons[0].text.contains("programming"));
}

#[test]
fn vietnamese_diacritics_and_case_do_not_matter() {
    let s = run(&facts("GIẢI TÍCH TOÁN HỌC cho sinh viên", "", "", ""));
    assert_eq!(s.topic_id, Some(id_of("Khoa học")));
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
    let s = run(&facts("", "", "Kinh tế", ""));
    assert_eq!((s.topic_id, s.level), (Some(id_of("Kinh tế")), Level::Medium));
    // a title about programming outweighs a weaker folder guess for another topic
    let c = run(&facts("Lập trình Rust", "", "Văn học", ""));
    assert_eq!(c.topic_id, Some(id_of("Lập trình")));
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
            pattern: rule_key("Nguyễn Nhật Ánh"),
            topic_id: id_of("Văn học"),
        },
        Rule {
            kind: RuleKind::Folder,
            pattern: rule_key("Sách Cũ"),
            topic_id: id_of("Lịch sử"),
        },
    ];
    let t = Thresholds::default();
    let a = suggest(&facts("Mắt biếc", "", "", "NGUYEN NHAT ANH"), &topics(), &rules, &t);
    assert_eq!((a.topic_id, a.level), (Some(id_of("Văn học")), Level::High));
    assert!((a.confidence - W_RULE_AUTHOR).abs() < 1e-9);
    assert_eq!(a.reasons[0].signal, "rule_author");
    assert!(a.reasons[0].text.contains("Văn học"));
    let f = suggest(&facts("x", "", "sach cu", ""), &topics(), &rules, &t);
    assert_eq!(
        (f.topic_id, f.reasons[0].signal),
        (Some(id_of("Lịch sử")), "rule_folder")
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
            keywords: vec!["alpha".into()],
        },
        TopicDef {
            id: 2,
            name: "A".into(),
            keywords: vec!["alpha".into()],
        },
    ];
    let s = suggest(&facts("alpha", "", "", ""), &tps, &[], &Thresholds::default());
    assert_eq!(s.topic_id, Some(2));
}
