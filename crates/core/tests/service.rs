use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use bo_core::control::ScanControl;
use bo_core::executor::{BinEntry, Recycler, RestoreError};
use bo_core::service::{SelectionDto, Service};
use bo_core::store::Store;

/// Moves files into a private folder instead of the real Recycle Bin.
#[derive(Default)]
struct FakeBin {
    dir: PathBuf,
    entries: Mutex<Vec<(String, u64, PathBuf)>>,
}

impl Recycler for FakeBin {
    fn recycle(&self, path: &Path) -> io::Result<()> {
        let size = fs::metadata(path)?.len();
        let mut e = self.entries.lock().unwrap();
        let dest = self.dir.join(format!("R{}", e.len()));
        fs::rename(path, &dest)?;
        e.push((path.to_string_lossy().into_owned(), size, dest));
        Ok(())
    }
    fn locate(&self, p: &str, size: u64) -> Option<BinEntry> {
        self.entries
            .lock()
            .unwrap()
            .iter()
            .rev()
            .find(|(o, s, d)| o == p && *s == size && d.exists())
            .map(|(o, s, d)| BinEntry {
                original_path: o.clone(),
                size: *s,
                data_path: d.clone(),
                info_path: None,
            })
    }
    fn restore(&self, e: &BinEntry, to: &Path) -> Result<(), RestoreError> {
        if to.exists() {
            return Err(RestoreError::Occupied);
        }
        fs::rename(&e.data_path, to).map_err(|x| RestoreError::Io(x.to_string()))
    }
}

struct Env {
    _tmp: tempfile::TempDir,
    root: PathBuf,
    svc: Service,
}

fn w(root: &Path, name: &str, data: &[u8]) {
    let p = root.join(name);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, data).unwrap();
}

fn env() -> Env {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("lib");
    for n in ["a.bin", "sub/b.bin", "sub/c.bin"] {
        w(&root, n, &vec![1u8; 70_000]);
    }
    for n in ["d.bin", "e.bin"] {
        w(&root, n, &vec![2u8; 9_000]);
    }
    w(&root, "unique.bin", b"alone");
    let bin = tmp.path().join("bin");
    fs::create_dir_all(&bin).unwrap();
    let svc = bo_core::testing::with_test_extensions(Service::new(
        tmp.path().join("bo.db"),
        Arc::new(FakeBin {
            dir: bin,
            ..Default::default()
        }),
    ));
    Env { _tmp: tmp, root, svc }
}

fn scan(e: &Env) -> bo_core::service::ScanResultDto {
    e.svc
        .scan(std::slice::from_ref(&e.root), &[], &ScanControl::new(), &mut |_| {})
        .unwrap()
}

fn suggested(e: &Env) -> Vec<SelectionDto> {
    e.svc
        .groups()
        .unwrap()
        .iter()
        .map(|g| SelectionDto {
            group_id: g.id.clone(),
            delete_ids: g
                .members
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != g.keep_index)
                .map(|(_, m)| m.id)
                .collect(),
        })
        .collect()
}

#[test]
fn scan_reports_progress_and_groups_list_the_duplicates() {
    let e = env();
    let mut seen = vec![];
    let r = e
        .svc
        .scan(std::slice::from_ref(&e.root), &[], &ScanControl::new(), &mut |p| {
            seen.push((p.phase.clone(), p.files_seen))
        })
        .unwrap();
    assert_eq!((r.status.as_str(), r.files_seen, r.errors), ("completed", 6, 0));
    assert!(seen.iter().any(|(ph, _)| ph == "scanning") && seen.iter().any(|(ph, _)| ph == "hashing"));
    assert!(seen.windows(2).all(|w| w[0].1 <= w[1].1), "{seen:?}");
    let gs = e.svc.groups().unwrap();
    assert_eq!(gs.len(), 2);
    let big = gs.iter().find(|g| g.size == 70_000).unwrap();
    assert_eq!(big.id.len(), 64);
    assert!(big.id.chars().all(|c| c.is_ascii_hexdigit()));
    assert_eq!(
        (big.members.len(), big.keep_index, big.reclaimable_bytes),
        (3, 0, 140_000)
    );
    assert!(!big.keep_reason.is_empty());
}

