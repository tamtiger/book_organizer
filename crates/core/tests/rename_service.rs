mod common;

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use bo_core::control::ScanControl;
use bo_core::rename::{CaseMode, DEFAULT_TEMPLATE, NumberPosition, Rule};
use bo_core::service::{AssignDto, RenameRequestDto, Service, SuggestionFilterDto};
use bo_core::testing::DirRecycler;
use common::*;

struct Env {
    _tmp: tempfile::TempDir,
    root: PathBuf,
    svc: Service,
}

fn env() -> Env {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("lib");
    fs::create_dir_all(&root).unwrap();
    let rec = DirRecycler::new(tmp.path().join("bin")).unwrap();
    let svc = bo_core::testing::with_test_extensions(Service::new(tmp.path().join("bo.db"), Arc::new(rec)));
    Env { _tmp: tmp, root, svc }
}

fn put(e: &Env, name: &str, data: &[u8]) {
    let p = e.root.join(name);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, data).unwrap();
}

fn scan(e: &Env) {
    e.svc
        .scan(std::slice::from_ref(&e.root), &[], &ScanControl::new(), &mut |_| {})
        .unwrap();
}

fn ids(e: &Env) -> Vec<(i64, String)> {
    let mut v: Vec<_> = e
        .svc
        .suggestions(&SuggestionFilterDto {
            limit: 500,
            ..Default::default()
        })
        .unwrap()
        .items
        .into_iter()
        .map(|i| (i.file_id, i.path))
        .collect();
    v.sort_by(|a, b| a.1.cmp(&b.1));
    v
}

fn id(e: &Env, name: &str) -> i64 {
    ids(e).into_iter().find(|(_, p)| p.ends_with(name)).unwrap().0
}

fn req(e: &Env, names: &[&str], rules: Vec<Rule>) -> RenameRequestDto {
    RenameRequestDto {
        file_ids: names.iter().map(|n| id(e, n)).collect(),
        rules,
        exclude_ids: vec![],
    }
}

fn tpl() -> Vec<Rule> {
    vec![Rule::Template {
        pattern: DEFAULT_TEMPLATE.into(),
    }]
}

#[test]
fn template_uses_embedded_metadata_and_reports_status_per_file() {
    let e = env();
    put(
        &e,
        "a.epub",
        &epub_dated("Clean Code", "Robert Martin", "x", "2008-08-01"),
    );
    put(&e, "plain.bin", b"no metadata at all");
    put(
        &e,
        "Already Named - Au.epub",
        &epub_full("Already Named", "Au", "z", "", ""),
    );
    scan(&e);
    let plan = e
        .svc
        .rename_preview(&req(&e, &["a.epub", "plain.bin", "Already Named - Au.epub"], tpl()))
        .unwrap();
    let by = |n: &str| plan.rows.iter().find(|r| r.old_name == n).unwrap();
    assert_eq!(
        (by("a.epub").status.as_str(), by("a.epub").new_name.as_str()),
        ("changed", "Clean Code - Robert Martin (2008).epub")
    );
    assert_eq!(by("Already Named - Au.epub").status, "unchanged");
    assert_eq!(by("Already Named - Au.epub").new_name, "Already Named - Au.epub");
    // a file with no embedded data still gets a title from its file name
    assert_eq!(by("plain.bin").status, "unchanged");
    assert_eq!(
        (
            plan.changed_count,
            plan.unchanged_count,
            plan.missing_count,
            plan.blocked_count
        ),
        (1, 2, 0, 0)
    );
    // a required field nobody has is reported per file
    let isbn = e
        .svc
        .rename_preview(&req(
            &e,
            &["plain.bin"],
            vec![Rule::Template {
                pattern: "{isbn}".into(),
            }],
        ))
        .unwrap();
    assert_eq!(
        (isbn.rows[0].status.as_str(), isbn.rows[0].reason.as_deref()),
        ("missing_data", Some("isbn"))
    );
    assert_eq!(isbn.missing_count, 1);
    // previewing touches nothing
    assert!(e.root.join("a.epub").exists());
}

#[test]
fn topic_name_and_numbering_follow_the_selection_in_path_order() {
    let e = env();
    for n in ["b.pdf", "a.pdf", "c.pdf"] {
        put(&e, n, n.as_bytes());
    }
    scan(&e);
    let t = e
        .svc
        .apply_template()
        .unwrap()
        .topics
        .into_iter()
        .find(|t| t.name == "Kinh tế - Quản trị")
        .unwrap();
    e.svc
        .assign(&AssignDto {
            file_ids: vec![id(&e, "a.pdf")],
            topic_id: Some(t.id),
            remember: None,
        })
        .unwrap();
    let rules = vec![
        Rule::Template {
            pattern: "{topic}[ - {name}]".into(),
        },
        Rule::Numbering {
            start: 1,
            step: 1,
            width: 2,
            position: NumberPosition::Prefix,
            separator: " ".into(),
        },
    ];
    let plan = e
        .svc
        .rename_preview(&req(&e, &["c.pdf", "a.pdf", "b.pdf"], rules.clone()))
        .unwrap();
    // b and c have no topic: required {topic} missing; only a is renamed, numbering by path order (a first)
    let a = plan.rows.iter().find(|r| r.old_name == "a.pdf").unwrap();
    assert_eq!(a.new_name, "01 Kinh tế - Quản trị - a.pdf");
    assert_eq!(plan.missing_count, 2);
    let only_num = vec![Rule::Numbering {
        start: 1,
        step: 1,
        width: 2,
        position: NumberPosition::Prefix,
        separator: " ".into(),
    }];
    let p2 = e
        .svc
        .rename_preview(&req(&e, &["c.pdf", "a.pdf", "b.pdf"], only_num))
        .unwrap();
    let names: Vec<(String, String)> = p2
        .rows
        .iter()
        .map(|r| (r.old_name.clone(), r.new_name.clone()))
        .collect();
    assert_eq!(
        names,
        [
            ("a.pdf".into(), "01 a.pdf".into()),
            ("b.pdf".into(), "02 b.pdf".into()),
            ("c.pdf".into(), "03 c.pdf".into())
        ]
    );
}

