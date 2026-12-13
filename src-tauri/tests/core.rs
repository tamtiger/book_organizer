//! The command layer without a window: Core is what every Tauri command calls.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};

use bo_app::core::{Core, ScanEvent};
use bo_core::service::{SelectionDto, Service};
use bo_core::testing::DirRecycler;

struct Env {
    tmp: tempfile::TempDir,
    root: PathBuf,
    core: Arc<Core>,
}

fn w(root: &Path, name: &str, data: &[u8]) {
    let p = root.join(name);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, data).unwrap();
}

fn env() -> Env {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("lib");
    for n in ["a.bin", "b.bin", "c.bin"] {
        w(&root, n, &vec![1u8; 50_000]);
    }
    w(&root, "u.bin", b"unique");
    let rec = DirRecycler::new(tmp.path().join("bin")).unwrap();
    let svc = Service::new(tmp.path().join("bo.db"), Arc::new(rec));
    Env {
        tmp,
        root,
        core: Arc::new(Core::new(Arc::new(svc))),
    }
}

type Emit = Arc<dyn Fn(ScanEvent) + Send + Sync>;
type Log = Arc<Mutex<Vec<ScanEvent>>>;

fn collector() -> (Emit, Log) {
    let log = Arc::new(Mutex::new(Vec::new()));
    let l2 = log.clone();
    (Arc::new(move |e| l2.lock().unwrap().push(e)), log)
}

fn roots(e: &Env) -> Vec<String> {
    vec![e.root.to_string_lossy().into_owned()]
}

#[test]
fn scan_runs_in_the_background_and_emits_progress_then_finished() {
    let e = env();
    let (emit, log) = collector();
    e.core.scan_start(roots(&e), vec![], emit).unwrap();
    e.core.wait_scan();
    let events = log.lock().unwrap();
    assert!(events.iter().any(|x| matches!(x, ScanEvent::Progress(_))));
    match events.last().unwrap() {
        ScanEvent::Finished(r) => assert_eq!((r.status.as_str(), r.files_seen), ("completed", 4)),
        other => panic!("sự kiện cuối phải là Finished: {other:?}"),
    }
    assert!(!e.core.is_scanning());
    assert_eq!(e.core.groups().unwrap().len(), 1);
}

/// Emit callback that parks the scan thread on its first progress event until released.
type Parked = (Emit, Log, Sender<()>, std::sync::mpsc::Receiver<()>);

fn parked() -> Parked {
    let (release_tx, release_rx) = channel::<()>();
    let (started_tx, started_rx) = channel::<()>();
    let release_rx = Mutex::new(release_rx);
    let first = Mutex::new(true);
    let log = Arc::new(Mutex::new(Vec::new()));
    let l2 = log.clone();
    let emit: Arc<dyn Fn(ScanEvent) + Send + Sync> = Arc::new(move |ev| {
        l2.lock().unwrap().push(ev);
        let mut f = first.lock().unwrap();
        if *f {
            *f = false;
            let _ = started_tx.send(());
            let _ = release_rx.lock().unwrap().recv();
        }
    });
    (emit, log, release_tx, started_rx)
}

#[test]
fn second_scan_is_refused_while_one_is_running() {
    let e = env();
    let (emit, _log, release, started) = parked();
    e.core.scan_start(roots(&e), vec![], emit).unwrap();
    started.recv().unwrap();
    assert!(e.core.is_scanning());
    let (emit2, _) = collector();
    let err = e.core.scan_start(roots(&e), vec![], emit2).unwrap_err();
    assert_eq!(err.code, "scan_running");
    release.send(()).unwrap();
    e.core.wait_scan();
    assert!(!e.core.is_scanning());
    // and a new one is accepted afterwards
    let (emit3, _) = collector();
    e.core.scan_start(roots(&e), vec![], emit3).unwrap();
    e.core.wait_scan();
}

#[test]
fn cancel_stops_the_scan_and_reports_cancelled() {
    let e = env();
    let (emit, log, release, started) = parked();
    e.core.scan_start(roots(&e), vec![], emit).unwrap();
    started.recv().unwrap();
    assert!(e.core.scan_cancel());
    release.send(()).unwrap();
    e.core.wait_scan();
    match log.lock().unwrap().last().unwrap() {
        ScanEvent::Finished(r) => assert_eq!(r.status, "cancelled"),
        other => panic!("{other:?}"),
    }
    assert!(!e.core.scan_cancel(), "không còn gì để hủy");
}

