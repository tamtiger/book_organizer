use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use bo_core::control::ScanControl;
use bo_core::scanner::{FLAG_CLOUD_ONLY, FLAG_REPARSE, RunStatus, ScanOptions, scan};
use bo_core::store::Store;
use unicode_normalization::UnicodeNormalization;

struct Row {
    path: String,
    name_nfc: String,
    size: i64,
    ext: String,
    volume_id: Option<String>,
    file_id: Option<String>,
    link_count: i64,
    flags: i64,
    status: String,
    reason: Option<String>,
}

fn rows(store: &Store) -> Vec<Row> {
    let mut st = store
        .conn()
        .prepare("SELECT path,name_nfc,size,ext,volume_id,file_id,link_count,flags,status,error_reason FROM files ORDER BY path")
        .unwrap();
    st.query_map([], |r| {
        Ok(Row {
            path: r.get(0)?,
            name_nfc: r.get(1)?,
            size: r.get(2)?,
            ext: r.get(3)?,
            volume_id: r.get(4)?,
            file_id: r.get(5)?,
            link_count: r.get(6)?,
            flags: r.get(7)?,
            status: r.get(8)?,
            reason: r.get(9)?,
        })
    })
    .unwrap()
    .map(Result::unwrap)
    .collect()
}

fn find<'a>(rows: &'a [Row], suffix: &str) -> &'a Row {
    rows.iter()
        .find(|r| r.path.ends_with(suffix))
        .unwrap_or_else(|| panic!("không thấy {suffix}"))
}

fn ext(p: &Path) -> PathBuf {
    PathBuf::from(format!("\\\\?\\{}", p.display()))
}

fn run_scan(store: &mut Store, root: &Path, excludes: &[&str]) -> bo_core::scanner::ScanSummary {
    let opts = ScanOptions {
        excludes: excludes.iter().map(|s| s.to_string()).collect(),
        ..Default::default()
    };
    scan(store, &[root.to_path_buf()], &opts, &ScanControl::new(), &mut |_| {}).unwrap()
}

