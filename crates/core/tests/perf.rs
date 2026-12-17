//! Large-library timings (docs/01: about 50,000 books). The rows are written straight into the
//! database, so this measures the analysis (suggestions, clusters, similar names, duplicates) and
//! not the file system. Run with:
//!   BO_BENCH_FILES=50000 cargo test --release -p bo_core --test perf -- --ignored --nocapture

use std::sync::Arc;
use std::time::{Duration, Instant};

use bo_core::service::{Service, SuggestionFilterDto};
use bo_core::store::Store;
use bo_core::testing::DirRecycler;

const SUBJECTS: [&[&str]; 12] = [
    &["lập", "trình", "rust", "python", "java", "thuật", "toán", "phần", "mềm"],
    &["nấu", "ăn", "món", "việt", "bánh", "bếp", "gia", "đình", "công", "thức"],
    &[
        "kinh", "tế", "tài", "chính", "đầu", "tư", "chứng", "khoán", "doanh", "nghiệp",
    ],
    &[
        "lịch", "sử", "thế", "giới", "cổ", "đại", "chiến", "tranh", "văn", "minh",
    ],
    &["tiểu", "thuyết", "văn", "học", "truyện", "ngắn", "thơ", "nhà", "văn"],
    &[
        "tâm", "lý", "học", "kỹ", "năng", "sống", "giao", "tiếp", "thành", "công",
    ],
    &["y", "học", "sức", "khỏe", "dinh", "dưỡng", "bệnh", "thuốc", "chữa"],
    &[
        "vật", "lý", "hóa", "sinh", "khoa", "học", "tự", "nhiên", "thí", "nghiệm",
    ],
    &["triết", "học", "tôn", "giáo", "phật", "đạo", "tư", "tưởng"],
    &["du", "lịch", "địa", "lý", "bản", "đồ", "khám", "phá", "châu"],
    &[
        "nghệ", "thuật", "hội", "họa", "âm", "nhạc", "điện", "ảnh", "thiết", "kế",
    ],
    &["giáo", "dục", "trẻ", "em", "nuôi", "dạy", "con", "mầm", "non"],
];

/// Titles with mostly unique words: the worst case for clustering (almost every book is alone).
fn diverse_title(i: usize) -> String {
    const SYL: [&str; 16] = [
        "ba", "ke", "lo", "mi", "nu", "pa", "qui", "ro", "su", "ta", "vu", "xe", "yo", "za", "chi", "tho",
    ];
    let mut x = (i as u64 + 7).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let mut word = || {
        let mut w = String::new();
        for _ in 0..3 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            w.push_str(SYL[(x % 16) as usize]);
        }
        w
    };
    format!("{} {} {}", word(), word(), word())
}

fn title(i: usize) -> String {
    let words = SUBJECTS[i % SUBJECTS.len()];
    // a deterministic pseudo-random pick keeps titles related within a subject but not identical
    let mut x = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut pick = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        words[(x % words.len() as u64) as usize]
    };
    format!(
        "{} {} {} {} {}",
        pick(),
        pick(),
        pick(),
        pick(),
        i / SUBJECTS.len() % 997
    )
}

fn seed(path: &std::path::Path, n: usize, diverse: bool) {
    let store = Store::open(path).unwrap();
    let c = store.conn();
    c.execute_batch("BEGIN").unwrap();
    c.execute("INSERT INTO roots (path) VALUES ('D:\\Sach')", []).unwrap();
    c.execute("INSERT INTO topics (name) VALUES ('A'), ('B'), ('C')", [])
        .unwrap();
    {
        let mut f = c
            .prepare("INSERT INTO files (id, root_id, path, name_nfc, size, mtime, ext, first_run, last_seen_run) VALUES (?1, 1, ?2, ?3, ?4, 1, 'pdf', ?5, 1)")
            .unwrap();
        let mut m = c
            .prepare("INSERT INTO book_meta (file_id, title, format, size, mtime, is_scan) VALUES (?1, ?2, 'pdf', ?3, 1, ?4)")
            .unwrap();
        let mut a = c
            .prepare("INSERT INTO assignments (file_id, topic_id, created_at) VALUES (?1, ?2, '2026-01-01')")
            .unwrap();
        for i in 0..n {
            let id = (i + 1) as i64;
            let t = if diverse { diverse_title(i) } else { title(i) };
            let name = format!("{t}.pdf");
            let size = 500_000 + (i as i64 % 3000) * 1000;
            f.execute(rusqlite::params![
                id,
                format!("D:\\Sach\\{}\\{name}", i % 40),
                name,
                size,
                if i % 50 == 0 { 2 } else { 1 }
            ])
            .unwrap();
            m.execute(rusqlite::params![id, t, size, i64::from(i % 4 == 0)])
                .unwrap();
            // about 10% are assigned by hand to the first three topics
            if i % 10 == 0 && i % SUBJECTS.len() < 3 {
                a.execute(rusqlite::params![id, (i % SUBJECTS.len()) as i64 + 1])
                    .unwrap();
            }
        }
    }
    c.execute_batch("COMMIT").unwrap();
}

fn time<T>(label: &str, f: impl FnOnce() -> T) -> (T, Duration) {
    let t = Instant::now();
    let r = f();
    let d = t.elapsed();
    println!("BENCH {label}: {:.2}s", d.as_secs_f64());
    (r, d)
}

