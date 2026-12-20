//! Review fixes (apply side): system folders guard every destination (R8), undo of a batch that
//! never did anything ends `nothing_done` (R9), Cancel is felt while a keeper is hashed (R10).
//! Nothing here reads the machine's environment or TEMP location to decide a result.

use std::fs;
use std::io::{self, Read};
use std::os::windows::ffi::OsStrExt;
use std::sync::Arc;

use bo_core::control::ScanControl;
use bo_core::executor::undo;
use bo_core::hasher::full_reader_ctl;
use bo_core::service::{MoveToDto, Service};
use bo_core::store::Store;
use bo_core::sysdirs::{fold, system_dirs_from, under_system_dir};
use bo_core::testing::DirRecycler;
use windows_sys::Win32::Storage::FileSystem::GetShortPathNameW;

// ---------------------------------------------------------------- R8: system folders

fn fake_env(v: &str) -> Option<String> {
    match v {
        "SystemRoot" | "windir" => Some(r"Z:\Win".into()),
        "ProgramFiles" => Some(r"Z:\Prog Files".into()),
        "ProgramData" => Some(r"Z:\PData".into()),
        "COMPUTERNAME" => Some("MYPC".into()),
        _ => None,
    }
}

fn under(path: &str) -> bool {
    under_system_dir(path, &system_dirs_from(&fake_env), Some("MYPC"))
}

#[test]
fn system_dirs_come_from_the_injected_environment() {
    let dirs = system_dirs_from(&fake_env);
    assert!(dirs.contains(&r"z:\win".to_string()) && dirs.contains(&r"z:\prog files".to_string()));
    assert!(dirs.contains(&r"c:\windows".to_string()), "fallback is always there");
}

#[test]
fn other_spellings_of_a_system_folder_are_still_inside_it() {
    for bad in [
        r"Z:\Win",
        r"z:/win/x",
        r"Z:\WIN.\a.pdf",     // trailing dot
        r"Z:\Win \a.pdf",     // trailing space
        r"Z:\Win...\a.pdf",   // several dots
        r"Z:\Prog Files\.\a", // dot segment
        r"Z:\Other\..\Win\a", // parent segment
        r"\\localhost\z$\Win\a.pdf",
        r"\\LOCALHOST\Z$\Prog Files",
        r"\\127.0.0.1\z$\PData\x",
        r"\\mypc\z$\win\x", // the computer's own name
        r"\\.\Z:\Win\a.pdf",
        r"\\?\UNC\localhost\z$\Win\a.pdf",
        r"C:\Windows\System32",
        r"\\localhost\c$\Windows\a.pdf",
        r"\\localhost\admin$\a.pdf",
    ] {
        assert!(under(bad), "{bad} -> {}", fold(bad, Some("MYPC")));
    }
}

#[test]
fn look_alike_names_and_other_machines_are_not_system_folders() {
    for ok in [
        r"Z:\Winter\a.pdf",
        r"Z:\Win2",
        r"Z:\Other\Win",
        r"Z:\",
        r"\\server\z$\Win\a.pdf", // another machine
        r"\\localhost\share\Win",
        r"C:\Windows2\x",
    ] {
        assert!(!under(ok), "{ok}");
    }
}

fn short_name(p: &std::path::Path) -> Option<String> {
    let src: Vec<u16> = p.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut buf = vec![0u16; 1024];
    // SAFETY: `src` is NUL-terminated and `buf` is a valid writable buffer of the stated length.
    let n = unsafe { GetShortPathNameW(src.as_ptr(), buf.as_mut_ptr(), buf.len() as u32) } as usize;
    (n > 0 && n <= buf.len()).then(|| String::from_utf16_lossy(&buf[..n]))
}

#[test]
fn an_8_3_short_name_of_a_system_folder_is_recognised() {
    let tmp = tempfile::tempdir().unwrap();
    let long = tmp.path().join("Program Files Replacement");
    fs::create_dir_all(long.join("Sub")).unwrap();
    let Some(short) = short_name(&long) else { return };
    if !short.contains('~') {
        return; // 8.3 names are switched off on this volume: nothing to check
    }
    let system = vec![fold(&long.to_string_lossy(), None)];
    assert!(under_system_dir(&short, &system, None), "{short}");
    assert!(under_system_dir(&format!(r"{short}\Sub\new.pdf"), &system, None));
    assert!(under_system_dir(
        &format!(r"{short}\not-yet-created\a.pdf"),
        &system,
        None
    ));
    assert!(!under_system_dir(&tmp.path().to_string_lossy(), &system, None));
}

fn service() -> (tempfile::TempDir, Service) {
    let tmp = tempfile::tempdir().unwrap();
    let bin = DirRecycler::new(tmp.path().join("bin")).unwrap();
    let svc = Service::new(tmp.path().join("bo.db"), Arc::new(bin));
    (tmp, svc)
}