#[test]
fn groups_are_stable_across_calls_and_biggest_reclaim_first() {
    let e = env();
    scan(&e);
    let (a, b) = (e.svc.groups().unwrap(), e.svc.groups().unwrap());
    assert_eq!(
        a.iter().map(|g| g.id.clone()).collect::<Vec<_>>(),
        b.iter().map(|g| g.id.clone()).collect::<Vec<_>>()
    );
    assert!(a[0].reclaimable_bytes >= a[1].reclaimable_bytes);
}

#[test]
fn preview_counts_planned_ops_and_reclaimable_bytes() {
    let e = env();
    scan(&e);
    let sels = suggested(&e);
    let p = e.svc.preview(&sels).unwrap();
    assert_eq!(
        (p.planned_count, p.blocked_count, p.reclaimable_bytes),
        (3, 0, 2 * 70_000 + 9_000)
    );
}

#[test]
fn preview_error_codes() {
    let e = env();
    scan(&e);
    let gs = e.svc.groups().unwrap();
    let all: Vec<i64> = gs[0].members.iter().map(|m| m.id).collect();
    let err = e
        .svc
        .preview(&[SelectionDto {
            group_id: gs[0].id.clone(),
            delete_ids: all,
        }])
        .unwrap_err();
    assert_eq!(err.code, "would_delete_all_copies");
    let err = e
        .svc
        .preview(&[SelectionDto {
            group_id: "00".repeat(32),
            delete_ids: vec![1],
        }])
        .unwrap_err();
    assert_eq!(err.code, "unknown_group");
    let err = e
        .svc
        .preview(&[SelectionDto {
            group_id: gs[0].id.clone(),
            delete_ids: vec![gs[1].members[0].id],
        }])
        .unwrap_err();
    assert_eq!(err.code, "not_in_group");
    assert!(!err.message.contains('\\'), "{}", err.message);
}

#[test]
fn apply_removes_only_the_unkept_copies_then_history_and_undo_reflect_it() {
    let e = env();
    scan(&e);
    let sels = suggested(&e);
    let r = e.svc.apply(&sels, &ScanControl::new()).unwrap();
    assert_eq!(
        (r.done, r.skipped, r.failed, r.blocked, r.cancelled),
        (3, 0, 0, 0, false)
    );
    assert!(e.root.join("a.bin").exists() && !e.root.join("sub/b.bin").exists() && !e.root.join("sub/c.bin").exists());
    assert!(e.root.join("unique.bin").exists());

    let h = e.svc.history().unwrap();
    assert_eq!(h.batches.len(), 1);
    assert_eq!(
        (h.batches[0].id, h.batches[0].status.as_str(), h.batches[0].total),
        (r.batch_id, "done", 3)
    );
    assert_eq!(h.batches[0].counts["done"], 3);

    let u = e.svc.undo(r.batch_id).unwrap();
    assert_eq!((u.restored, u.skipped), (3, 0));
    assert_eq!(fs::read(e.root.join("sub/b.bin")).unwrap().len(), 70_000);
    assert_eq!(e.svc.history().unwrap().batches[0].status, "undone");
}

#[test]
fn apply_is_stateless_and_rechecks_the_selection() {
    let e = env();
    scan(&e);
    let gs = e.svc.groups().unwrap();
    let all: Vec<i64> = gs[0].members.iter().map(|m| m.id).collect();
    let err = e
        .svc
        .apply(
            &[SelectionDto {
                group_id: gs[0].id.clone(),
                delete_ids: all,
            }],
            &ScanControl::new(),
        )
        .unwrap_err();
    assert_eq!(err.code, "would_delete_all_copies");
    assert!(
        e.svc.history().unwrap().batches.is_empty(),
        "lựa chọn không hợp lệ thì không tạo lô"
    );
}

#[test]
fn cancelled_scan_reports_cancelled() {
    let e = env();
    let ctl = ScanControl::new();
    ctl.cancel();
    let r = e
        .svc
        .scan(std::slice::from_ref(&e.root), &[], &ctl, &mut |_| {})
        .unwrap();
    assert_eq!(r.status, "cancelled");
}