fn service(n: usize, diverse: bool) -> (tempfile::TempDir, Service) {
    let tmp = tempfile::tempdir().unwrap();
    let db = tmp.path().join("bo.db");
    // Service::new creates the schema lazily; open once so the tables exist before seeding.
    drop(Store::open(&db).unwrap());
    seed(&db, n, diverse);
    let svc = Service::new(db, Arc::new(DirRecycler::new(tmp.path().join("bin")).unwrap()));
    (tmp, svc)
}

#[test]
#[ignore = "benchmark: run explicitly in release mode"]
fn large_library_timings() {
    let n: usize = std::env::var("BO_BENCH_FILES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(50_000);
    let (_tmp, svc) = service(n, false);
    let (page, d_sug) = time("suggestions page (100 of N)", || {
        svc.suggestions(&SuggestionFilterDto {
            limit: 100,
            ..Default::default()
        })
        .unwrap()
    });
    assert_eq!(page.items.len(), 100);
    let computed = svc.embed_computations();
    let (_, d_warm) = time("suggestions page again (vectors reused)", || {
        svc.suggestions(&SuggestionFilterDto {
            limit: 100,
            offset: 100,
            ..Default::default()
        })
        .unwrap()
    });
    assert_eq!(svc.embed_computations(), computed, "the second page embeds nothing");
    assert!(d_warm < d_sug, "warm {d_warm:?} vs cold {d_sug:?}");
    let (_, d_new) = time("suggestions only new", || {
        svc.suggestions(&SuggestionFilterDto {
            only_new: true,
            limit: 100,
            ..Default::default()
        })
        .unwrap()
    });
    let (c, d_cl) = time("clusters", || svc.clusters().unwrap());
    println!("BENCH clusters found: {} over {} books", c.clusters.len(), c.considered);
    let (r, d_rep) = time("classification report", || svc.classification_report().unwrap());
    println!("BENCH report: labelled {} accuracy {:?}", r.labelled, r.accuracy);
    let (_, d_sim) = time("similar groups", || svc.similar_groups().unwrap());
    let (_, d_grp) = time("exact groups", || svc.groups().unwrap());
    let limit = Duration::from_secs(10);
    for (name, d) in [
        ("suggestions", d_sug),
        ("new", d_new),
        ("clusters", d_cl),
        ("report", d_rep),
        ("similar", d_sim),
        ("groups", d_grp),
    ] {
        assert!(d < limit, "{name} took {d:?} for {n} books");
    }
}

/// A small, debug-friendly guard that the analysis stays roughly linear (no accidental O(n^2)).
#[test]
fn analysis_scales_roughly_linearly() {
    let run = |n: usize| {
        let (_tmp, svc) = service(n, false);
        let t = Instant::now();
        svc.suggestions(&SuggestionFilterDto {
            limit: 100,
            ..Default::default()
        })
        .unwrap();
        svc.clusters().unwrap();
        t.elapsed()
    };
    let small = run(1_000);
    let big = run(4_000);
    println!("BENCH 1k: {small:?}, 4k: {big:?}");
    // 4x the books should cost well under 4x * 4 (a quadratic algorithm would cost ~16x)
    assert!(
        big < small * 14 + Duration::from_millis(500),
        "1k {small:?} vs 4k {big:?}"
    );
}

#[test]
#[ignore = "benchmark: run explicitly in release mode"]
fn clustering_stays_fast_when_almost_every_title_is_different() {
    let n: usize = std::env::var("BO_BENCH_FILES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(20_000);
    let (_tmp, svc) = service(n, true);
    let (c, d) = time("clusters (diverse titles)", || svc.clusters().unwrap());
    println!(
        "BENCH diverse clusters: {} over {} books",
        c.clusters.len(),
        c.considered
    );
    assert!(d < Duration::from_secs(15), "took {d:?}");
}

/// Write-path timing: hashing and metadata for N same-size files (commit batching, M4).
///   BO_BENCH_WRITE_FILES=5000 cargo test --release -p bo_core --test perf -- --ignored --nocapture write_path
#[test]
#[ignore = "benchmark: run explicitly in release mode"]
fn write_path_timings() {
    use bo_core::bookmeta::extract_pending;
    use bo_core::control::ScanControl;
    use bo_core::hasher::hash_pending;
    use bo_core::namehint::NameOrder;
    use bo_core::scanner::{ScanOptions, scan};
    let n: usize = std::env::var("BO_BENCH_WRITE_FILES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(5_000);
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("lib");
    std::fs::create_dir_all(&root).unwrap();
    for i in 0..n {
        let mut data = format!("book number {i:06}").into_bytes();
        data.resize(3000, (i % 251) as u8);
        std::fs::write(root.join(format!("Tac Gia - Sach {i}.bin")), data).unwrap();
    }
    let mut store = Store::open(&tmp.path().join("bo.db")).unwrap();
    let ctl = ScanControl::new();
    scan(&mut store, &[root], &ScanOptions::default(), &ctl, &mut |_| {}).unwrap();
    let (s, _) = time("hash_pending", || hash_pending(&mut store, &ctl, &mut |_| {}).unwrap());
    assert_eq!(s.head_tail_hashed, n as u64);
    let (m, _) = time("extract_pending", || {
        extract_pending(&mut store, &ctl, NameOrder::default(), &mut |_| {}).unwrap()
    });
    assert_eq!(m.read, n as u64);
}
