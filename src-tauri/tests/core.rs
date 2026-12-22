//! The command layer without a window: Core is what every Tauri command calls.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};

use bo_app::core::throttled;
use bo_app::core::{Core, ScanEvent};
use bo_core::executor::{BinEntry, BinWindow, Recycler, RestoreError};
use bo_core::service::{ProgressDto, SelectionDto, Service};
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
    env_with(|dir| Arc::new(DirRecycler::new(dir).unwrap()))
}

fn env_with(make: impl FnOnce(PathBuf) -> Arc<dyn Recycler + Send + Sync>) -> Env {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("lib");
    for n in ["a.bin", "b.bin", "c.bin"] {
        w(&root, n, &vec![1u8; 50_000]);
    }
    w(&root, "u.bin", b"unique");
    let svc =
        bo_core::testing::with_test_extensions(Service::new(tmp.path().join("bo.db"), make(tmp.path().join("bin"))));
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
fn open_file_only_opens_indexed_files_that_still_exist() {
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

    let launched: Mutex<Vec<PathBuf>> = Mutex::new(vec![]);
    e.core
        .open_file_with(&known_str, |p| {
            launched.lock().unwrap().push(p.to_path_buf());
            Ok(())
        })
        .unwrap();
    assert_eq!(launched.lock().unwrap().as_slice(), [PathBuf::from(&known_str)]);
    // launcher failure is mapped to open_failed
    let err = e
        .core
        .open_file_with(&known_str, |_| Err(std::io::Error::other("no handler")))
        .unwrap_err();
    assert_eq!(err.code, "open_failed");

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
            .open_file_with(&bad, |_| {
                called = true;
                Ok(())
            })
            .unwrap_err();
        assert_eq!(err.code, "unknown_path", "{bad}");
        assert!(!called, "không được mở file cho {bad}");
    }

    fs::remove_file(&known).unwrap();
    let mut called = false;
    let err = e
        .core
        .open_file_with(&known_str, |_| {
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
    assert_eq!(topics.topics.len(), 121);
    let template_assigned = e.core.apply_suggestions(&Default::default()).unwrap().assigned;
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
    assert_eq!(
        after.counts.assigned,
        template_assigned + 1,
        "phân công còn sau khi quét lại"
    );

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

// ---------------------------------------------------------------- M3: busy is cleared before the terminal event

/// Emit callback that records `is_scanning()` as seen from inside terminal events.
type Seen = Arc<Mutex<Vec<(String, bool)>>>;

fn watching(core: &Arc<Core>) -> (Emit, Seen) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let (s2, c2) = (seen.clone(), core.clone());
    let emit: Emit = Arc::new(move |ev| {
        let name = match ev {
            ScanEvent::Progress(_) => return,
            ScanEvent::Finished(_) => "finished",
            ScanEvent::Failed(e) => {
                assert_eq!(e.code, "scan_panicked");
                "failed"
            }
        };
        s2.lock().unwrap().push((name.to_string(), c2.is_scanning()));
    });
    (emit, seen)
}

#[test]
fn the_scan_is_no_longer_busy_when_the_finished_event_is_delivered() {
    let e = env();
    let (emit, seen) = watching(&e.core);
    e.core.scan_start(roots(&e), vec![], emit).unwrap();
    e.core.wait_scan();
    assert_eq!(*seen.lock().unwrap(), vec![("finished".to_string(), false)]);
}

#[test]
fn apply_right_after_the_finished_event_is_not_refused_as_scan_running() {
    let e = env();
    let core = e.core.clone();
    let result = Arc::new(Mutex::new(None));
    let r2 = result.clone();
    let emit: Emit = Arc::new(move |ev| {
        if matches!(ev, ScanEvent::Finished(_)) {
            // what the UI does the moment it hears "finished"
            *r2.lock().unwrap() = Some(core.apply(&[]).map(|_| ()).map_err(|e| e.code));
        }
    });
    e.core.scan_start(roots(&e), vec![], emit).unwrap();
    e.core.wait_scan();
    assert_eq!(*result.lock().unwrap(), Some(Ok(())));
}

#[test]
fn a_scan_that_panics_still_reports_failed_and_clears_busy_first() {
    let e = env();
    let (inner, seen) = watching(&e.core);
    // the scan work panics at its first progress callback (deterministic injection point)
    let emit: Emit = Arc::new(move |ev| match ev {
        ScanEvent::Progress(_) => panic!("scan work panics"),
        other => inner(other),
    });
    e.core.scan_start(roots(&e), vec![], emit).unwrap();
    e.core.wait_scan();
    assert_eq!(*seen.lock().unwrap(), vec![("failed".to_string(), false)]);
    assert!(!e.core.is_scanning());
    let (emit2, _) = collector();
    e.core.scan_start(roots(&e), vec![], emit2).unwrap();
    e.core.wait_scan();
}

// ---------------------------------------------------------------- F3: no new scan between busy=false and the terminal event

/// Holds the terminal event of the first scan inside its callback until the test lets it go.
fn gated_emit(order: &Log) -> (Emit, std::sync::mpsc::Receiver<()>, Sender<()>) {
    let (in_tx, in_rx) = channel::<()>();
    let (go_tx, go_rx) = channel::<()>();
    let (go_rx, in_tx, log) = (Mutex::new(go_rx), Mutex::new(in_tx), order.clone());
    let emit: Emit = Arc::new(move |ev| {
        let terminal = !matches!(ev, ScanEvent::Progress(_));
        log.lock().unwrap().push(ev);
        if terminal {
            in_tx.lock().unwrap().send(()).unwrap();
            go_rx.lock().unwrap().recv().unwrap();
        }
    });
    (emit, in_rx, go_tx)
}

#[test]
fn a_new_scan_cannot_start_while_the_previous_terminal_event_is_being_delivered() {
    let e = env();
    let (_, log1) = collector();
    let (emit, in_window, release) = gated_emit(&log1);
    e.core.scan_start(roots(&e), vec![], emit).unwrap();
    in_window.recv().unwrap(); // the scan thread is inside its Finished callback
    // M3 is kept: busy is already clear and a write is not refused as scan_running
    assert!(!e.core.is_scanning());
    assert!(e.core.apply(&[]).is_ok());
    // F3: but a second scan (user or watcher) may not start yet, or its progress could overtake Finished
    let (emit2, log2) = collector();
    let err = e.core.scan_start(roots(&e), vec![], emit2.clone()).unwrap_err();
    assert_eq!(err.code, "scan_running");
    assert!(!e.core.scan_cancel(), "nothing to cancel in the window");
    release.send(()).unwrap();
    e.core.wait_scan();
    assert!(matches!(log1.lock().unwrap().last().unwrap(), ScanEvent::Finished(_)));
    // once the callback has returned, a new scan starts normally and all its events come later
    e.core.scan_start(roots(&e), vec![], emit2).unwrap();
    e.core.wait_scan();
    assert!(matches!(log2.lock().unwrap().last().unwrap(), ScanEvent::Finished(_)));
}

#[test]
fn watcher_tick_reports_busy_inside_the_terminal_window_and_does_not_block() {
    let e = env();
    watch_on(&e, 5);
    let (_, log1) = collector();
    let (emit, in_window, release) = gated_emit(&log1);
    e.core.scan_start(roots(&e), vec![], emit).unwrap();
    in_window.recv().unwrap();
    let later = std::time::Instant::now() + std::time::Duration::from_secs(3600);
    let (emit2, _) = collector();
    assert_eq!(
        e.core.watch_tick(later, emit2).unwrap(),
        bo_app::core::WatchOutcome::Busy
    );
    release.send(()).unwrap();
    e.core.wait_scan();
}

// ---------------------------------------------------------------- m4: cancelling a write batch

/// Recycler that fires a hook once, after its first recycle or restore (e.g. to cancel).
struct HookRecycler {
    inner: DirRecycler,
    hook: Mutex<Option<Box<dyn Fn() + Send + Sync>>>,
    on: &'static str,
}

impl HookRecycler {
    fn fire(&self, which: &str) {
        if which == self.on
            && let Some(h) = self.hook.lock().unwrap().take()
        {
            h();
        }
    }
}

impl Recycler for HookRecycler {
    fn recycle(&self, path: &Path) -> std::io::Result<()> {
        let r = self.inner.recycle(path);
        self.fire("recycle");
        r
    }
    fn locate(&self, p: &str, size: u64) -> Option<BinEntry> {
        self.inner.locate(p, size)
    }
    fn locate_in(&self, p: &str, size: u64, w: Option<BinWindow>) -> Option<BinEntry> {
        self.inner.locate_in(p, size, w)
    }
    fn restore(&self, entry: &BinEntry, to: &Path) -> Result<(), RestoreError> {
        let r = self.inner.restore(entry, to);
        self.fire("restore");
        r
    }
}

/// Env whose recycler cancels the in-flight batch at its first `on` call.
fn cancelling_env(on: &'static str) -> Env {
    let slot: Arc<Mutex<Option<Arc<HookRecycler>>>> = Arc::new(Mutex::new(None));
    let s2 = slot.clone();
    let e = env_with(move |dir| {
        let rec = Arc::new(HookRecycler {
            inner: DirRecycler::new(dir).unwrap(),
            hook: Mutex::new(None),
            on,
        });
        *s2.lock().unwrap() = Some(rec.clone());
        rec
    });
    let weak = Arc::downgrade(&e.core);
    let rec = slot.lock().unwrap().clone().unwrap();
    *rec.hook.lock().unwrap() = Some(Box::new(move || {
        assert!(weak.upgrade().unwrap().batch_cancel(), "có lô đang chạy để hủy");
    }));
    e
}

fn scan_and_select(e: &Env) -> Vec<SelectionDto> {
    let (emit, _) = collector();
    e.core.scan_start(roots(e), vec![], emit).unwrap();
    e.core.wait_scan();
    let g = &e.core.groups().unwrap()[0];
    vec![SelectionDto {
        group_id: g.id.clone(),
        delete_ids: g.members.iter().skip(1).map(|m| m.id).collect(),
    }]
}

#[test]
fn batch_cancel_with_nothing_running_returns_false() {
    let e = env();
    assert!(!e.core.batch_cancel());
}

#[test]
fn cancelling_an_apply_midway_keeps_done_ops_undoable_and_releases_the_writer() {
    let e = cancelling_env("recycle");
    let sel = scan_and_select(&e);
    let r = e.core.apply(&sel).unwrap();
    assert!(r.cancelled);
    assert_eq!(r.done, 1, "chỉ thao tác đầu chạy xong");
    assert!(!e.core.batch_cancel(), "lô đã kết thúc, không còn gì để hủy");
    let h = e.core.history().unwrap();
    assert_eq!(h.batches[0].status, "cancelled");
    assert_eq!(h.batches[0].counts.get("done"), Some(&1));
    assert_eq!(h.batches[0].counts.get("pending"), Some(&1));
    // the writer lock is free again: undo works and brings the one deleted file back
    assert_eq!(e.core.undo(r.batch_id).unwrap().restored, 1);
    let present = ["a.bin", "b.bin", "c.bin"]
        .iter()
        .filter(|n| e.root.join(n).exists())
        .count();
    assert_eq!(present, 3);
}

#[test]
fn cancelling_an_undo_midway_leaves_a_partially_undone_batch_and_frees_the_writer() {
    let e = cancelling_env("restore");
    let sel = scan_and_select(&e);
    let r = e.core.apply(&sel).unwrap();
    assert_eq!((r.done, r.cancelled), (2, false));
    let u = e.core.undo(r.batch_id).unwrap();
    assert_eq!(u.restored, 1, "hủy sau khi khôi phục một tệp");
    let h = e.core.history().unwrap();
    assert_eq!(h.batches[0].status, "partially_undone");
    // writer released: the rest can be undone by a second undo
    assert_eq!(e.core.undo(r.batch_id).unwrap().restored, 1);
    assert_eq!(e.core.history().unwrap().batches[0].status, "undone");
}

// ---------------------------------------------------------------- m5: progress throttle

fn prog(phase: &str, seen: u64) -> ScanEvent {
    ScanEvent::Progress(ProgressDto {
        done: 0,
        total: 0,
        phase: phase.into(),
        files_seen: seen,
        files_hashed: 0,
        errors: 0,
    })
}

fn throttle_fixture() -> (Emit, Log, Arc<Mutex<std::time::Instant>>) {
    let now = Arc::new(Mutex::new(std::time::Instant::now()));
    let n2 = now.clone();
    let (sink, log) = collector();
    let emit = throttled(
        std::time::Duration::from_millis(50),
        Arc::new(move || *n2.lock().unwrap()),
        sink,
    );
    (emit, log, now)
}

fn seen_of(log: &Log) -> Vec<u64> {
    log.lock()
        .unwrap()
        .iter()
        .map(|e| match e {
            ScanEvent::Progress(p) => p.files_seen,
            _ => u64::MAX,
        })
        .collect()
}

#[test]
fn throttle_limits_progress_to_one_per_interval_but_keeps_the_latest_for_the_end() {
    let (emit, log, now) = throttle_fixture();
    for i in 1..=100 {
        emit(prog("scanning", i));
    }
    assert_eq!(seen_of(&log), vec![1], "cùng một thời điểm: chỉ sự kiện đầu qua");
    *now.lock().unwrap() += std::time::Duration::from_millis(49);
    emit(prog("scanning", 101));
    assert_eq!(seen_of(&log), vec![1]);
    *now.lock().unwrap() += std::time::Duration::from_millis(1);
    emit(prog("scanning", 102));
    assert_eq!(seen_of(&log), vec![1, 102], "đủ 50 ms: phát bản mới nhất");
    // two more are swallowed, then the terminal event flushes the last one first
    emit(prog("scanning", 103));
    emit(prog("scanning", 104));
    emit(ScanEvent::Failed(bo_core::service::ErrorDto::new("x", "y")));
    assert_eq!(seen_of(&log), vec![1, 102, 104, u64::MAX]);
}

#[test]
fn throttle_never_delays_a_phase_change_and_never_drops_the_terminal_event() {
    let (emit, log, _now) = throttle_fixture();
    emit(prog("scanning", 1));
    emit(prog("scanning", 2));
    emit(prog("hashing", 3));
    assert_eq!(seen_of(&log), vec![1, 3], "đổi giai đoạn được phát ngay");
    emit(ScanEvent::Failed(bo_core::service::ErrorDto::new("x", "y")));
    assert_eq!(
        seen_of(&log),
        vec![1, 3, u64::MAX],
        "không có tiến trình treo thì không phát thêm"
    );
}

#[test]
fn throttled_emitter_still_delivers_the_finished_event_of_a_real_scan() {
    let e = env();
    let (sink, log) = collector();
    let emit = throttled(
        std::time::Duration::from_millis(50),
        Arc::new(std::time::Instant::now),
        sink,
    );
    e.core.scan_start(roots(&e), vec![], emit).unwrap();
    e.core.wait_scan();
    assert!(matches!(log.lock().unwrap().last().unwrap(), ScanEvent::Finished(_)));
}

#[test]
fn watcher_marks_unplugged_folders_offline_and_forget_root_cleans_them() {
    use bo_app::core::WatchOutcome::*;
    use std::time::{Duration, Instant};
    let e = env();
    let second = e.tmp.path().join("drive3");
    w(&second, "x.bin", b"on the other drive");
    let both = vec![
        e.root.to_string_lossy().into_owned(),
        second.to_string_lossy().into_owned(),
    ];
    let (emit, _log) = collector();
    e.core.scan_start(both, vec![], emit.clone()).unwrap();
    e.core.wait_scan();
    watch_on(&e, 5);
    assert!(e.core.roots().unwrap().iter().all(|r| r.online));
    let away = e.tmp.path().join("drive3_away");
    fs::rename(&second, &away).unwrap();
    let due = Instant::now() + Duration::from_secs(10 * 60);
    // only the watcher runs: it must record the folder that is gone
    assert_eq!(e.core.watch_tick(due, emit.clone()).unwrap(), Started);
    e.core.wait_scan();
    let roots = e.core.roots().unwrap();
    let ghost = roots
        .iter()
        .find(|r| !r.online)
        .expect("watcher marked the root offline");
    assert_eq!(roots.iter().filter(|r| r.online).count(), 1);
    // forget it (the other folder stays; disk untouched)
    assert_eq!(
        e.core
            .forget_root(roots.iter().find(|r| r.online).unwrap().id)
            .unwrap_err()
            .code,
        "root_online"
    );
    e.core.forget_root(ghost.id).unwrap();
    assert_eq!(e.core.roots().unwrap().len(), 1);
    assert!(away.join("x.bin").exists());
    // when every remembered folder is gone, the tick still records it
    let moved = e.tmp.path().join("lib_away2");
    fs::rename(&e.root, &moved).unwrap();
    assert_eq!(
        e.core.watch_tick(due + Duration::from_secs(3600), emit).unwrap(),
        Offline
    );
    assert!(e.core.roots().unwrap().iter().all(|r| !r.online));
    fs::rename(&moved, &e.root).unwrap();
}
