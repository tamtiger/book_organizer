//! End to end on the generated fixture: scan, hash, group, apply with the real Recycle Bin on a
//! temp copy, undo, and compare every restored file with the SHA-256 in `expected.json`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use bo_core::control::ScanControl;
use bo_core::dedupe::{Group, exact_groups};
use bo_core::executor::{Recycler, apply, undo};
use bo_core::hasher::hash_pending;
use bo_core::planner::{Selection, plan};
use bo_core::recycle::{WinRecycler, caps_for};
use bo_core::scanner::{ScanOptions, scan};
use bo_core::store::Store;
use serde_json::Value;
use sha2::{Digest, Sha256};

/// On drop (also after a failed assertion) remove bin entries this test created.
struct BinCleanup(PathBuf);

impl Drop for BinCleanup {
    fn drop(&mut self) {
        let Ok(store) = Store::open(&self.0) else { return };
        let Ok(mut st) = store
            .conn()
            .prepare("SELECT path, pre_size FROM ops WHERE state IN ('done','undo_skipped')")
        else {
            return;
        };
        let rows: Vec<(String, i64)> = st
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .map(|it| it.filter_map(|x| x.ok()).collect())
            .unwrap_or_default();
        for (p, size) in rows {
            if let Some(e) = WinRecycler.locate(&p, size as u64) {
                let _ = fs::remove_file(e.data_path);
                if let Some(i) = e.info_path {
                    let _ = fs::remove_file(i);
                }
            }
        }
    }
}

fn sha256(p: &Path) -> String {
    let mut h = Sha256::new();
    h.update(fs::read(p).unwrap());
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap()
        .to_path_buf()
}

fn case<'a>(expected: &'a Value, group: &str) -> &'a Value {
    expected["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["group"] == group)
        .unwrap()
}

fn files_of(c: &Value, fx: &Path) -> Vec<(PathBuf, String, i64)> {
    c["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            let rel = f["path"].as_str().unwrap().replace('/', "\\");
            (
                fx.join(rel),
                f["sha256"].as_str().unwrap().to_string(),
                f["size"].as_i64().unwrap(),
            )
        })
        .collect()
}

fn group_with<'a>(groups: &'a [Group], path: &Path) -> Option<&'a Group> {
    let p = path.to_string_lossy().to_lowercase();
    groups
        .iter()
        .find(|g| g.members.iter().any(|m| m.path.to_lowercase() == p))
}

#[test]
fn fixture_scan_group_apply_and_undo_round_trip() {
    let tmp = tempfile::tempdir().unwrap();
    let fx = tmp.path().join("fx");
    fs::create_dir(&fx).unwrap();
    let out = Command::new("python")
        .arg("-B")
        .arg(repo_root().join("tools/fixtures/generate.py"))
        .arg(&fx)
        .args(["--bulk", "30"])
        .output()
        .expect("không chạy được python");
    assert!(out.status.success(), "generate.py thất bại");
    let expected: Value = serde_json::from_slice(&fs::read(fx.join("expected.json")).unwrap()).unwrap();

    let db = tmp.path().join("bo.db");
    let _cleanup = BinCleanup(db.clone());
    let mut store = Store::open(&db).unwrap();
    let ctl = ScanControl::new();
    scan(
        &mut store,
        std::slice::from_ref(&fx),
        &ScanOptions::default(),
        &ctl,
        &mut |_| {},
    )
    .unwrap();
    hash_pending(&mut store, &ctl, &mut |_| {}).unwrap();
    let groups = exact_groups(&store).unwrap();

    // exact_dup: one group with all 3 files, keeper = keep_oldest
    let dup = case(&expected, "exact_dup");
    let dup_files = files_of(dup, &fx);
    let g = group_with(&groups, &dup_files[0].0).expect("exact_dup phải thành nhóm");
    assert_eq!(g.members.len(), dup_files.len());
    let keep_rel = dup["expect"]["keep_oldest"].as_str().unwrap().replace('/', "\\");
    assert_eq!(
        g.members[g.keep].path.to_lowercase(),
        fx.join(keep_rel).to_string_lossy().to_lowercase()
    );

    // unicode_names: byte-different names, one group
    let uni = files_of(case(&expected, "unicode_names"), &fx);
    let ug = group_with(&groups, &uni[0].0).expect("unicode_names phải thành nhóm");
    assert!(
        ug.members
            .iter()
            .any(|m| m.path.to_lowercase() == uni[1].0.to_string_lossy().to_lowercase())
    );

    // same size/different content, empty files and hardlink pair never form a group together
    for name in ["same_size_diff_content", "empty_files", "hardlink"] {
        let fs_ = files_of(case(&expected, name), &fx);
        if let Some(g) = group_with(&groups, &fs_[0].0) {
            let both = g
                .members
                .iter()
                .filter(|m| {
                    fs_.iter()
                        .any(|f| f.0.to_string_lossy().to_lowercase() == m.path.to_lowercase())
                })
                .count();
            assert!(both < 2, "{name}: không được nhóm các file này với nhau");
        }
    }

    // apply the suggested plan (delete everything but the keeper) with the real bin
    let sels: Vec<Selection> = groups
        .iter()
        .map(|g| Selection {
            group_hash: g.hash.clone(),
            delete: g
                .members
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != g.keep)
                .map(|(_, m)| m.file_row_id)
                .collect(),
        })
        .collect();
    let p = plan(&groups, &sels, &caps_for(&store).unwrap()).unwrap();
    assert!(
        p.executable().count() > 0 && p.executable().count() == p.ops.len(),
        "không file nào bị chặn trên ổ cục bộ"
    );
    let victims: Vec<String> = p.ops.iter().map(|o| o.path.clone()).collect();
    eprintln!("e2e: groups={} victims={}", groups.len(), victims.len());
    let s = apply(&mut store, &p, &WinRecycler, &ctl).unwrap();
    assert_eq!((s.failed, s.skipped, s.done as usize), (0, 0, victims.len()));
    for v in &victims {
        assert!(!Path::new(v).exists(), "bản không giữ phải rời khỏi đĩa");
    }
    for g in &groups {
        assert!(Path::new(&g.members[g.keep].path).exists(), "bản giữ lại phải còn");
    }

    // undo: everything comes back with the original SHA-256
    let u = undo(&mut store, s.batch_id, &WinRecycler).unwrap();
    assert_eq!((u.restored as usize, u.skipped), (victims.len(), 0));
    let mut checked: BTreeMap<String, usize> = BTreeMap::new();
    for c in expected["cases"].as_array().unwrap() {
        if c["status"] != "created"
            || c["group"] == "junction"
            || c["group"] == "locked_file"
            || c["group"] == "offline_file"
        {
            continue;
        }
        for (path, sha, _) in files_of(c, &fx) {
            assert_eq!(sha256(&path), sha, "hash sau hoàn tác phải khớp expected.json");
            *checked.entry(c["group"].as_str().unwrap().to_string()).or_default() += 1;
        }
    }
    assert!(
        checked["exact_dup"] == 3 && checked["unicode_names"] == 2,
        "{checked:?}"
    );
}