fn snapshot(root: &Path) -> Vec<(String, u64, std::time::SystemTime)> {
    let mut out = vec![];
    let mut stack = vec![root.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in fs::read_dir(ext(&d)).unwrap() {
            let e = e.unwrap();
            let m = e.metadata().unwrap();
            let p = d.join(e.file_name());
            // NTFS updates a directory's mtime lazily, so only files carry size and mtime.
            let (len, mtime) = if m.is_dir() {
                (0, std::time::UNIX_EPOCH)
            } else {
                (m.len(), m.modified().unwrap())
            };
            out.push((p.display().to_string(), len, mtime));
            if m.is_dir() {
                stack.push(p);
            }
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

#[test]
fn records_size_ext_identity_and_hardlinks() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    fs::create_dir(r.join("a")).unwrap();
    fs::write(r.join("a").join("Book1.PDF"), b"0123456789").unwrap();
    fs::write(r.join("a").join("orig.bin"), b"hardlinked").unwrap();
    fs::hard_link(r.join("a").join("orig.bin"), r.join("a").join("link.bin")).unwrap();
    let mut store = Store::open_in_memory().unwrap();
    let s = run_scan(&mut store, r, &[]);
    assert_eq!(s.status, RunStatus::Completed);
    let rows = rows(&store);
    let b = find(&rows, "Book1.PDF");
    assert_eq!((b.size, b.ext.as_str(), b.link_count), (10, "pdf", 1));
    assert!(b.volume_id.is_some() && b.file_id.as_deref().is_some_and(|f| f != "0000000000000000"));
    let (o, l) = (find(&rows, "orig.bin"), find(&rows, "link.bin"));
    assert_eq!((&o.volume_id, &o.file_id), (&l.volume_id, &l.file_id));
    assert_eq!((o.link_count, l.link_count), (2, 2));
    assert_ne!(b.file_id, o.file_id);
}

#[test]
fn junction_is_not_followed_and_is_flagged_reparse() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    fs::create_dir(r.join("real")).unwrap();
    fs::write(r.join("real").join("inside.pdf"), b"x").unwrap();
    let out = Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .arg(r.join("jn"))
        .arg(r.join("real"))
        .output()
        .unwrap();
    assert!(out.status.success(), "mklink thất bại");
    let mut store = Store::open_in_memory().unwrap();
    run_scan(&mut store, r, &[]);
    let rows = rows(&store);
    assert!(
        rows.iter().all(|x| !x.path.contains("jn\\inside.pdf")),
        "không được đi theo junction"
    );
    assert_eq!(rows.iter().filter(|x| x.path.ends_with("inside.pdf")).count(), 1);
    assert_ne!(find(&rows, "jn").flags & FLAG_REPARSE as i64, 0);
}

#[test]
fn offline_file_is_flagged_cloud_only() {
    let dir = tempfile::tempdir().unwrap();
    let f = dir.path().join("cloud.pdf");
    fs::write(&f, b"data").unwrap();
    let wide: Vec<u16> = f.as_os_str().encode_wide().chain(Some(0)).collect();
    assert_ne!(
        unsafe { windows_sys::Win32::Storage::FileSystem::SetFileAttributesW(wide.as_ptr(), 0x20 | 0x1000) },
        0
    );
    let mut store = Store::open_in_memory().unwrap();
    run_scan(&mut store, dir.path(), &[]);
    let rows = rows(&store);
    assert_ne!(find(&rows, "cloud.pdf").flags & FLAG_CLOUD_ONLY as i64, 0);
}

#[test]
fn locked_file_is_an_error_row_and_the_scan_still_completes() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    fs::write(r.join("ok.pdf"), b"fine").unwrap();
    fs::write(r.join("locked.pdf"), b"busy").unwrap();
    let _hold = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(r.join("locked.pdf"))
        .unwrap();
    let mut store = Store::open_in_memory().unwrap();
    let s = run_scan(&mut store, r, &[]);
    assert_eq!(s.status, RunStatus::Completed);
    assert_eq!(s.errors, 1);
    let rows = rows(&store);
    let l = find(&rows, "locked.pdf");
    assert_eq!((l.status.as_str(), l.reason.as_deref()), ("error", Some("locked")));
    assert_eq!(find(&rows, "ok.pdf").status, "ok");
}

#[test]
fn long_paths_and_nfd_names_are_scanned_and_nfc_normalised() {
    let dir = tempfile::tempdir().unwrap();
    let mut deep = dir.path().to_path_buf();
    for i in 0..7 {
        deep = deep.join(format!("{}{i}", "d".repeat(40)));
    }
    assert!(deep.display().to_string().len() > 260);
    fs::create_dir_all(ext(&deep)).unwrap();
    fs::write(ext(&deep.join("deep.pdf")), b"deep").unwrap();
    let nfd: String = "Lập trình.pdf".nfd().collect();
    let nfc: String = "Lập trình.pdf".nfc().collect();
    assert_ne!(nfd, nfc);
    fs::write(dir.path().join(&nfd), b"viet").unwrap();
    let mut store = Store::open_in_memory().unwrap();
    run_scan(&mut store, dir.path(), &[]);
    let rows = rows(&store);
    assert_eq!(find(&rows, "deep.pdf").status, "ok");
    let v = rows.iter().find(|r| r.name_nfc == nfc).expect("name_nfc phải là NFC");
    assert_eq!(v.size, 4);
}

#[test]
fn default_and_user_excludes_are_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    for d in ["$RECYCLE.BIN", "System Volume Information", "skipme", "keep"] {
        fs::create_dir(r.join(d)).unwrap();
        fs::write(r.join(d).join("f.pdf"), b"x").unwrap();
    }
    fs::write(r.join("keep").join("junk.tmp"), b"x").unwrap();
    let mut store = Store::open_in_memory().unwrap();
    run_scan(&mut store, r, &["skipme/**", "**/*.tmp"]);
    let paths: Vec<String> = rows(&store).into_iter().map(|x| x.path).collect();
    assert_eq!(paths.len(), 1, "{paths:?}");
    assert!(paths[0].ends_with("keep\\f.pdf"));
}