#[test]
fn bad_roots_are_rejected_immediately_and_do_not_mark_a_scan_as_running() {
    let e = env();
    let (emit, _) = collector();
    assert_eq!(
        e.core.scan_start(vec![], vec![], emit.clone()).unwrap_err().code,
        "no_roots"
    );
    let err = e
        .core
        .scan_start(
            vec![e.tmp.path().join("nope").to_string_lossy().into_owned()],
            vec![],
            emit,
        )
        .unwrap_err();
    assert_eq!(err.code, "root_not_found");
    assert!(!e.core.is_scanning());
}

#[test]
fn preview_apply_history_undo_go_through_the_same_core() {
    let e = env();
    let (emit, _) = collector();
    e.core.scan_start(roots(&e), vec![], emit).unwrap();
    e.core.wait_scan();
    let g = &e.core.groups().unwrap()[0];
    let sel = vec![SelectionDto {
        group_id: g.id.clone(),
        delete_ids: g.members.iter().skip(1).map(|m| m.id).collect(),
    }];
    assert_eq!(e.core.preview(&sel).unwrap().planned_count, 2);
    let r = e.core.apply(&sel).unwrap();
    assert_eq!((r.done, r.failed), (2, 0));
    assert_eq!(e.core.history().unwrap().batches.len(), 1);
    assert_eq!(e.core.undo(r.batch_id).unwrap().restored, 2);
    assert_eq!(e.core.undo(9999).unwrap_err().code, "unknown_batch");
}

#[test]
fn startup_runs_recovery_and_is_harmless_on_a_fresh_database() {
    let e = env();
    let r = e.core.startup().unwrap();
    assert_eq!((r.done, r.failed), (0, 0));
}

#[test]
fn apply_and_undo_are_refused_while_a_scan_runs() {
    let e = env();
    let (emit, _log, release, started) = parked();
    e.core.scan_start(roots(&e), vec![], emit).unwrap();
    started.recv().unwrap();
    assert_eq!(e.core.apply(&[]).unwrap_err().code, "scan_running");
    assert_eq!(e.core.undo(1).unwrap_err().code, "scan_running");
    release.send(()).unwrap();
    e.core.wait_scan();
}

#[test]
fn a_panicking_scan_thread_does_not_leave_the_core_stuck_busy() {
    let e = env();
    let emit: Emit = Arc::new(|_| panic!("emit panics"));
    e.core.scan_start(roots(&e), vec![], emit).unwrap();
    e.core.wait_scan();
    assert!(!e.core.is_scanning());
    let (emit2, _) = collector();
    e.core.scan_start(roots(&e), vec![], emit2).unwrap();
    e.core.wait_scan();
}

#[test]
fn reveal_only_opens_indexed_files_that_still_exist() {
    let e = env();
    let (emit, _log) = collector();
    e.core.scan_start(roots(&e), vec![], emit).unwrap();
    e.core.wait_scan();
    let known = e.root.join("a.bin");
    let known_str = fs::canonicalize(&known)
        .unwrap()
        .to_string_lossy()
        .trim_start_matches("\\\\?\\")
        .to_string();

    // an indexed, existing file launches Explorer on exactly that path
    let launched: Mutex<Vec<PathBuf>> = Mutex::new(vec![]);
    e.core
        .reveal_with(&known_str, |p| {
            launched.lock().unwrap().push(p.to_path_buf());
            Ok(())
        })
        .unwrap();
    assert_eq!(launched.lock().unwrap().as_slice(), [PathBuf::from(&known_str)]);

    // unknown paths, other files on disk, and quote injection never launch anything
    let outside = e.tmp.path().join("secret.txt");
    fs::write(&outside, b"x").unwrap();
    for bad in [
        outside.to_string_lossy().into_owned(),
        "C:\\Windows\\System32\\calc.exe".to_string(),
        format!("{known_str}\" /root,cmd"),
        String::new(),
    ] {
        let mut called = false;
        let err = e
            .core
            .reveal_with(&bad, |_| {
                called = true;
                Ok(())
            })
            .unwrap_err();
        assert_eq!(err.code, "unknown_path", "{bad}");
        assert!(!called, "không được chạy tiến trình cho {bad}");
    }

    // an indexed file that was deleted since the scan is reported, not launched
    fs::remove_file(&known).unwrap();
    let mut called = false;
    let err = e
        .core
        .reveal_with(&known_str, |_| {
            called = true;
            Ok(())
        })
        .unwrap_err();
    assert_eq!(err.code, "file_missing");
    assert!(!called);
}

