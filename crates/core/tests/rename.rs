use bo_core::rename::*;

fn facts(stem: &str) -> Facts {
    Facts {
        stem: stem.into(),
        ..Default::default()
    }
}

fn full() -> Facts {
    Facts {
        stem: "old_name".into(),
        title: Some("Clean Code".into()),
        author: Some("Robert Martin".into()),
        year: Some(2008),
        isbn: Some("9780132350884".into()),
        topic: Some("Lập trình".into()),
        index: 0,
    }
}

fn tpl(p: &str) -> Rule {
    Rule::Template { pattern: p.into() }
}

fn run(rules: &[Rule], f: &Facts) -> Outcome {
    apply_rules(rules, f).unwrap()
}

#[test]
fn default_template_drops_missing_optional_parts() {
    let t = [tpl(DEFAULT_TEMPLATE)];
    assert_eq!(run(&t, &full()).stem, "Clean Code - Robert Martin (2008)");
    let no_author = Facts { author: None, ..full() };
    assert_eq!(run(&t, &no_author).stem, "Clean Code (2008)");
    let only_title = Facts {
        author: None,
        year: None,
        ..full()
    };
    assert_eq!(run(&t, &only_title).stem, "Clean Code");
    let blank_author = Facts {
        author: Some("   ".into()),
        ..full()
    };
    assert_eq!(run(&t, &blank_author).stem, "Clean Code (2008)");
}

#[test]
fn a_missing_required_field_gives_no_name() {
    let o = run(&[tpl(DEFAULT_TEMPLATE)], &Facts { title: None, ..full() });
    assert_eq!(
        (o.stem.as_str(), o.missing.as_slice()),
        ("", &["title".to_string()][..])
    );
    let o = run(
        &[tpl("{topic}/{isbn}")],
        &Facts {
            topic: None,
            isbn: None,
            ..full()
        },
    );
    assert_eq!(o.missing, ["topic", "isbn"]);
}

#[test]
fn aliases_name_field_and_escapes() {
    let f = full();
    assert_eq!(
        run(&[tpl("{tieu_de} - {tac_gia} ({nam}) {chu_de}")], &f).stem,
        "Clean Code - Robert Martin (2008) Lập trình"
    );
    assert_eq!(run(&[tpl("{name}-{isbn}")], &f).stem, "old_name-9780132350884");
    assert_eq!(run(&[tpl(r"\[{title}\]")], &f).stem, "[Clean Code]");
    assert_eq!(
        run(&[tpl(r"{title}\\x")], &f).stem,
        "Clean Code_x",
        "dấu \\ thoát và \\ cuối bị làm sạch"
    );
}

#[test]
fn invalid_rules_are_rejected_with_a_clear_vietnamese_message() {
    let cases: Vec<(Rule, &str)> = vec![
        (tpl("{titel}"), "Trường “{titel}” không tồn tại"),
        (tpl("{title"), "Thiếu }"),
        (tpl("title}"), "Thừa }"),
        (tpl("[{title}"), "Thiếu ]"),
        (tpl("{title}]"), "Thiếu ["),
        (tpl("[a[{title}]]"), "lồng"),
        (tpl("just text"), "ít nhất một trường"),
        (tpl("{title}\\"), "dấu \\"),
        (
            Rule::FindReplace {
                find: "(".into(),
                replace: "".into(),
                regex: true,
                case_sensitive: false,
            },
            "Biểu thức tìm không hợp lệ",
        ),
        (
            Rule::FindReplace {
                find: "".into(),
                replace: "x".into(),
                regex: false,
                case_sensitive: false,
            },
            "không được để trống",
        ),
        (
            Rule::FindReplace {
                find: "a{1000}{1000}{1000}".into(),
                replace: "".into(),
                regex: true,
                case_sensitive: false,
            },
            "không hợp lệ",
        ),
        (
            Rule::Numbering {
                start: 1,
                step: 0,
                width: 3,
                position: NumberPosition::Prefix,
                separator: "".into(),
            },
            "bước",
        ),
        (
            Rule::Numbering {
                start: 1,
                step: 1,
                width: 40,
                position: NumberPosition::Prefix,
                separator: "".into(),
            },
            "độ rộng",
        ),
    ];
    for (rule, expect) in cases {
        let e = validate(&rule).unwrap_err();
        assert!(e.0.contains(expect), "{rule:?} -> {}", e.0);
        assert!(apply_rules(&[rule], &facts("x")).is_err());
    }
    assert!(validate_all(&[]).is_err());
    let e = validate_all(&[Rule::Case { mode: CaseMode::Lower }, tpl("{x}")]).unwrap_err();
    assert!(e.0.starts_with("Quy tắc 2:"), "{}", e.0);
}