#[test]
fn scanning_never_modifies_the_scanned_tree() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    fs::create_dir(r.join("s")).unwrap();
    fs::write(r.join("s").join("a.pdf"), b"aaaa").unwrap();
    fs::write(r.join("b.pdf"), b"bbbb").unwrap();
    let before = snapshot(r);
    let mut store = Store::open_in_memory().unwrap();
    run_scan(&mut store, r, &[]);
    assert_eq!(snapshot(r), before);
}

fn many_files(root: &Path, n: usize) {
    for i in 0..n {
        fs::write(root.join(format!("f{i:03}.pdf")), format!("content {i}")).unwrap();
    }
}

#[test]
fn progress_is_monotonic_and_ends_at_the_file_count() {
    let dir = tempfile::tempdir().unwrap();
    many_files(dir.path(), 25);
    let mut store = Store::open_in_memory().unwrap();
    let mut seen = vec![];
    let s = scan(
        &mut store,
        &[dir.path().to_path_buf()],
        &ScanOptions::default(),
        &ScanControl::new(),
        &mut |p| seen.push(p.files_seen),
    )
    .unwrap();
    assert!(seen.windows(2).all(|w| w[0] <= w[1]), "{seen:?}");
    assert_eq!((seen.last().copied(), s.files_seen), (Some(25), 25));
}

#[test]
fn cancel_keeps_partial_results_and_a_later_scan_completes() {
    let dir = tempfile::tempdir().unwrap();
    many_files(dir.path(), 30);
    let mut store = Store::open_in_memory().unwrap();
    let ctl = ScanControl::new();
    let c2 = ctl.clone();
    let s = scan(
        &mut store,
        &[dir.path().to_path_buf()],
        &ScanOptions::default(),
        &ctl,
        &mut |p| {
            if p.files_seen == 10 {
                c2.cancel();
            }
        },
    )
    .unwrap();
    assert_eq!(s.status, RunStatus::Cancelled);
    let n: i64 = store
        .conn()
        .query_row("SELECT COUNT(*) FROM files", [], |r| r.get(0))
        .unwrap();
    assert!((10..30).contains(&n), "đã quét {n}");
    let st: String = store
        .conn()
        .query_row("SELECT status FROM scan_runs WHERE id = ?1", [s.run_id], |r| r.get(0))
        .unwrap();
    assert_eq!(st, "cancelled");

    let s2 = run_scan(&mut store, dir.path(), &[]);
    assert_eq!(s2.status, RunStatus::Completed);
    let n: i64 = store
        .conn()
        .query_row("SELECT COUNT(*) FROM files", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 30);
}

#[test]
fn cancelled_scan_does_not_delete_rows_it_never_reached() {
    let dir = tempfile::tempdir().unwrap();
    many_files(dir.path(), 20);
    let mut store = Store::open_in_memory().unwrap();
    run_scan(&mut store, dir.path(), &[]);
    let ctl = ScanControl::new();
    ctl.cancel();
    scan(
        &mut store,
        &[dir.path().to_path_buf()],
        &ScanOptions::default(),
        &ctl,
        &mut |_| {},
    )
    .unwrap();
    let n: i64 = store
        .conn()
        .query_row("SELECT COUNT(*) FROM files", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 20);
}

#[test]
fn paused_scan_waits_until_resumed() {
    let dir = tempfile::tempdir().unwrap();
    many_files(dir.path(), 5);
    let ctl = ScanControl::new();
    ctl.pause();
    let c2 = ctl.clone();
    let root = dir.path().to_path_buf();
    let h = std::thread::spawn(move || {
        let mut store = Store::open_in_memory().unwrap();
        scan(&mut store, &[root], &ScanOptions::default(), &c2, &mut |_| {})
            .unwrap()
            .files_seen
    });
    std::thread::sleep(std::time::Duration::from_millis(150));
    assert!(!h.is_finished(), "đang tạm dừng thì không được chạy xong");
    ctl.resume();
    assert_eq!(h.join().unwrap(), 5);
}