#[test]
fn scan_rejects_a_missing_root_without_leaking_the_path() {
    let e = env();
    let missing = e.root.join("no_such_secret_folder");
    let err = e
        .svc
        .scan(&[missing], &[], &ScanControl::new(), &mut |_| {})
        .unwrap_err();
    assert_eq!(err.code, "root_not_found");
    assert!(!err.message.contains("no_such_secret_folder"), "{}", err.message);
    let err = e.svc.scan(&[], &[], &ScanControl::new(), &mut |_| {}).unwrap_err();
    assert_eq!(err.code, "no_roots");
}

#[test]
fn recover_reconciles_a_batch_left_in_progress() {
    let e = env();
    scan(&e);
    let r = e.svc.apply(&suggested(&e), &ScanControl::new()).unwrap();
    // pretend the process died after the files were moved but before `done` was written
    let c = rusqlite::Connection::open(e._tmp.path().join("bo.db")).unwrap();
    c.execute("UPDATE ops SET state = 'in_progress' WHERE batch_id = ?1", [r.batch_id])
        .unwrap();
    drop(c);
    let rec = e.svc.recover().unwrap();
    assert_eq!((rec.done, rec.failed), (3, 0));
    assert_eq!(e.svc.history().unwrap().batches[0].status, "done");
}

fn add_similar(e: &Env) {
    w(&e.root, "Dune.epub", &vec![3u8; 40_000]);
    w(&e.root, "Dune.pdf", &vec![4u8; 90_000]);
    w(&e.root, "Atlas of Anatomy.pdf", &vec![5u8; 50_000]);
    w(&e.root, "atlas_of_anatomy (1).pdf", &vec![6u8; 51_000]);
}

#[test]
fn similar_groups_list_review_only_suspicions_with_reasons() {
    let e = env();
    add_similar(&e);
    scan(&e);
    let r = e.svc.similar_groups().unwrap();
    let kinds: Vec<&str> = r.groups.iter().map(|g| g.kind.as_str()).collect();
    assert!(kinds.contains(&"format") && kinds.contains(&"size"), "{kinds:?}");
    let format = r.groups.iter().find(|g| g.kind == "format").unwrap();
    assert!(format.keep_all && format.members.len() == 2);
    assert_eq!(format.members[0].ext, "epub", "định dạng ưu tiên đứng đầu");
    assert!(!format.reason.contains("C:\\") && !format.reason.is_empty());
    // exact duplicates (a/b/c.bin) are not suspicions
    assert!(
        r.groups
            .iter()
            .all(|g| g.members.iter().all(|m| !m.path.ends_with("a.bin")))
    );
}

#[test]
fn a_similar_group_can_never_be_applied_and_nothing_is_touched() {
    let e = env();
    add_similar(&e);
    scan(&e);
    let g = e.svc.similar_groups().unwrap().groups.remove(0);
    let sel = SelectionDto {
        group_id: g.id.clone(),
        delete_ids: vec![g.members[1].id],
    };
    assert_eq!(
        e.svc.preview(std::slice::from_ref(&sel)).unwrap_err().code,
        "unknown_group"
    );
    assert_eq!(
        e.svc.apply(&[sel], &ScanControl::new()).unwrap_err().code,
        "unknown_group"
    );
    assert!(g.members.iter().all(|m| Path::new(&m.path).exists()));
    assert!(e.svc.history().unwrap().batches.is_empty());
}

#[test]
fn dismissed_groups_stay_hidden_and_bad_ids_are_refused() {
    let e = env();
    add_similar(&e);
    scan(&e);
    let before = e.svc.similar_groups().unwrap().groups;
    let id = before[0].id.clone();
    e.svc.dismiss_similar(&id).unwrap();
    let after = e.svc.similar_groups().unwrap().groups;
    assert_eq!(after.len(), before.len() - 1);
    assert!(after.iter().all(|g| g.id != id));
    assert_eq!(e.svc.dismiss_similar("abcd").unwrap_err().code, "unknown_group");
    scan(&e); // rescan keeps the dismissal
    assert!(e.svc.similar_groups().unwrap().groups.iter().all(|g| g.id != id));
}

