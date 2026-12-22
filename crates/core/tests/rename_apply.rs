mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use bo_core::control::ScanControl;
use bo_core::executor::undo;
use bo_core::mover::*;
use bo_core::rename::{CaseMode, Rule};
use bo_core::scanner::{ScanOptions, scan};
use bo_core::service::{RenameRequestDto, Service, SuggestionFilterDto};
use bo_core::store::Store;
use bo_core::testing::DirRecycler;

struct Env {
    tmp: tempfile::TempDir,
    root: PathBuf,
    store: Store,
    rec: DirRecycler,
}

fn s(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

fn env(files: &[(&str, &str)]) -> Env {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("lib");
    fs::create_dir_all(&root).unwrap();
    for (n, d) in files {
        fs::write(root.join(n), d).unwrap();
    }
    let mut store = Store::open(&tmp.path().join("bo.db")).unwrap();
    scan(
        &mut store,
        std::slice::from_ref(&root),
        &ScanOptions::default(),
        &ScanControl::new(),
        &mut |_| {},
    )
    .unwrap();
    let rec = DirRecycler::new(tmp.path().join("bin")).unwrap();
    Env { tmp, root, store, rec }
}

fn fid(e: &Env, name: &str) -> i64 {
    e.store
        .conn()
        .query_row("SELECT id FROM files WHERE path = ?1", [s(&e.root.join(name))], |r| {
            r.get(0)
        })
        .unwrap()
}

fn req(e: &Env, from: &str, to: &str) -> MoveRequest {
    MoveRequest {
        file_id: fid(e, from),
        to: s(&e.root.join(to)),
    }
}

fn run(e: &mut Env, reqs: &[MoveRequest]) -> (MovePlan, bo_core::executor::ApplySummary) {
    let opts = MoveOptions {
        allow_chain: true,
        ..Default::default()
    };
    let plan = plan_moves(&e.store, reqs, &opts).unwrap();
    let sum = apply_moves(&mut e.store, &plan, &e.rec, &ScanControl::new(), &opts).unwrap();
    (plan, sum)
}

fn read(e: &Env, name: &str) -> String {
    fs::read_to_string(e.root.join(name)).unwrap()
}

fn names(e: &Env) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(&e.root)
        .unwrap()
        .map(|x| x.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

#[test]
fn two_files_can_swap_names_through_a_temporary_name() {
    let mut e = env(&[("a.txt", "AAA"), ("b.txt", "BBB")]);
    let reqs = [req(&e, "a.txt", "b.txt"), req(&e, "b.txt", "a.txt")];
    let (plan, sum) = run(&mut e, &reqs);
    assert!(plan.ops.iter().all(|o| !o.renamed), "không cần hậu tố");
    assert_eq!(plan.ops.len(), 3, "hai bước cho file được đỗ tạm");
    assert_eq!((sum.done, sum.failed, sum.skipped), (3, 0, 0));
    assert_eq!((read(&e, "a.txt").as_str(), read(&e, "b.txt").as_str()), ("BBB", "AAA"));
    assert_eq!(names(&e), ["a.txt", "b.txt"], "không còn file tạm");
    // each row follows its file
    let p: String = e
        .store
        .conn()
        .query_row("SELECT path FROM files WHERE id = ?1", [fid(&e, "a.txt")], |r| r.get(0))
        .unwrap();
    assert_eq!(p, s(&e.root.join("a.txt")));
    // undo swaps them back
    let u = undo(&mut e.store, sum.batch_id, &e.rec).unwrap();
    assert_eq!((u.restored, u.skipped), (2, 0));
    assert_eq!((read(&e, "a.txt").as_str(), read(&e, "b.txt").as_str()), ("AAA", "BBB"));
    assert_eq!(names(&e), ["a.txt", "b.txt"]);
}

#[test]
fn a_chain_runs_in_dependency_order_and_a_three_cycle_is_resolved() {
    let mut e = env(&[("a.txt", "A"), ("b.txt", "B"), ("c.txt", "C")]);
    // chain: a -> b, b -> c, c -> d (d is free)
    let reqs = [
        req(&e, "a.txt", "b.txt"),
        req(&e, "b.txt", "c.txt"),
        req(&e, "c.txt", "d.txt"),
    ];
    let (plan, sum) = run(&mut e, &reqs);
    assert_eq!((plan.ops.len(), sum.done, sum.failed), (3, 3, 0));
    assert_eq!(
        (
            read(&e, "b.txt").as_str(),
            read(&e, "c.txt").as_str(),
            read(&e, "d.txt").as_str()
        ),
        ("A", "B", "C")
    );
    assert_eq!(names(&e), ["b.txt", "c.txt", "d.txt"]);
    assert_eq!(undo(&mut e.store, sum.batch_id, &e.rec).unwrap().restored, 3);
    assert_eq!(names(&e), ["a.txt", "b.txt", "c.txt"]);
    assert_eq!(
        (
            read(&e, "a.txt").as_str(),
            read(&e, "b.txt").as_str(),
            read(&e, "c.txt").as_str()
        ),
        ("A", "B", "C")
    );
    // rotation: a -> b -> c -> a
    let reqs = [
        req(&e, "a.txt", "b.txt"),
        req(&e, "b.txt", "c.txt"),
        req(&e, "c.txt", "a.txt"),
    ];
    let (_, sum) = run(&mut e, &reqs);
    assert_eq!(sum.failed, 0);
    assert_eq!(
        (
            read(&e, "b.txt").as_str(),
            read(&e, "c.txt").as_str(),
            read(&e, "a.txt").as_str()
        ),
        ("A", "B", "C")
    );
    assert_eq!(names(&e), ["a.txt", "b.txt", "c.txt"]);
}

#[test]
fn a_name_held_by_a_file_that_is_not_moving_still_gets_a_suffix() {
    let mut e = env(&[("a.txt", "A"), ("b.txt", "B")]);
    // b is blocked (bad name), so a -> b must not take its place
    let reqs = [req(&e, "a.txt", "b.txt"), req(&e, "b.txt", "bad?.txt")];
    let (plan, sum) = run(&mut e, &reqs);
    let a = plan.ops.iter().find(|o| o.from.ends_with("a.txt")).unwrap();
    assert!(a.renamed && a.to.ends_with("b (2).txt"), "{}", a.to);
    assert_eq!((sum.done, sum.blocked), (1, 1));
    assert_eq!((read(&e, "b.txt").as_str(), read(&e, "b (2).txt").as_str()), ("B", "A"));
}

#[test]
fn without_allow_chain_a_swap_is_treated_as_a_conflict() {
    let e = env(&[("a.txt", "A"), ("b.txt", "B")]);
    let reqs = [req(&e, "a.txt", "b.txt"), req(&e, "b.txt", "a.txt")];
    let plan = plan_moves(&e.store, &reqs, &MoveOptions::default()).unwrap();
    assert!(
        plan.ops.iter().all(|o| o.renamed),
        "moves never replace an occupied name"
    );
    let _ = &e.tmp;
}

#[test]
fn a_failure_in_the_middle_of_a_chain_loses_nothing() {
    let mut e = env(&[("a.txt", "A"), ("b.txt", "B"), ("c.txt", "C")]);
    let reqs = [
        req(&e, "a.txt", "b.txt"),
        req(&e, "b.txt", "c.txt"),
        req(&e, "c.txt", "d.txt"),
    ];
    let opts = MoveOptions {
        allow_chain: true,
        ..Default::default()
    };
    let plan = plan_moves(&e.store, &reqs, &opts).unwrap();
    // someone takes d.txt after planning: the first op in order (c -> d) is skipped,
    // so b -> c and a -> b find their destinations occupied and are skipped too
    fs::write(e.root.join("d.txt"), "other").unwrap();
    let sum = apply_moves(&mut e.store, &plan, &e.rec, &ScanControl::new(), &opts).unwrap();
    assert_eq!((sum.done, sum.skipped), (0, 3));
    assert_eq!(names(&e), ["a.txt", "b.txt", "c.txt", "d.txt"]);
    assert_eq!(read(&e, "d.txt"), "other");
}

#[test]
fn service_apply_rename_changes_names_reports_files_and_undoes() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("lib");
    fs::create_dir_all(&root).unwrap();
    for n in ["alpha.txt", "beta.txt", "gamma.txt"] {
        fs::write(root.join(n), n).unwrap();
    }
    let svc = bo_core::testing::with_test_extensions(Service::new(
        tmp.path().join("bo.db"),
        Arc::new(DirRecycler::new(tmp.path().join("bin")).unwrap()),
    ));
    svc.scan(std::slice::from_ref(&root), &[], &ScanControl::new(), &mut |_| {})
        .unwrap();
    let ids: Vec<i64> = svc
        .suggestions(&SuggestionFilterDto {
            limit: 100,
            ..Default::default()
        })
        .unwrap()
        .items
        .iter()
        .map(|i| i.file_id)
        .collect();
    let req = RenameRequestDto {
        file_ids: ids.clone(),
        rules: vec![Rule::Case { mode: CaseMode::Upper }],
        exclude_ids: vec![],
    };
    let preview = svc.rename_preview(&req).unwrap();
    assert_eq!(preview.changed_count, 3);
    assert!(root.join("alpha.txt").exists(), "xem trước không đổi gì");
    let r = svc.apply_rename(&req, &ScanControl::new()).unwrap();
    assert_eq!((r.done, r.failed, r.skipped, r.blocked), (3, 0, 0, 0));
    let mut now: Vec<String> = fs::read_dir(&root)
        .unwrap()
        .map(|x| x.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    now.sort();
    assert_eq!(now, ["ALPHA.txt", "BETA.txt", "GAMMA.txt"]);
    assert_eq!(svc.history().unwrap().batches[0].kind, "rename");
    let u = svc.undo(r.batch_id).unwrap();
    assert_eq!((u.restored, u.skipped), (3, 0));
    assert!(root.join("alpha.txt").exists() && root.join("gamma.txt").exists());
    // a second apply with the already-applied rules is a no-op
    let again = svc
        .apply_rename(
            &RenameRequestDto {
                file_ids: ids,
                rules: vec![Rule::Case { mode: CaseMode::Lower }],
                exclude_ids: vec![],
            },
            &ScanControl::new(),
        )
        .unwrap();
    assert_eq!(again.done, 0);
    assert!(
        svc.apply_rename(
            &RenameRequestDto {
                file_ids: vec![],
                rules: vec![],
                exclude_ids: vec![],
            },
            &ScanControl::new()
        )
        .is_err()
    );
}

#[test]
fn excluded_files_keep_the_numbering_the_preview_showed() {
    let (svc, root) = {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("lib");
        std::fs::create_dir_all(&root).unwrap();
        let svc = bo_core::testing::with_test_extensions(bo_core::service::Service::new(
            tmp.path().join("bo.db"),
            std::sync::Arc::new(bo_core::testing::DirRecycler::new(tmp.path().join("bin")).unwrap()),
        ));
        std::mem::forget(tmp);
        (svc, root)
    };
    for n in ["a.txt", "b.txt", "c.txt"] {
        std::fs::write(root.join(n), n.as_bytes()).unwrap();
    }
    svc.scan(std::slice::from_ref(&root), &[], &ScanControl::new(), &mut |_| {})
        .unwrap();
    let items = svc.suggestions(&Default::default()).unwrap().items;
    let id = |n: &str| items.iter().find(|i| i.path.ends_with(n)).unwrap().file_id;
    let rules = vec![Rule::Numbering {
        start: 1,
        step: 1,
        width: 2,
        position: bo_core::rename::NumberPosition::Prefix,
        separator: " ".into(),
    }];
    let req = RenameRequestDto {
        file_ids: vec![id("a.txt"), id("b.txt"), id("c.txt")],
        rules,
        exclude_ids: vec![id("b.txt")],
    };
    let r = svc.apply_rename(&req, &ScanControl::new()).unwrap();
    assert_eq!(r.done, 2);
    assert!(
        root.join("01 a.txt").exists() && root.join("03 c.txt").exists(),
        "c giữ số 03 như xem trước"
    );
    assert!(root.join("b.txt").exists());
}

#[test]
fn apply_refuses_when_the_data_changed_since_the_preview() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("lib");
    std::fs::create_dir_all(&root).unwrap();
    let svc = bo_core::testing::with_test_extensions(bo_core::service::Service::new(
        tmp.path().join("bo.db"),
        std::sync::Arc::new(bo_core::testing::DirRecycler::new(tmp.path().join("bin")).unwrap()),
    ));
    std::fs::write(root.join("a.txt"), b"a").unwrap();
    let rescan = || {
        svc.scan(std::slice::from_ref(&root), &[], &ScanControl::new(), &mut |_| {})
            .unwrap()
    };
    rescan();
    let items = svc.suggestions(&Default::default()).unwrap().items;
    let req = RenameRequestDto {
        file_ids: vec![items.iter().find(|i| i.path.ends_with("a.txt")).unwrap().file_id],
        rules: vec![Rule::Numbering {
            start: 1,
            step: 1,
            width: 2,
            position: bo_core::rename::NumberPosition::Prefix,
            separator: " ".into(),
        }],
        exclude_ids: vec![],
    };
    let preview = svc.rename_preview(&req).unwrap();
    assert_eq!(preview.rows[0].new_name, "01 a.txt");
    // The name the preview promised is taken afterwards (a new file appears and is scanned).
    std::fs::write(root.join("01 a.txt"), b"other").unwrap();
    rescan();
    let err = svc.apply_rename(&req, &ScanControl::new()).unwrap_err();
    assert_eq!(err.code, "rename_plan_changed");
    assert!(root.join("a.txt").exists(), "không đổi tên gì khi kế hoạch đã lệch");
    assert!(!root.join("01 a (2).txt").exists());
    // A fresh preview shows the new plan; applying it is allowed.
    let again = svc.rename_preview(&req).unwrap();
    assert_ne!(again.rows[0].new_name, "01 a.txt");
    assert_eq!(svc.apply_rename(&req, &ScanControl::new()).unwrap().done, 1);
}

/// R23: the preview digest survives a restart (new `Service` on the same database file), is
/// consumed by a successful apply, and only the latest preview is kept.
#[test]
fn preview_digest_survives_a_restart_and_is_consumed_by_apply() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("lib");
    std::fs::create_dir_all(&root).unwrap();
    let open = || {
        bo_core::testing::with_test_extensions(Service::new(
            tmp.path().join("bo.db"),
            Arc::new(DirRecycler::new(tmp.path().join("bin")).unwrap()),
        ))
    };
    let svc = open();
    std::fs::write(root.join("a.txt"), b"a").unwrap();
    let rescan = |s: &Service| {
        s.scan(std::slice::from_ref(&root), &[], &ScanControl::new(), &mut |_| {})
            .unwrap()
    };
    rescan(&svc);
    let a = svc
        .suggestions(&Default::default())
        .unwrap()
        .items
        .iter()
        .find(|i| i.path.ends_with("a.txt"))
        .unwrap()
        .file_id;
    let req = RenameRequestDto {
        file_ids: vec![a],
        rules: vec![Rule::Numbering {
            start: 1,
            step: 1,
            width: 2,
            position: bo_core::rename::NumberPosition::Prefix,
            separator: " ".into(),
        }],
        exclude_ids: vec![],
    };
    assert_eq!(svc.rename_preview(&req).unwrap().rows[0].new_name, "01 a.txt");
    std::fs::write(root.join("01 a.txt"), b"other").unwrap();
    rescan(&svc);
    drop(svc);
    // "Restart": a new Service on the same file must still know the preview was for another plan.
    let svc2 = open();
    let err = svc2.apply_rename(&req, &ScanControl::new()).unwrap_err();
    assert_eq!(err.code, "rename_plan_changed");
    assert!(root.join("a.txt").exists());
    // Preview again, restart, apply the unchanged plan: allowed, and the slot is then empty.
    svc2.rename_preview(&req).unwrap();
    drop(svc2);
    let svc3 = open();
    assert_eq!(svc3.apply_rename(&req, &ScanControl::new()).unwrap().done, 1);
    let store = Store::open(&tmp.path().join("bo.db")).unwrap();
    let left: i64 = store
        .conn()
        .query_row(
            "SELECT COUNT(*) FROM settings WHERE key LIKE 'rename_preview%'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(left, 0, "digest dọn sau khi áp dụng");
}