#[test]
fn similar_and_settings_commands_pass_through_the_service() {
    let e = env();
    let (emit, _log) = collector();
    e.core.scan_start(roots(&e), vec![], emit).unwrap();
    e.core.wait_scan();
    assert!(e.core.similar_groups().unwrap().groups.is_empty());
    let mut s = e.core.settings().unwrap();
    s.max_block = 50;
    assert_eq!(e.core.save_settings(&s).unwrap().max_block, 50);
    s.max_block = 1;
    assert_eq!(e.core.save_settings(&s).unwrap_err().code, "bad_settings");
    assert_eq!(e.core.dismiss_similar("nope").unwrap_err().code, "unknown_group");
}

#[test]
fn classify_and_move_commands_work_and_assignments_survive_a_rescan() {
    use bo_core::service::{AssignDto, MoveItemDto, SuggestionFilterDto};
    let e = env();
    let (emit, _log) = collector();
    e.core.scan_start(roots(&e), vec![], emit).unwrap();
    e.core.wait_scan();
    let topics = e.core.apply_template().unwrap();
    assert_eq!(topics.len(), 10);
    let t = e.core.add_topic("Của tôi", None).unwrap();
    assert_eq!(e.core.add_topic("của tôi", None).unwrap_err().code, "topic_exists");
    e.core.rename_topic(t.id, "Chủ đề riêng").unwrap();
    let page = e
        .core
        .suggestions(&SuggestionFilterDto {
            limit: 100,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(page.total, 4);
    let u = page.items.iter().find(|i| i.path.ends_with("u.bin")).unwrap().file_id;
    let r = e
        .core
        .assign(&AssignDto {
            file_ids: vec![u],
            topic_id: Some(t.id),
            remember: None,
        })
        .unwrap();
    assert_eq!(r.assigned, 1);
    let (emit2, _) = collector();
    e.core.scan_start(roots(&e), vec![], emit2).unwrap();
    e.core.wait_scan();
    let after = e
        .core
        .suggestions(&SuggestionFilterDto {
            limit: 100,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(after.counts.assigned, 1, "phân công còn sau khi quét lại");

    let dest = e.tmp.path().join("Organized").to_string_lossy().into_owned();
    let items = [MoveItemDto {
        file_id: u,
        topic_id: t.id,
    }];
    let plan = e.core.preview_move(&dest, &items).unwrap();
    assert_eq!(plan.planned_count, 1);
    let done = e.core.apply_move(&dest, &items).unwrap();
    assert_eq!(done.done, 1);
    assert!(
        e.tmp
            .path()
            .join("Organized")
            .join("Chủ đề riêng")
            .join("u.bin")
            .exists()
    );
    assert_eq!(e.core.history().unwrap().batches[0].kind, "move");
}

#[test]
fn apply_move_is_refused_while_scanning_or_busy() {
    use bo_core::service::MoveItemDto;
    let e = env();
    let (emit, _log, release, started) = parked();
    e.core.scan_start(roots(&e), vec![], emit).unwrap();
    started.recv().unwrap();
    let dest = e.tmp.path().join("Organized").to_string_lossy().into_owned();
    let err = e
        .core
        .apply_move(
            &dest,
            &[MoveItemDto {
                file_id: 1,
                topic_id: 1,
            }],
        )
        .unwrap_err();
    assert_eq!(err.code, "scan_running");
    release.send(()).unwrap();
    e.core.wait_scan();
    assert!(!e.tmp.path().join("Organized").exists());
}

#[test]
fn rename_commands_preview_apply_undo_and_guard() {
    use bo_core::rename::{CaseMode, Rule};
    use bo_core::service::{RenameRequestDto, SuggestionFilterDto};
    let e = env();
    let (emit, _log) = collector();
    e.core.scan_start(roots(&e), vec![], emit).unwrap();
    e.core.wait_scan();
    let ids: Vec<i64> = e
        .core
        .suggestions(&SuggestionFilterDto {
            query: Some("u.bin".into()),
            limit: 10,
            ..Default::default()
        })
        .unwrap()
        .items
        .iter()
        .map(|i| i.file_id)
        .collect();
    assert_eq!(ids.len(), 1);
    let req = RenameRequestDto {
        file_ids: ids,
        rules: vec![Rule::Case { mode: CaseMode::Upper }],
        exclude_ids: vec![],
    };
    assert_eq!(e.core.rename_preview(&req).unwrap().changed_count, 1);
    let r = e.core.apply_rename(&req).unwrap();
    assert_eq!(r.done, 1);
    assert!(e.root.join("U.bin").exists());
    assert_eq!(e.core.undo(r.batch_id).unwrap().restored, 1);
    assert!(e.root.join("u.bin").exists());
    let saved = e.core.save_ruleset("Hoa", &req.rules).unwrap();
    assert_eq!(e.core.rulesets().unwrap().len(), 1);
    e.core.delete_ruleset(saved.id).unwrap();
    assert_eq!(e.core.save_ruleset("x", &[]).unwrap_err().code, "bad_rule");

    let (emit, _log, release, started) = parked();
    e.core.scan_start(roots(&e), vec![], emit).unwrap();
    started.recv().unwrap();
    assert_eq!(e.core.apply_rename(&req).unwrap_err().code, "scan_running");
    release.send(()).unwrap();
    e.core.wait_scan();
}

#[test]
fn clusters_and_report_commands_work_on_an_empty_library() {
    let e = env();
    let c = e.core.clusters().unwrap();
    assert_eq!((c.considered, c.clusters.len()), (0, 0));
    let r = e.core.classification_report().unwrap();
    assert_eq!((r.labelled, r.accuracy), (0, None));
}

fn watch_on(e: &Env, minutes: u32) {
    let mut s = e.core.settings().unwrap();
    s.watch_minutes = minutes;
    e.core.save_settings(&s).unwrap();
}

fn new_count(e: &Env) -> u64 {
    e.core.suggestions(&Default::default()).unwrap().new_count
}

#[test]
fn watcher_rescans_the_last_folders_only_when_due_and_new_files_show_up() {
    use bo_app::core::WatchOutcome::*;
    use std::time::{Duration, Instant};
    let e = env();
    let t0 = Instant::now();
    let min = |m: u64| t0 + Duration::from_secs(m * 60);
    let (emit, _log) = collector();
    // off by default
    assert_eq!(e.core.watch_tick(min(999), emit.clone()).unwrap(), Disabled);
    watch_on(&e, 5);
    // nothing scanned yet: nothing to repeat
    assert_eq!(
        e.core
            .watch_tick(Instant::now() + Duration::from_secs(3600), emit.clone())
            .unwrap(),
        NoFolders
    );
    e.core
        .scan_start(roots(&e), vec!["*.skip".into()], emit.clone())
        .unwrap();
    e.core.wait_scan();
    assert_eq!(new_count(&e), 0, "lần quét đầu là mốc");
    // not due right after start-up
    assert_eq!(e.core.watch_tick(Instant::now(), emit.clone()).unwrap(), NotDue);
    w(&e.root, "fresh.bin", b"fresh book");
    w(&e.root, "ignored.skip", b"excluded by the saved pattern");
    let later = Instant::now() + Duration::from_secs(6 * 60);
    assert_eq!(e.core.watch_tick(later, emit.clone()).unwrap(), Started);
    e.core.wait_scan();
    assert_eq!(new_count(&e), 1, "sách mới xuất hiện, file bị loại trừ thì không");
    // the interval restarts from the tick that started a scan
    assert_eq!(
        e.core
            .watch_tick(later + Duration::from_secs(60), emit.clone())
            .unwrap(),
        NotDue
    );
    assert_eq!(
        e.core.watch_tick(later + Duration::from_secs(5 * 60), emit).unwrap(),
        Started
    );
    e.core.wait_scan();
}

#[test]
fn watcher_skips_unreachable_folders_and_busy_moments() {
    use bo_app::core::WatchOutcome::*;
    use std::time::{Duration, Instant};
    let e = env();
    let (emit, _log) = collector();
    e.core.scan_start(roots(&e), vec![], emit.clone()).unwrap();
    e.core.wait_scan();
    watch_on(&e, 5);
    let due = Instant::now() + Duration::from_secs(10 * 60);
    // a scan is running -> busy, and the scan is not disturbed
    let (pe, _log2, release, started) = parked();
    e.core.scan_start(roots(&e), vec![], pe).unwrap();
    started.recv().unwrap();
    assert_eq!(e.core.watch_tick(due, emit.clone()).unwrap(), Busy);
    release.send(()).unwrap();
    e.core.wait_scan();
    // the folder is gone (unplugged drive): skipped, not an error, retried at the next tick
    let moved = e.tmp.path().join("lib_away");
    fs::rename(&e.root, &moved).unwrap();
    assert_eq!(e.core.watch_tick(due, emit.clone()).unwrap(), Offline);
    fs::rename(&moved, &e.root).unwrap();
    assert_eq!(e.core.watch_tick(due, emit).unwrap(), Started);
    e.core.wait_scan();
}

#[test]
fn watch_interval_is_validated_and_marking_reviewed_clears_the_new_list() {
    let e = env();
    let mut s = e.core.settings().unwrap();
    for bad in [1u32, 4, 1441] {
        s.watch_minutes = bad;
        assert_eq!(e.core.save_settings(&s).unwrap_err().code, "bad_settings", "{bad}");
    }
    for ok in [0u32, 5, 1440] {
        s.watch_minutes = ok;
        assert_eq!(e.core.save_settings(&s).unwrap().watch_minutes, ok);
    }
    let (emit, _log) = collector();
    e.core.scan_start(roots(&e), vec![], emit.clone()).unwrap();
    e.core.wait_scan();
    w(&e.root, "n.bin", b"new one");
    e.core.scan_start(roots(&e), vec![], emit).unwrap();
    e.core.wait_scan();
    assert_eq!(new_count(&e), 1);
    e.core.mark_new_reviewed().unwrap();
    assert_eq!(new_count(&e), 0);
}

#[test]
fn export_csv_command_writes_duplicates_and_refuses_bad_targets() {
    let e = env();
    let (emit, _log) = collector();
    e.core.scan_start(roots(&e), vec![], emit).unwrap();
    e.core.wait_scan();
    let out = e.tmp.path().join("dup.csv").to_string_lossy().into_owned();
    let r = e
        .core
        .export_csv("duplicates", &out, &Default::default(), false)
        .unwrap();
    assert_eq!(r.rows, 3, "a, b, c giống nhau");
    assert!(fs::read_to_string(&out).unwrap().contains("a.bin"));
    assert_eq!(
        e.core
            .export_csv("duplicates", &out, &Default::default(), false)
            .unwrap_err()
            .code,
        "export_exists"
    );
    assert_eq!(
        e.core
            .export_csv("books", "x.csv", &Default::default(), true)
            .unwrap_err()
            .code,
        "bad_export"
    );
}

#[test]
fn watcher_scan_never_narrows_the_remembered_folders_and_scans_do_not_overlap_writes() {
    use bo_app::core::WatchOutcome::*;
    use std::time::{Duration, Instant};
    let e = env();
    let second = e.tmp.path().join("drive2");
    w(&second, "x.bin", b"on the other drive");
    let both = vec![
        e.root.to_string_lossy().into_owned(),
        second.to_string_lossy().into_owned(),
    ];
    let (emit, _log) = collector();
    e.core.scan_start(both.clone(), vec![], emit.clone()).unwrap();
    e.core.wait_scan();
    watch_on(&e, 5);
    // the second drive is unplugged for one tick
    let away = e.tmp.path().join("drive2_away");
    fs::rename(&second, &away).unwrap();
    let due = Instant::now() + Duration::from_secs(10 * 60);
    assert_eq!(e.core.watch_tick(due, emit.clone()).unwrap(), Started);
    e.core.wait_scan();
    assert_eq!(e.core.last_scan_roots().unwrap(), both, "ổ vắng mặt vẫn được nhớ");
    // a manual scan replaces the list on purpose
    fs::rename(&away, &second).unwrap();
    e.core.scan_start(roots(&e), vec![], emit).unwrap();
    e.core.wait_scan();
    assert_eq!(e.core.last_scan_roots().unwrap(), roots(&e));
}