#[test]
fn settings_round_trip_and_invalid_values_are_rejected() {
    let e = env();
    let mut s = e.svc.settings().unwrap();
    assert_eq!(s.format_order, ["epub", "pdf", "mobi"]);
    s.preferred_roots = vec!["D:\\Library".into()];
    s.format_order = vec!["PDF".into(), "epub".into()];
    s.name_threshold = 0.9;
    s.size_pct = 5.0;
    s.max_block = 100;
    s.uncategorized_folders = vec![" Other ".into(), "SelfHelp".into()];
    s.prefer_scan_names = false;
    s.skip_project_folders = false;
    s.project_folders = vec![" MyProject ".into(), "Dual-Read".into()];
    let saved = e.svc.save_settings(&s).unwrap();
    assert_eq!(saved.format_order, ["pdf", "epub"], "chuẩn hóa chữ thường");
    assert_eq!(saved.uncategorized_folders, ["other", "selfhelp"]);
    assert!(!saved.prefer_scan_names);
    assert!(!saved.skip_project_folders);
    assert_eq!(saved.project_folders, ["myproject", "dual-read"]);
    assert_eq!(e.svc.settings().unwrap(), saved);
    for bad in [
        |s: &mut bo_core::settings::Settings| s.name_threshold = 0.2,
        |s: &mut bo_core::settings::Settings| s.name_threshold = f64::NAN,
        |s: &mut bo_core::settings::Settings| s.size_pct = 80.0,
        |s: &mut bo_core::settings::Settings| s.max_block = 1,
        |s: &mut bo_core::settings::Settings| s.format_order = vec!["p d f".into()],
        |s: &mut bo_core::settings::Settings| s.preferred_roots = vec!["  ".into()],
        |s: &mut bo_core::settings::Settings| s.uncategorized_folders = vec!["  ".into()],
        |s: &mut bo_core::settings::Settings| s.uncategorized_folders = vec!["a/b".into()],
        |s: &mut bo_core::settings::Settings| s.project_folders = vec!["  ".into()],
        |s: &mut bo_core::settings::Settings| s.project_folders = vec!["a/b".into()],
    ] {
        let mut t = saved.clone();
        bad(&mut t);
        assert_eq!(e.svc.save_settings(&t).unwrap_err().code, "bad_settings");
    }
    assert_eq!(e.svc.settings().unwrap(), saved, "giá trị sai không ghi đè");
}

#[test]
fn keep_settings_change_which_exact_copy_is_suggested() {
    let e = env();
    scan(&e);
    let before = e.svc.groups().unwrap();
    let g = before.iter().find(|g| g.members.len() == 3).unwrap();
    let last = g.members.last().unwrap().path.clone();
    let folder = Path::new(&last).parent().unwrap().to_string_lossy().into_owned();
    let mut s = e.svc.settings().unwrap();
    s.preferred_roots = vec![folder.clone()];
    e.svc.save_settings(&s).unwrap();
    let after = e.svc.groups().unwrap();
    let g2 = after.iter().find(|x| x.id == g.id).unwrap();
    let keeper = &g2.members[g2.keep_index].path;
    assert!(
        keeper.starts_with(&folder),
        "bản trong thư mục ưu tiên phải được giữ: {keeper}"
    );
    assert_eq!(g2.keep_details.len(), g2.members.len());
    let kept = g2
        .keep_details
        .iter()
        .find(|d| d.member_id == g2.members[g2.keep_index].id)
        .unwrap();
    assert_eq!(kept.rank, 0);
    assert_eq!(kept.summary, "Được đề xuất giữ");
    assert!(kept.factors.iter().any(|f| f == "Thư mục ưu tiên"));
    let other = g2.keep_details.iter().find(|d| d.member_id != kept.member_id).unwrap();
    assert_eq!(other.rank, 1);
    assert!(!other.summary.is_empty());
}

