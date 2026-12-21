mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use bo_core::control::ScanControl;
use bo_core::service::{AssignDto, MoveItemDto, MoveToDto, Service, SuggestionFilterDto};
use bo_core::testing::DirRecycler;

struct Env {
    tmp: tempfile::TempDir,
    root: PathBuf,
    dest: PathBuf,
    svc: Service,
}

fn env() -> Env {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("lib");
    let dest = tmp.path().join("Organized");
    fs::create_dir_all(&root).unwrap();
    let rec = DirRecycler::new(tmp.path().join("bin")).unwrap();
    let svc = Service::new(tmp.path().join("bo.db"), Arc::new(rec));
    svc.apply_template().unwrap();
    Env { tmp, root, dest, svc }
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

fn topic(e: &Env, name: &str) -> i64 {
    e.svc.topics().unwrap().into_iter().find(|t| t.name == name).unwrap().id
}

fn fid(e: &Env, name: &str) -> i64 {
    e.svc
        .suggestions(&SuggestionFilterDto {
            limit: 500,
            ..Default::default()
        })
        .unwrap()
        .items
        .into_iter()
        .find(|i| i.path.ends_with(name))
        .unwrap()
        .file_id
}

fn d(e: &Env) -> String {
    e.dest.to_string_lossy().into_owned()
}

#[test]
fn preview_then_apply_moves_into_topic_folders_and_undo_restores() {
    let e = env();
    put(&e, "x/Clean Code.pdf", b"clean");
    put(&e, "y/Novel.pdf", b"novel");
    scan(&e);
    let sub = e
        .svc
        .add_topic(
            "Rust / hệ thống",
            Some(topic(&e, "Công nghệ thông tin - Lập trình")),
            &[],
        )
        .unwrap();
    let items = vec![
        MoveItemDto {
            file_id: fid(&e, "Clean Code.pdf"),
            topic_id: sub.id,
        },
        MoveItemDto {
            file_id: fid(&e, "Novel.pdf"),
            topic_id: topic(&e, "Văn học"),
        },
    ];
    let plan = e.svc.preview_move(&d(&e), &items).unwrap();
    assert_eq!(
        (
            plan.planned_count,
            plan.blocked_count,
            plan.renamed_count,
            plan.total_bytes
        ),
        (2, 0, 0, 10)
    );
    assert!(
        plan.ops[0]
            .to
            .ends_with("Organized\\Công nghệ thông tin - Lập trình\\Rust _ hệ thống\\Clean Code.pdf"),
        "{}",
        plan.ops[0].to
    );
    assert!(plan.ops[1].to.ends_with("Organized\\Văn học\\Novel.pdf"));
    assert!(
        e.root.join("x/Clean Code.pdf").exists(),
        "xem trước không đụng tới file"
    );
    assert!(!e.dest.exists());

    let r = e.svc.apply_move(&d(&e), &items, &ScanControl::new()).unwrap();
    assert_eq!((r.done, r.failed, r.skipped, r.blocked), (2, 0, 0, 0));
    assert!(!e.root.join("x/Clean Code.pdf").exists());
    assert_eq!(fs::read(e.dest.join("Văn học/Novel.pdf")).unwrap(), b"novel");

    let h = e.svc.history().unwrap();
    assert_eq!((h.batches[0].kind.as_str(), h.batches[0].counts["done"]), ("move", 2));
    // the library now lists the files at their new place (assignments follow the file)
    let page = e
        .svc
        .suggestions(&SuggestionFilterDto {
            limit: 500,
            ..Default::default()
        })
        .unwrap();
    assert!(
        page.items
            .iter()
            .any(|i| i.path.ends_with("Organized\\Văn học\\Novel.pdf"))
    );

    let u = e.svc.undo(r.batch_id).unwrap();
    assert_eq!((u.restored, u.skipped), (2, 0));
    assert_eq!(fs::read(e.root.join("y/Novel.pdf")).unwrap(), b"novel");
    assert!(!e.dest.join("Văn học/Novel.pdf").exists());
    assert_eq!(e.svc.history().unwrap().batches[0].status, "undone");
}

#[test]
fn name_clashes_get_suffixes_and_are_reported_in_the_preview() {
    let e = env();
    put(&e, "a/Same.pdf", b"first");
    put(&e, "b/Same.pdf", b"second");
    scan(&e);
    let t = topic(&e, "Khác");
    let items: Vec<_> = ["a", "b"]
        .iter()
        .map(|dir| {
            let name = format!("{dir}\\Same.pdf");
            let id = e
                .svc
                .suggestions(&SuggestionFilterDto {
                    limit: 500,
                    ..Default::default()
                })
                .unwrap()
                .items
                .into_iter()
                .find(|i| i.path.ends_with(&name))
                .unwrap()
                .file_id;
            MoveItemDto {
                file_id: id,
                topic_id: t,
            }
        })
        .collect();
    let plan = e.svc.preview_move(&d(&e), &items).unwrap();
    assert_eq!((plan.planned_count, plan.renamed_count), (2, 1));
    assert!(plan.ops[1].renamed && plan.ops[1].to.ends_with("Same (2).pdf"));
    let r = e.svc.apply_move(&d(&e), &items, &ScanControl::new()).unwrap();
    assert_eq!(r.done, 2);
    assert_eq!(fs::read(e.dest.join("Khác/Same.pdf")).unwrap(), b"first");
    assert_eq!(fs::read(e.dest.join("Khác/Same (2).pdf")).unwrap(), b"second");
}

#[test]
fn invalid_input_is_rejected_with_stable_codes() {
    let e = env();
    put(&e, "a.pdf", b"x");
    scan(&e);
    let item = MoveItemDto {
        file_id: fid(&e, "a.pdf"),
        topic_id: topic(&e, "Khác"),
    };
    for bad in ["", "relative\\dir", "\\\\?\\C:\\x"] {
        assert_eq!(
            e.svc.preview_move(bad, std::slice::from_ref(&item)).unwrap_err().code,
            "bad_dest",
            "{bad:?}"
        );
        assert_eq!(
            e.svc
                .apply_move(bad, std::slice::from_ref(&item), &ScanControl::new())
                .unwrap_err()
                .code,
            "bad_dest"
        );
    }
    let unknown = MoveItemDto {
        topic_id: 424242,
        ..item.clone()
    };
    assert_eq!(
        e.svc.preview_move(&d(&e), &[unknown]).unwrap_err().code,
        "unknown_topic"
    );
    let ghost = MoveItemDto {
        file_id: 999_999,
        ..item
    };
    let plan = e.svc.preview_move(&d(&e), &[ghost]).unwrap();
    assert_eq!(
        (plan.planned_count, plan.blocked_count, plan.ops[0].reason.as_deref()),
        (0, 1, Some("unknown_file"))
    );
    assert!(e.root.join("a.pdf").exists());
}

#[test]
fn move_to_exact_paths_for_renaming_and_dto_json_is_stable() {
    let e = env();
    put(&e, "old name.pdf", b"x");
    scan(&e);
    let to = e
        .root
        .join("Tên mới - Tác giả (2020).pdf")
        .to_string_lossy()
        .into_owned();
    let items = vec![MoveToDto {
        file_id: fid(&e, "old name.pdf"),
        to: to.clone(),
    }];
    let plan = e.svc.preview_move_to(&items).unwrap();
    assert_eq!(plan.planned_count, 1);
    let r = e.svc.apply_move_to(&items, &ScanControl::new()).unwrap();
    assert_eq!(r.done, 1);
    assert!(Path::new(&to).exists() && !e.root.join("old name.pdf").exists());
    let v = serde_json::to_value(&plan).unwrap();
    assert_eq!(v["plannedCount"], 1);
    assert_eq!(v["ops"][0]["crossVolume"], false);
    assert!(v["ops"][0].get("fileId").is_some() && v["ops"][0].get("renamed").is_some());
    let _ = AssignDto {
        file_ids: vec![],
        topic_id: None,
        remember: None,
    };
    let _ = &e.tmp;
}

#[test]
fn settings_accept_only_an_absolute_destination_folder() {
    let e = env();
    let mut s = e.svc.settings().unwrap();
    assert_eq!(s.dest_root, "");
    s.dest_root = "relative".into();
    assert_eq!(e.svc.save_settings(&s).unwrap_err().code, "bad_settings");
    s.dest_root = d(&e);
    e.svc.save_settings(&s).unwrap();
    assert_eq!(e.svc.settings().unwrap().dest_root, d(&e));
}

#[test]
fn preview_move_reports_a_database_error_instead_of_an_empty_name() {
    let e = env();
    put(&e, "x/Clean Code.pdf", b"clean");
    scan(&e);
    let items = vec![MoveItemDto {
        file_id: fid(&e, "Clean Code.pdf"),
        topic_id: topic(&e, "Công nghệ thông tin - Lập trình"),
    }];
    let c = rusqlite::Connection::open(e.tmp.path().join("bo.db")).unwrap();
    c.execute_batch("ALTER TABLE files RENAME COLUMN path TO path_x")
        .unwrap();
    assert_eq!(e.svc.preview_move(&d(&e), &items).unwrap_err().code, "store_error");
}

#[test]
fn exact_destinations_must_be_absolute_plain_paths() {
    let e = env();
    put(&e, "a.pdf", b"a");
    scan(&e);
    let id = fid(&e, "a.pdf");
    for bad in [
        "relative\\a.pdf",
        "a.pdf",
        "",
        "\\\\?\\C:\\x\\a.pdf",
        "C:rel\\a.pdf",
        "\\rooted\\a.pdf",
    ] {
        let items = vec![MoveToDto {
            file_id: id,
            to: bad.into(),
        }];
        assert_eq!(e.svc.preview_move_to(&items).unwrap_err().code, "bad_dest", "{bad}");
        assert_eq!(
            e.svc.apply_move_to(&items, &ScanControl::new()).unwrap_err().code,
            "bad_dest",
            "{bad}"
        );
    }
    // traversal through `..` is still refused per file by the planner, and nothing moves
    let sneaky = e.root.join("..\\..\\escape.pdf").to_string_lossy().into_owned();
    let items = vec![MoveToDto {
        file_id: id,
        to: sneaky,
    }];
    let r = e.svc.apply_move_to(&items, &ScanControl::new()).unwrap();
    assert_eq!((r.done, r.blocked), (0, 1));
    assert!(e.root.join("a.pdf").exists());
}

/// F6: the destination that is validated is the destination that is used (surrounding whitespace
/// is trimmed once, for preview and apply alike).
#[test]
fn exact_destination_whitespace_is_trimmed_consistently() {
    let e = env();
    put(&e, "a.pdf", b"a");
    scan(&e);
    let want = e.root.join("renamed.pdf").to_string_lossy().into_owned();
    let items = vec![MoveToDto {
        file_id: fid(&e, "a.pdf"),
        to: format!("  {want}  "),
    }];
    let plan = e.svc.preview_move_to(&items).unwrap();
    assert_eq!(plan.planned_count, 1, "{plan:?}");
    assert_eq!(plan.ops[0].to, want);
    let r = e.svc.apply_move_to(&items, &ScanControl::new()).unwrap();
    assert_eq!(r.done, 1);
    assert!(Path::new(&want).exists() && !e.root.join("a.pdf").exists());
    // whitespace-only is still a bad destination
    let blank = vec![MoveToDto {
        file_id: fid(&e, "renamed.pdf"),
        to: "   ".into(),
    }];
    assert_eq!(e.svc.preview_move_to(&blank).unwrap_err().code, "bad_dest");
}