#[test]
fn clashes_get_suffixes_and_existing_files_are_respected() {
    let e = env();
    put(&e, "one.txt", b"1");
    put(&e, "two.txt", b"2");
    put(&e, "Same.txt", b"existing");
    scan(&e);
    let rules = vec![
        Rule::FindReplace {
            find: "one".into(),
            replace: "Same".into(),
            regex: false,
            case_sensitive: true,
        },
        Rule::FindReplace {
            find: "two".into(),
            replace: "Same".into(),
            regex: false,
            case_sensitive: true,
        },
    ];
    let plan = e.svc.rename_preview(&req(&e, &["one.txt", "two.txt"], rules)).unwrap();
    assert_eq!(plan.changed_count, 2);
    assert_eq!(plan.suffixed_count, 2);
    let names: Vec<&str> = plan.rows.iter().map(|r| r.new_name.as_str()).collect();
    assert_eq!(names, ["Same (2).txt", "Same (3).txt"]);
    assert!(plan.rows.iter().all(|r| r.suffixed));
}

#[test]
fn bad_rules_and_missing_files_are_handled() {
    let e = env();
    put(&e, "a.txt", b"1");
    scan(&e);
    let bad = req(
        &e,
        &["a.txt"],
        vec![Rule::Template {
            pattern: "{nope}".into(),
        }],
    );
    let err = e.svc.rename_preview(&bad).unwrap_err();
    assert_eq!(err.code, "bad_rule");
    assert!(err.message.contains("Quy tắc 1") && err.message.contains("không tồn tại"));
    assert_eq!(
        e.svc.rename_preview(&req(&e, &["a.txt"], vec![])).unwrap_err().code,
        "bad_rule"
    );
    let ghost = RenameRequestDto {
        file_ids: vec![999_999, id(&e, "a.txt"), id(&e, "a.txt")],
        rules: vec![Rule::Case { mode: CaseMode::Upper }],
        exclude_ids: vec![],
    };
    let plan = e.svc.rename_preview(&ghost).unwrap();
    assert_eq!(plan.rows.len(), 1, "id lạ bị bỏ qua, id lặp chỉ tính một lần");
    assert_eq!(plan.rows[0].new_name, "A.txt");
}

#[test]
fn too_long_results_are_cut_to_fit_and_extension_survives() {
    let e = env();
    put(&e, "a.pdf", b"x");
    scan(&e);
    let rules = vec![Rule::FindReplace {
        find: "a".into(),
        replace: "x".repeat(400),
        regex: false,
        case_sensitive: true,
    }];
    let plan = e.svc.rename_preview(&req(&e, &["a.pdf"], rules)).unwrap();
    let r = &plan.rows[0];
    assert!(
        r.new_name.ends_with(".pdf") && r.new_name.chars().count() <= 205,
        "{}",
        r.new_name.len()
    );
    assert_eq!(r.status, "changed");
}

#[test]
fn rulesets_are_saved_replaced_listed_and_deleted() {
    let e = env();
    assert!(e.svc.rulesets().unwrap().is_empty());
    let a = e.svc.save_ruleset("  Chuẩn  ", &tpl()).unwrap();
    assert_eq!(a.name, "Chuẩn");
    let again = e
        .svc
        .save_ruleset("chuẩn", &[Rule::Case { mode: CaseMode::Lower }])
        .unwrap();
    assert_eq!(again.id, a.id, "cùng tên không phân biệt hoa thường thì cập nhật");
    e.svc.save_ruleset("Bộ khác", &tpl()).unwrap();
    let all = e.svc.rulesets().unwrap();
    assert_eq!(all.len(), 2);
    assert_eq!(
        all.iter().find(|r| r.id == a.id).unwrap().rules,
        vec![Rule::Case { mode: CaseMode::Lower }]
    );
    assert_eq!(e.svc.save_ruleset("  ", &tpl()).unwrap_err().code, "bad_ruleset_name");
    assert_eq!(
        e.svc.save_ruleset(&"x".repeat(81), &tpl()).unwrap_err().code,
        "bad_ruleset_name"
    );
    assert_eq!(
        e.svc
            .save_ruleset("Hỏng", &[Rule::Template { pattern: "{x}".into() }])
            .unwrap_err()
            .code,
        "bad_rule"
    );
    assert_eq!(e.svc.rulesets().unwrap().len(), 2, "bộ hỏng không được lưu");
    e.svc.delete_ruleset(a.id).unwrap();
    assert_eq!(e.svc.delete_ruleset(a.id).unwrap_err().code, "unknown_ruleset");
    assert_eq!(e.svc.rulesets().unwrap().len(), 1);
}