#[test]
fn stored_paths_have_no_extended_length_prefix_and_can_be_joined() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("a.pdf"), b"x").unwrap();
    let mut store = Store::open_in_memory().unwrap();
    run_scan(&mut store, dir.path(), &[]);
    let rows = rows(&store);
    assert!(!rows[0].path.starts_with(r"\\?\"), "{}", rows[0].path);
    assert_eq!(rows[0].path, dir.path().join("a.pdf").to_string_lossy());
}

#[test]
fn records_creation_time_for_new_files() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("a.pdf"), b"hello").unwrap();
    let mut store = Store::open_in_memory().unwrap();
    run_scan(&mut store, dir.path(), &[]);
    let ctime: Option<i64> = store
        .conn()
        .query_row("SELECT ctime FROM files WHERE name_nfc = 'a.pdf'", [], |r| r.get(0))
        .unwrap();
    let c = ctime.expect("ctime phải được ghi");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos() as i64;
    assert!(c > 0 && c <= now + 5_000_000_000, "ctime {c} không hợp lý");
}

/// Denies listing a directory for the current user; restores access on drop so the tempdir can be removed.
struct DenyList(PathBuf);

impl DenyList {
    fn new(dir: &Path) -> Self {
        let user = std::env::var("USERNAME").unwrap();
        let out = Command::new("icacls")
            .arg(dir)
            .args(["/deny", &format!("{user}:(RD)")])
            .output()
            .unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stdout));
        DenyList(dir.to_path_buf())
    }
}

impl Drop for DenyList {
    fn drop(&mut self) {
        let user = std::env::var("USERNAME").unwrap();
        let _ = Command::new("icacls").arg(&self.0).args(["/remove:d", &user]).output();
    }
}

fn count_files(store: &Store) -> i64 {
    store
        .conn()
        .query_row("SELECT COUNT(*) FROM files", [], |r| r.get(0))
        .unwrap()
}

#[test]
fn unreadable_directory_protects_only_its_own_rows_and_a_clean_scan_purges_the_rest() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    fs::create_dir(r.join("sub")).unwrap();
    fs::write(r.join("sub").join("keep.pdf"), b"keep").unwrap();
    fs::write(r.join("gone.pdf"), b"gone").unwrap();
    let mut store = Store::open_in_memory().unwrap();
    assert_eq!(run_scan(&mut store, r, &[]).errors, 0);
    assert_eq!(count_files(&store), 2);
    // A book_meta row hangs off the file row and would be cascade-deleted with it.
    store
        .conn()
        .execute(
            "INSERT INTO book_meta (file_id, title, format, size, mtime) SELECT id, 't', 'pdf', 4, 0 FROM files WHERE path LIKE '%keep.pdf'",
            [],
        )
        .unwrap();
    fs::remove_file(r.join("gone.pdf")).unwrap();
    {
        let _deny = DenyList::new(&r.join("sub"));
        let s = run_scan(&mut store, r, &[]);
        assert_eq!(s.status, RunStatus::Completed);
        assert!(s.errors >= 1);
        // F2: only rows under the unreadable directory are protected; the vanished file elsewhere
        // in the same root is still purged.
        assert_eq!(count_files(&store), 1);
        let kept: i64 = store
            .conn()
            .query_row("SELECT COUNT(*) FROM files WHERE path LIKE '%keep.pdf'", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(kept, 1);
        let metas: i64 = store
            .conn()
            .query_row("SELECT COUNT(*) FROM book_meta", [], |r| r.get(0))
            .unwrap();
        assert_eq!(metas, 1);
    }
    let s = run_scan(&mut store, r, &[]);
    assert_eq!(s.errors, 0);
    assert_eq!(count_files(&store), 1);
}