#[test]
fn exact_destinations_in_system_folders_are_refused_by_preview_and_apply() {
    let (_tmp, svc) = service();
    for bad in [
        r"C:\Windows\a.pdf",
        r"c:/windows/system32/a.pdf",
        r"C:\Windows.\a.pdf",
        r"\\localhost\c$\Windows\a.pdf",
        r"\\127.0.0.1\C$\WINDOWS\System32\a.pdf",
    ] {
        let items = [MoveToDto {
            file_id: 1,
            to: bad.into(),
        }];
        let e = svc.preview_move_to(&items).unwrap_err();
        assert_eq!(e.code, "dest_system_dir", "{bad}");
        assert!(
            !e.message.contains('\\') && !e.message.contains(':'),
            "no path in the message"
        );
        assert_eq!(
            svc.apply_move_to(&items, &ScanControl::new()).unwrap_err().code,
            "dest_system_dir",
            "{bad}"
        );
    }
}

// ---------------------------------------------------------------- R9: nothing done

fn batch(store: &Store, kind: &str, status: &str, states: &[&str]) -> i64 {
    let c = store.conn();
    c.execute("INSERT INTO batches (created_at, status) VALUES ('1', ?1)", [status])
        .unwrap();
    let id = c.last_insert_rowid();
    for (i, st) in states.iter().enumerate() {
        c.execute(
            "INSERT INTO ops (batch_id, seq, kind, path, dest, pre_size, pre_mtime, state)
             VALUES (?1, ?2, ?3, ?4, ?5, 1, 1, ?6)",
            rusqlite::params![
                id,
                i as i64,
                kind,
                format!(r"Z:\gone\src{i}.pdf"),
                format!(r"Z:\gone\dst{i}.pdf"),
                st
            ],
        )
        .unwrap();
    }
    id
}

fn status(store: &Store, id: i64) -> String {
    store
        .conn()
        .query_row("SELECT status FROM batches WHERE id = ?1", [id], |r| r.get(0))
        .unwrap()
}

fn op_states(store: &Store, id: i64) -> Vec<(String, Option<String>)> {
    let mut st = store
        .conn()
        .prepare("SELECT state, reason FROM ops WHERE batch_id = ?1 ORDER BY seq")
        .unwrap();
    st.query_map([id], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn undoing_an_interrupted_or_cancelled_batch_with_nothing_done_is_nothing_done() {
    let tmp = tempfile::tempdir().unwrap();
    let rec = DirRecycler::new(tmp.path().join("bin")).unwrap();
    let mut store = Store::open(&tmp.path().join("bo.db")).unwrap();
    for kind in ["delete", "move"] {
        for before in ["interrupted", "cancelled"] {
            let id = batch(&store, kind, before, &["pending", "pending"]);
            let u = undo(&mut store, id, &rec).unwrap();
            assert_eq!((u.restored, u.skipped), (0, 0));
            assert_eq!(status(&store, id), "nothing_done", "{kind} {before}");
            assert!(
                op_states(&store, id)
                    .iter()
                    .all(|(s, r)| s == "skipped" && r.as_deref() == Some("not_run"))
            );
        }
    }
}

#[test]
fn nothing_done_batch_is_refused_by_the_service_as_nothing_to_undo() {
    let (tmp, svc) = service();
    let store = Store::open(&tmp.path().join("bo.db")).unwrap();
    let id = batch(&store, "delete", "interrupted", &["pending"]);
    svc.undo(id).unwrap();
    assert_eq!(status(&store, id), "nothing_done");
    assert_eq!(svc.undo(id).unwrap_err().code, "nothing_to_undo");
}

#[test]
fn undo_twice_still_works_while_done_ops_remain() {
    let tmp = tempfile::tempdir().unwrap();
    let rec = DirRecycler::new(tmp.path().join("bin")).unwrap();
    let mut store = Store::open(&tmp.path().join("bo.db")).unwrap();
    for kind in ["delete", "move"] {
        // one op was done (and cannot be put back from here), one never ran
        let id = batch(&store, kind, "interrupted", &["done", "pending"]);
        undo(&mut store, id, &rec).unwrap();
        assert_eq!(status(&store, id), "partially_undone", "{kind}");
        assert_eq!(op_states(&store, id)[1].0, "skipped");
        undo(&mut store, id, &rec).unwrap();
        assert_eq!(status(&store, id), "partially_undone", "{kind}: second undo");
    }
}

// ---------------------------------------------------------------- R10: cancel while hashing

/// Endless zeros; cancels `ctl` once `cancel_after` reads were served.
struct Zeros<'a> {
    ctl: &'a ScanControl,
    reads: usize,
    cancel_after: usize,
}

impl Read for Zeros<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.reads += 1;
        if self.reads == self.cancel_after {
            self.ctl.cancel();
        }
        buf.fill(0);
        Ok(buf.len())
    }
}

#[test]
fn hashing_a_keeper_stops_at_once_when_cancelled() {
    let ctl = ScanControl::new();
    let mut r = Zeros {
        ctl: &ctl,
        reads: 0,
        cancel_after: 3,
    };
    let e = full_reader_ctl(&mut r, &ctl).unwrap_err();
    assert_eq!(e.kind(), io::ErrorKind::Interrupted);
    assert!(
        r.reads <= 4,
        "stopped within a chunk of the cancel, read {} chunks",
        r.reads
    );
}

#[test]
fn uncancelled_hash_equals_the_plain_hash() {
    let data = vec![7u8; 3_000_000];
    let ctl = ScanControl::new();
    let h = full_reader_ctl(&mut &data[..], &ctl).unwrap();
    assert_eq!(h, *blake3::hash(&data).as_bytes());
}