#[test]
fn scan_reads_metadata_after_hashing_and_reports_counts() {
    let e = env();
    w(&e.root, "Clean Code - Robert Martin (2008).bin", b"not a known format");
    let mut phases = vec![];
    let r = e
        .svc
        .scan(std::slice::from_ref(&e.root), &[], &ScanControl::new(), &mut |p| {
            phases.push(p.phase.clone())
        })
        .unwrap();
    assert_eq!(
        r.metadata_read, 7,
        "mọi file ok đều có dòng metadata (ít nhất từ tên file)"
    );
    assert_eq!(r.scan_pdfs, 0);
    let first_reading = phases
        .iter()
        .position(|p| p == "reading")
        .expect("có giai đoạn reading");
    let last_hashing = phases.iter().rposition(|p| p == "hashing").unwrap();
    assert!(
        first_reading > last_hashing && phases.last().unwrap() == "done",
        "{phases:?}"
    );
    // a second scan changes nothing, so nothing is read again
    assert_eq!(scan(&e).metadata_read, 0);
}

#[test]
fn history_tells_renames_from_moves_and_lists_the_files_of_a_batch() {
    let e = env();
    scan(&e);
    let root = e.root.to_string_lossy().into_owned();
    let store = Store::open(&e._tmp.path().join("bo.db")).unwrap();
    let c = store.conn();
    // batches as older versions wrote them: a rename is a 'move' inside one folder
    c.execute_batch("INSERT INTO batches (id, created_at, status) VALUES (1, 1, 'done'), (2, 2, 'done')")
        .unwrap();
    let add = |batch: i64, seq: i64, from: &str, to: &str| {
        c.execute(
            "INSERT INTO ops (batch_id, seq, kind, path, dest, pre_size, pre_mtime, state) VALUES (?1, ?2, 'move', ?3, ?4, 1, 1, 'done')",
            rusqlite::params![batch, seq, format!("{root}\\{from}"), format!("{root}\\{to}")],
        )
        .unwrap();
    };
    add(1, 0, "a.bin", "a.bo-swap-1");
    add(1, 1, "d.bin", "a.bin");
    add(1, 2, "a.bo-swap-1", "d.bin");
    add(2, 0, "e.bin", "sub\\e.bin");

    let h = e.svc.history().unwrap().batches;
    // two files swapped names: the parking step is not a third file
    assert_eq!((h[1].total, h[1].counts.get("done")), (2, Some(&2)));
    assert_eq!(
        h.iter().map(|b| (b.id, b.kind.as_str())).collect::<Vec<_>>(),
        [(2, "move"), (1, "rename")]
    );

    let files = e.svc.batch_files(1).unwrap();
    let names: Vec<(String, String)> = files
        .iter()
        .map(|f| {
            let short = |p: &str| p.rsplit('\\').next().unwrap().to_string();
            (short(&f.from), short(f.to.as_deref().unwrap()))
        })
        .collect();
    // the temporary name used to swap two files is not shown
    assert_eq!(
        names,
        [("d.bin".into(), "a.bin".into()), ("a.bin".into(), "d.bin".into())]
    );
    assert!(files.iter().all(|f| f.state == "done"));
}

#[test]
fn scan_progress_counts_each_phase_against_its_total() {
    let e = env();
    let mut seen: Vec<(String, u64, u64)> = Vec::new();
    e.svc
        .scan(std::slice::from_ref(&e.root), &[], &ScanControl::new(), &mut |p| {
            seen.push((p.phase.clone(), p.done, p.total))
        })
        .unwrap();
    for phase in ["hashing", "comparing", "reading"] {
        let of_phase: Vec<_> = seen.iter().filter(|s| s.0 == phase && s.2 > 0).collect();
        let last = of_phase.last().unwrap_or_else(|| panic!("no {phase} totals: {seen:?}"));
        assert_eq!(last.1, last.2, "{phase} ends at its total: {seen:?}");
        assert!(of_phase.iter().all(|s| s.1 <= s.2));
    }
}

#[test]
fn a_root_that_is_missing_or_a_file_is_refused_when_it_is_added() {
    let e = env();
    let svc = &e.svc;
    svc.check_root(&e.root.to_string_lossy()).unwrap();
    assert_eq!(
        svc.check_root(&e.root.join("nope").to_string_lossy()).unwrap_err().code,
        "root_missing"
    );
    assert_eq!(
        svc.check_root(&e.root.join("a.bin").to_string_lossy())
            .unwrap_err()
            .code,
        "root_is_file"
    );
}
