mod common;

use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use bo_core::bookmeta::extract_pending;
use bo_core::control::ScanControl;
use bo_core::hasher::hash_pending;
use bo_core::keep::KeepRules;
use bo_core::namehint::NameOrder;
use bo_core::scanner::{ScanOptions, scan};
use bo_core::similar::similar_groups;
use bo_core::store::Store;
use common::*;

fn put(root: &Path, name: &str, data: &[u8]) {
    let p = root.join(name);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, data).unwrap();
}

fn scan_all(store: &mut Store, root: &Path) {
    let ctl = ScanControl::new();
    scan(store, &[root.to_path_buf()], &ScanOptions::default(), &ctl, &mut |_| {}).unwrap();
    hash_pending(store, &ctl, &mut |_| {}).unwrap();
}

fn extract(store: &mut Store) -> bo_core::bookmeta::ExtractStats {
    extract_pending(store, &ScanControl::new(), NameOrder::default(), &mut |_| {}).unwrap()
}

struct Meta {
    title: Option<String>,
    author: Option<String>,
    year: Option<i32>,
    isbn: Option<String>,
    is_scan: Option<bool>,
    title_src: Option<String>,
    author_src: Option<String>,
    format: String,
    folder: Option<String>,
}

fn meta(store: &Store, name: &str) -> Meta {
    store
        .conn()
        .query_row(
            "SELECT b.title, b.author, b.year, b.isbn, b.is_scan, b.title_src, b.author_src, b.format, b.folder_hint
             FROM book_meta b JOIN files f ON f.id = b.file_id WHERE f.name_nfc = ?1",
            [name],
            |r| {
                Ok(Meta {
                    title: r.get(0)?,
                    author: r.get(1)?,
                    year: r.get(2)?,
                    isbn: r.get(3)?,
                    is_scan: r.get(4)?,
                    title_src: r.get(5)?,
                    author_src: r.get(6)?,
                    format: r.get(7)?,
                    folder: r.get(8)?,
                })
            },
        )
        .unwrap()
}

fn lib() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path().join("Lập trình");
    put(
        &r,
        "a.epub",
        &epub("Lập trình Rust", "Nguyễn Văn A", "urn:isbn:978-0-201-63361-0"),
    );
    put(
        &r,
        "Clean Code - Robert Martin (2008).pdf",
        &text_pdf("", "", "plenty of real text on this page here"),
    );
    put(&r, "Sách quét - Ai Đó.pdf", &scan_pdf(8, 8, &[0x80; 64]));
    put(&r, "notes.txt", b"just text");
    let mut store = Store::open_in_memory().unwrap();
    scan_all(&mut store, dir.path());
    (dir, store)
}

#[test]
fn embedded_metadata_wins_and_the_file_name_fills_the_gaps_with_sources() {
    let (_d, mut store) = lib();
    let st = extract(&mut store);
    assert_eq!((st.read, st.scan_pdfs, st.failed), (4, 1, 0));
    let e = meta(&store, "a.epub");
    assert_eq!(e.title.as_deref(), Some("Lập trình Rust"));
    assert_eq!(
        (e.author.as_deref(), e.title_src.as_deref(), e.author_src.as_deref()),
        (Some("Nguyễn Văn A"), Some("embedded"), Some("embedded"))
    );
    assert_eq!((e.isbn.as_deref(), e.format.as_str()), (Some("9780201633610"), "epub"));
    assert_eq!(e.folder.as_deref(), Some("Lập trình"));
    // PDF with an empty Info title falls back to the file name guess
    let p = meta(&store, "Clean Code - Robert Martin (2008).pdf");
    assert_eq!(
        (p.title.as_deref(), p.author.as_deref(), p.year),
        (Some("Clean Code"), Some("Robert Martin"), Some(2008))
    );
    assert_eq!(
        (p.title_src.as_deref(), p.author_src.as_deref(), p.is_scan),
        (Some("filename"), Some("filename"), Some(false))
    );
    // image-only PDF is flagged
    let s = meta(&store, "Sách quét - Ai Đó.pdf");
    assert_eq!((s.is_scan, s.title.as_deref()), (Some(true), Some("Sách quét")));
    // a plain text file still gets a name-based row and no embedded data
    let t = meta(&store, "notes.txt");
    assert_eq!(
        (t.format.as_str(), t.title.as_deref(), t.is_scan),
        ("unknown", Some("notes"), None)
    );
}