#[test]
fn project_folders_are_skipped_when_enabled() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    fs::create_dir_all(r.join("Other").join("Y Học")).unwrap();
    fs::write(r.join("Other").join("Y Học").join("Sach.epub"), b"book").unwrap();
    fs::create_dir_all(r.join("MyRealEstateProject").join("artifacts").join("bin")).unwrap();
    fs::write(r.join("MyRealEstateProject").join("App.sln"), b"solution").unwrap();
    fs::write(
        r.join("MyRealEstateProject")
            .join("artifacts")
            .join("bin")
            .join("empty.pdf"),
        b"x",
    )
    .unwrap();
    fs::create_dir_all(r.join("dual-read").join("be").join("uploads")).unwrap();
    fs::write(r.join("dual-read").join("package.json"), b"{}").unwrap();
    fs::write(r.join("dual-read").join("be").join("uploads").join("draft.epub"), b"y").unwrap();
    fs::create_dir_all(r.join("MyProject").join("sub")).unwrap();
    fs::write(r.join("MyProject").join("sub").join("noise.pdf"), b"z").unwrap();
    let mut store = Store::open_in_memory().unwrap();
    let opts = ScanOptions {
        skip_project_folders: true,
        project_folders: vec!["myproject".into()],
        ..Default::default()
    };
    let s = scan(&mut store, &[r.to_path_buf()], &opts, &ScanControl::new(), &mut |_| {}).unwrap();
    assert_eq!(s.skipped_project_dirs, 3, "MyRealEstateProject, dual-read, MyProject");
    let rows = rows(&store);
    assert_eq!(rows.len(), 1, "{:?}", rows.iter().map(|x| &x.path).collect::<Vec<_>>());
    assert!(rows[0].path.ends_with("Sach.epub"));
}

#[test]
fn project_build_artifacts_are_skipped_even_without_a_root_marker() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    fs::create_dir_all(
        r.join("MyRealEstateProject")
            .join("artifacts")
            .join("bin")
            .join("Domain.UnitTests")
            .join("debug")
            .join("EmptyFiles")
            .join("document"),
    )
    .unwrap();
    fs::write(
        r.join("MyRealEstateProject")
            .join("artifacts")
            .join("bin")
            .join("Domain.UnitTests")
            .join("debug")
            .join("EmptyFiles")
            .join("document")
            .join("empty.pdf"),
        b"project artifact",
    )
    .unwrap();
    fs::write(r.join("MyRealEstateProject").join("notes.pdf"), b"project source file").unwrap();
    fs::create_dir_all(r.join("Other")).unwrap();
    fs::write(r.join("Other").join("Sach.pdf"), b"real book").unwrap();
    let mut store = Store::open_in_memory().unwrap();
    let opts = ScanOptions {
        skip_project_folders: true,
        ..Default::default()
    };
    let s = scan(&mut store, &[r.to_path_buf()], &opts, &ScanControl::new(), &mut |_| {}).unwrap();
    assert!(s.skipped_project_dirs >= 1);
    let rows = rows(&store);
    assert!(
        rows.iter().all(|x| !x.path.ends_with("empty.pdf")),
        "{:?}",
        rows.iter().map(|x| &x.path).collect::<Vec<_>>()
    );
    assert!(rows.iter().any(|x| x.path.ends_with("Sach.pdf")));
}

#[test]
fn project_folders_are_read_when_detection_is_disabled() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    fs::create_dir_all(r.join("dual-read").join("be").join("uploads")).unwrap();
    fs::write(r.join("dual-read").join("package.json"), b"{}").unwrap();
    fs::write(r.join("dual-read").join("be").join("uploads").join("draft.epub"), b"y").unwrap();
    let mut store = Store::open_in_memory().unwrap();
    let opts = ScanOptions {
        skip_project_folders: false,
        ..Default::default()
    };
    let s = scan(&mut store, &[r.to_path_buf()], &opts, &ScanControl::new(), &mut |_| {}).unwrap();
    assert_eq!(s.skipped_project_dirs, 0);
    assert!(rows(&store).iter().any(|x| x.path.ends_with("draft.epub")));
}