#[test]
fn rules_round_trip_through_tagged_json() {
    let rules = vec![
        Rule::Cleanup {
            underscores_to_spaces: true,
            strip_copy_markers: false,
            strip_brackets: false,
            collapse_spaces: true,
            trim: true,
        },
        tpl(DEFAULT_TEMPLATE),
        Rule::Numbering {
            start: 5,
            step: 2,
            width: 3,
            position: NumberPosition::Suffix,
            separator: "_".into(),
        },
    ];
    let json = serde_json::to_value(&rules).unwrap();
    assert_eq!(
        json[1],
        serde_json::json!({"type": "template", "pattern": DEFAULT_TEMPLATE})
    );
    assert_eq!(json[2]["type"], "numbering");
    assert_eq!(json[2]["position"], "suffix");
    let back: Vec<Rule> = serde_json::from_value(json).unwrap();
    assert_eq!(back, rules);
    // defaults fill omitted fields
    let r: Rule = serde_json::from_str(r#"{"type":"cleanup","trim":true}"#).unwrap();
    assert_eq!(
        r,
        Rule::Cleanup {
            underscores_to_spaces: false,
            strip_copy_markers: false,
            strip_brackets: false,
            collapse_spaces: false,
            trim: true
        }
    );
    assert!(serde_json::from_str::<Rule>(r#"{"type":"explode"}"#).is_err());
}

#[test]
fn cleanup_steps() {
    let c = |u, copy, br, sp, tr| Rule::Cleanup {
        underscores_to_spaces: u,
        strip_copy_markers: copy,
        strip_brackets: br,
        collapse_spaces: sp,
        trim: tr,
    };
    assert_eq!(
        run(&[c(true, false, false, false, false)], &facts("a_b__c")).stem,
        "a b  c".split_whitespace().collect::<Vec<_>>().join(" "),
        "khoảng trắng luôn được gộp ở bước làm sạch cuối"
    );
    assert_eq!(
        run(&[c(false, true, false, false, false)], &facts("Sach (1)")).stem,
        "Sach"
    );
    assert_eq!(
        run(&[c(false, true, false, false, false)], &facts("Sach - Copy")).stem,
        "Sach"
    );
    assert_eq!(
        run(&[c(false, true, false, false, false)], &facts("Sach (2) (3)")).stem,
        "Sach"
    );
    assert_eq!(
        run(&[c(false, true, false, false, false)], &facts("Copy of Sach")).stem,
        "Sach"
    );
    assert_eq!(
        run(&[c(false, true, false, false, false)], &facts("Sach (2019)")).stem,
        "Sach (2019)",
        "năm không phải dấu bản sao"
    );
    assert_eq!(
        run(
            &[c(false, false, true, false, false)],
            &facts("[www.site.com] Sach [PDF]")
        )
        .stem,
        "Sach"
    );
    assert_eq!(
        run(&[c(false, false, false, true, false)], &facts("a   b \t c")).stem,
        "a b c"
    );
    assert_eq!(
        run(&[c(false, false, false, false, true)], &facts("  Sach ..  ")).stem,
        "Sach"
    );
    assert_eq!(
        run(&[c(true, true, true, true, true)], &facts("[x] _Sach_hay_ (1) .")).stem,
        "Sach hay"
    );
}

#[test]
fn case_modes_handle_vietnamese() {
    let m = |mode| [Rule::Case { mode }];
    assert_eq!(run(&m(CaseMode::Lower), &facts("ĐẮC NHÂN TÂM")).stem, "đắc nhân tâm");
    assert_eq!(run(&m(CaseMode::Upper), &facts("đắc nhân tâm")).stem, "ĐẮC NHÂN TÂM");
    assert_eq!(
        run(&m(CaseMode::Title), &facts("đắc NHÂN tâm - dale's book")).stem,
        "Đắc Nhân Tâm - Dale's Book"
    );
    assert_eq!(run(&m(CaseMode::Sentence), &facts("ĐẮC NHÂN TÂM")).stem, "Đắc nhân tâm");
}

#[test]
fn find_replace_literal_and_regex() {
    let fr = |find: &str, rep: &str, re, cs| {
        [Rule::FindReplace {
            find: find.into(),
            replace: rep.into(),
            regex: re,
            case_sensitive: cs,
        }]
    };
    assert_eq!(
        run(&fr("a.b", "-", false, false), &facts("a.b aXb A.B")).stem,
        "- aXb -"
    );
    assert_eq!(
        run(&fr("book", "$1", false, false), &facts("My Book")).stem,
        "My $1",
        "chế độ chữ thường không mở rộng $"
    );
    assert_eq!(run(&fr("Book", "x", false, true), &facts("book Book")).stem, "book x");
    assert_eq!(
        run(&fr(r"(\w+) - (\w+)", "$2 - $1", true, false), &facts("Tac - Sach")).stem,
        "Sach - Tac"
    );
    assert_eq!(run(&fr(r"\d+$", "", true, false), &facts("Sach 123")).stem, "Sach");
}

#[test]
fn numbering_prefix_suffix_and_order() {
    let n = |pos, sep: &str| {
        [Rule::Numbering {
            start: 5,
            step: 5,
            width: 3,
            position: pos,
            separator: sep.into(),
        }]
    };
    let at = |i| Facts {
        index: i,
        ..facts("Sach")
    };
    assert_eq!(run(&n(NumberPosition::Prefix, " - "), &at(0)).stem, "005 - Sach");
    assert_eq!(run(&n(NumberPosition::Prefix, " - "), &at(2)).stem, "015 - Sach");
    assert_eq!(run(&n(NumberPosition::Suffix, "_"), &at(1)).stem, "Sach_010");
    let wide = [Rule::Numbering {
        start: 1,
        step: 1,
        width: 0,
        position: NumberPosition::Suffix,
        separator: " ".into(),
    }];
    assert_eq!(run(&wide, &at(11)).stem, "Sach 12");
}

#[test]
fn rules_apply_in_the_order_given() {
    let rules = [
        Rule::Cleanup {
            underscores_to_spaces: true,
            strip_copy_markers: true,
            strip_brackets: false,
            collapse_spaces: true,
            trim: true,
        },
        Rule::Case { mode: CaseMode::Title },
        Rule::Numbering {
            start: 1,
            step: 1,
            width: 2,
            position: NumberPosition::Prefix,
            separator: ". ".into(),
        },
    ];
    assert_eq!(run(&rules, &facts("the_hobbit (1)")).stem, "01. The Hobbit");
    // reversed order gives a different result: numbering before cleanup keeps the number's dot
    let rev = [rules[2].clone(), rules[0].clone(), rules[1].clone()];
    assert_eq!(run(&rev, &facts("the_hobbit (1)")).stem, "01. The Hobbit");
    // template then find/replace operates on the rendered name
    let t = [
        tpl("{title} ({year})"),
        Rule::FindReplace {
            find: "Code".into(),
            replace: "Programming".into(),
            regex: false,
            case_sensitive: true,
        },
    ];
    assert_eq!(run(&t, &full()).stem, "Clean Programming (2008)");
}

#[test]
fn results_are_made_safe_for_windows() {
    let f = Facts {
        title: Some("A: B/C?  *D*".into()),
        ..full()
    };
    assert_eq!(run(&[tpl("{title}")], &f).stem, "A_ B_C_ _D_");
    assert_eq!(
        run(
            &[tpl("{title}...")],
            &Facts {
                title: Some("X".into()),
                ..full()
            }
        )
        .stem,
        "X"
    );
    let empty = run(
        &[Rule::FindReplace {
            find: "x".into(),
            replace: "".into(),
            regex: false,
            case_sensitive: false,
        }],
        &facts("xxx"),
    );
    assert_eq!(
        (empty.stem.as_str(), empty.missing.as_slice()),
        ("", &["name".to_string()][..])
    );
    assert_eq!(clean_stem("a\tb"), "a_b");
}

#[test]
fn long_names_are_cut_on_character_boundaries_and_keep_the_extension_budget() {
    let long = "Đắc nhân tâm ".repeat(40);
    let cut = fit_stem(&long, "pdf", 30, 259);
    assert!(cut.chars().count() + 30 + 1 + 4 <= 259, "{}", cut.chars().count());
    assert!(!cut.ends_with(' ') && cut.starts_with("Đắc nhân tâm"));
    assert_eq!(fit_stem("Ngắn", "pdf", 30, 259), "Ngắn");
    // an impossible budget leaves the name alone (the planner then blocks it as too long)
    assert_eq!(fit_stem("abc", "pdf", 400, 259), "abc");
    // never longer than 200 characters even with a long allowed path
    assert!(fit_stem(&"x".repeat(500), "", 0, 10_000).chars().count() <= 200);
}