#[test]
fn only_new_or_changed_files_are_read_again() {
    let (d, mut store) = lib();
    assert_eq!(extract(&mut store).read, 4);
    assert_eq!(extract(&mut store).read, 0, "không đọc lại file không đổi");
    // modify one file's content and mtime, add a new one
    let root = d.path().join("Lập trình");
    let p = root.join("notes.txt");
    fs::write(&p, b"changed content, longer").unwrap();
    fs::File::options()
        .write(true)
        .open(&p)
        .unwrap()
        .set_modified(UNIX_EPOCH + Duration::from_secs(1_500_000_000))
        .unwrap();
    put(&root, "new.epub", &epub("New", "Author", "x"));
    scan_all(&mut store, d.path());
    assert_eq!(extract(&mut store).read, 2);
    assert_eq!(meta(&store, "new.epub").title.as_deref(), Some("New"));
}

#[test]
fn extraction_can_be_cancelled_and_resumed() {
    let (_d, mut store) = lib();
    let ctl = ScanControl::new();
    ctl.cancel();
    let st = extract_pending(&mut store, &ctl, NameOrder::default(), &mut |_| {}).unwrap();
    assert!(st.cancelled && st.read == 0);
    assert_eq!(extract(&mut store).read, 4, "tiếp tục được sau khi hủy");
}

#[test]
fn extraction_never_modifies_the_scanned_folder() {
    let (d, mut store) = lib();
    let snap = |p: &Path| -> Vec<(String, u64, SystemTime)> {
        let mut v: Vec<_> = walk(p)
            .into_iter()
            .map(|f| {
                let m = fs::metadata(&f).unwrap();
                (f.to_string_lossy().into_owned(), m.len(), m.modified().unwrap())
            })
            .collect();
        v.sort();
        v
    };
    fn walk(p: &Path) -> Vec<std::path::PathBuf> {
        let mut out = vec![];
        for e in fs::read_dir(p).unwrap() {
            let e = e.unwrap().path();
            if e.is_dir() { out.extend(walk(&e)) } else { out.push(e) }
        }
        out
    }
    let before = snap(d.path());
    extract(&mut store);
    assert_eq!(snap(d.path()), before);
}

#[test]
fn vanished_files_take_their_metadata_rows_with_them() {
    let (d, mut store) = lib();
    extract(&mut store);
    fs::remove_file(d.path().join("Lập trình").join("notes.txt")).unwrap();
    scan_all(&mut store, d.path());
    let n: i64 = store
        .conn()
        .query_row("SELECT COUNT(*) FROM book_meta", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 3);
}

#[test]
fn richer_embedded_metadata_wins_the_keep_choice_when_nothing_earlier_differs() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    // same name and format: the one carrying Info metadata has the higher meta score
    put(
        r,
        "Algorithms.pdf",
        &text_pdf("Algorithms", "Sedgewick", "real text real text real text real text"),
    );
    put(
        r,
        "Algorithms (1).pdf",
        &text_pdf("", "", "real text real text real text real text, different"),
    );
    let mut store = Store::open_in_memory().unwrap();
    scan_all(&mut store, r);
    extract(&mut store);
    let g = similar_groups(&store, &Default::default(), &KeepRules::default(), &Default::default())
        .unwrap()
        .groups;
    assert_eq!(g.len(), 1);
    assert!(
        g[0].members[0].path.ends_with("Algorithms.pdf"),
        "{:?}",
        g[0].members[0].path
    );
    assert!(g[0].members[0].meta_score > g[0].members[1].meta_score);
    assert!(g[0].keep_reason.contains("metadata"), "{}", g[0].keep_reason);
}

#[test]
fn exact_groups_also_use_the_score() {
    let store = Store::open_in_memory().unwrap();
    store
        .conn()
        .execute("INSERT INTO roots (path) VALUES ('R')", [])
        .unwrap();
    for (i, (name, with_meta)) in [("a.pdf", false), ("b.pdf", true)].into_iter().enumerate() {
        store
            .conn()
            .execute(
                "INSERT INTO files (id, root_id, path, name_nfc, size, mtime, ext, volume_id, file_id, hash_full, status)
                 VALUES (?1, 1, ?2, ?3, 100, 5, 'pdf', 'V', ?4, X'AA', 'ok')",
                rusqlite::params![i as i64 + 1, format!("R\\{name}"), name, format!("{i}")],
            )
            .unwrap();
        if with_meta {
            store
                .conn()
                .execute(
                    "INSERT INTO book_meta (file_id, title, author, format, title_src, author_src, size, mtime)
                     VALUES (?1, 'T', 'A', 'pdf', 'embedded', 'embedded', 100, 5)",
                    [i as i64 + 1],
                )
                .unwrap();
        }
    }
    let g = bo_core::dedupe::exact_groups(&store).unwrap();
    assert!(g[0].members[0].path.ends_with("b.pdf"), "bản có metadata đứng đầu");
    assert!(g[0].keep_reason.contains("metadata"));
}