#[test]
fn rename_dtos_have_stable_json() {
    use bo_core::service::{RenamePlanDto, RenameRowDto, RulesetDto};
    let row = RenameRowDto {
        file_id: 1,
        path: "C:\\a.pdf".into(),
        old_name: "a.pdf".into(),
        new_name: "b.pdf".into(),
        status: "changed".into(),
        reason: None,
        suffixed: true,
        truncated: false,
        doubt: None,
    };
    let plan = RenamePlanDto {
        rows: vec![row],
        changed_count: 1,
        unchanged_count: 0,
        missing_count: 0,
        blocked_count: 0,
        suffixed_count: 1,
    };
    assert_eq!(
        serde_json::to_value(&plan).unwrap(),
        serde_json::json!({"rows": [{"fileId": 1, "path": "C:\\a.pdf", "oldName": "a.pdf", "newName": "b.pdf", "status": "changed", "reason": null, "suffixed": true, "truncated": false, "doubt": null}],
            "changedCount": 1, "unchangedCount": 0, "missingCount": 0, "blockedCount": 0, "suffixedCount": 1})
    );
    let rs = RulesetDto {
        id: 2,
        name: "N".into(),
        rules: vec![Rule::Case { mode: CaseMode::Title }],
    };
    assert_eq!(
        serde_json::to_value(&rs).unwrap(),
        serde_json::json!({"id": 2, "name": "N", "rules": [{"type": "case", "mode": "title"}]})
    );
    let r: RenameRequestDto =
        serde_json::from_str(r#"{"fileIds":[1],"rules":[{"type":"template","pattern":"{title}"}]}"#).unwrap();
    assert_eq!(r.file_ids, [1]);
}

#[test]
fn names_taken_from_junk_or_unrelated_titles_are_marked_doubtful() {
    let e = env();
    let cases: [(&str, &str, Option<&str>); 7] = [
        (
            "ds ao SM 2025.epub",
            "New Microsoft Excel Worksheet.xlsx",
            Some("junk_title"),
        ),
        ("bao cao quy.epub", "Microsoft Word - ban nhap.doc", Some("junk_title")),
        ("Khat Khao Hoc May.epub", "book_vn.md - Grip", Some("unrelated")),
        (
            "Luat kinh doanh bat dong san nha o sua doi.epub",
            "Bản sao của Chúc mừng Tân Luật sư!",
            Some("junk_title"),
        ),
        // what the file is called already, with its accents and author
        ("clean code.epub", "Clean Code", None),
        // a name that says nothing has nothing to lose
        ("img-180708103737.epub", "Đắc Nhân Tâm", None),
        // one squashed word that the new name spells out
        ("DKTheMedicine.epub", "The Medicine Book", None),
    ];
    for (i, (file, title, _)) in cases.iter().enumerate() {
        put(&e, file, &epub_full(title, "Au", &format!("id{i}"), "", ""));
    }
    scan(&e);
    let names: Vec<&str> = cases.iter().map(|c| c.0).collect();
    let plan = e.svc.rename_preview(&req(&e, &names, tpl())).unwrap();
    for (file, title, doubt) in cases {
        let row = plan.rows.iter().find(|r| r.old_name == file).unwrap();
        assert_eq!(row.doubt.as_deref(), doubt, "{file} <- {title}");
    }
}

#[test]
fn a_rule_the_user_typed_is_never_doubted() {
    let e = env();
    put(&e, "Khat Khao Hoc May.bin", b"x");
    scan(&e);
    let rules = vec![Rule::FindReplace {
        find: "Khat Khao Hoc May".into(),
        replace: "Zzz".into(),
        regex: false,
        case_sensitive: false,
    }];
    let plan = e
        .svc
        .rename_preview(&req(&e, &["Khat Khao Hoc May.bin"], rules))
        .unwrap();
    assert_eq!(plan.rows[0].doubt, None);
}

#[test]
fn undoing_a_swap_reports_files_not_temporary_steps() {
    let e = env();
    put(&e, "A.epub", &epub_full("B", "", "1", "", ""));
    put(&e, "B.epub", &epub_full("A", "", "2", "", ""));
    scan(&e);
    let r = e
        .svc
        .apply_rename(
            &req(
                &e,
                &["A.epub", "B.epub"],
                vec![Rule::Template {
                    pattern: "{title}".into(),
                }],
            ),
            &ScanControl::new(),
        )
        .unwrap();
    assert_eq!(r.done, 2);
    let u = e.svc.undo(r.batch_id).unwrap();
    assert_eq!(u.restored, 2);
}
