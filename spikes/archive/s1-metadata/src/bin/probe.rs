//! Read-only probe: run the S1 readers over real files and print AGGREGATE numbers only
//! (no file names, titles or authors), so the output is safe to paste into a report.
//!
//! cargo run --release --bin probe -- [--max-per-format N] [--budget-secs S] <dir-or-file>...

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use s1_metadata::*;
use serde_json::{json, Value};
use walkdir::WalkDir;

const MAX_BYTES: u64 = 300 * 1024 * 1024;
const SKIP_DIRS: &[&str] = &[
    "Windows", "Program Files", "Program Files (x86)", "AppData", "node_modules", ".cargo", ".rustup",
    "SteamLibrary", "$RECYCLE.BIN", "System Volume Information", "target", ".git",
];

#[derive(Default)]
struct Stat {
    files: u64,
    ok: u64,
    errors: BTreeMap<String, u64>,
    title: u64,
    author: u64,
    isbn: u64,
    subject: u64,
    drm_or_encrypted: u64,
    sniff_mismatch: u64,
    ms_total: f64,
    ms_max: f64,
    bytes_total: u64,
    bytes_max: u64,
    scan: u64,
    thumb_ok: u64,
    thumb_err: BTreeMap<String, u64>,
}

fn bucket(e: &str) -> String {
    let e = e.split(':').next().unwrap_or(e);
    e.chars().take(40).collect()
}

fn main() {
    let mut max_per = 100usize;
    let mut budget = 120u64;
    let mut roots: Vec<PathBuf> = vec![];
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--max-per-format" => max_per = it.next().and_then(|v| v.parse().ok()).unwrap_or(max_per),
            "--budget-secs" => budget = it.next().and_then(|v| v.parse().ok()).unwrap_or(budget),
            _ => roots.push(PathBuf::from(a)),
        }
    }
    let deadline = Instant::now() + Duration::from_secs(budget);
    let mut picked: BTreeMap<&'static str, Vec<PathBuf>> = BTreeMap::new();
    let exts: [(&str, &'static str); 7] = [
        ("pdf", "pdf"), ("epub", "epub"), ("mobi", "mobi"), ("azw3", "azw3"), ("azw", "azw3"),
        ("djvu", "djvu"), ("chm", "chm"),
    ];
    let mut walked = 0u64;
    'outer: for root in &roots {
        let walker = WalkDir::new(root).into_iter().filter_entry(|e| {
            !(e.file_type().is_dir() && SKIP_DIRS.iter().any(|s| e.file_name().to_string_lossy().eq_ignore_ascii_case(s)))
        });
        for entry in walker.filter_map(Result::ok) {
            walked += 1;
            if walked % 2000 == 0 && Instant::now() > deadline {
                break 'outer;
            }
            if !entry.file_type().is_file() {
                continue;
            }
            let ext = entry.path().extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
            if let Some((_, key)) = exts.iter().find(|(e, _)| *e == ext) {
                let v = picked.entry(key).or_default();
                if v.len() < max_per {
                    v.push(entry.into_path());
                }
            }
            if exts.iter().all(|(_, k)| picked.get(k).map_or(false, |v| v.len() >= max_per)) {
                break 'outer;
            }
        }
    }

    let mut report = serde_json::Map::new();
    for (key, files) in &picked {
        let mut s = Stat::default();
        for path in files {
            let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
            s.files += 1;
            s.bytes_total += size;
            s.bytes_max = s.bytes_max.max(size);
            if size > MAX_BYTES {
                // lopdf/mobi load the whole file in memory: cap the spike, but count it as a finding.
                *s.errors.entry("bỏ qua: lớn hơn 300 MB".into()).or_default() += 1;
                continue;
            }
            let t0 = Instant::now();
            let (meta, scan, thumb): (Result<BookMeta, String>, Option<bool>, Option<Result<(), String>>) = match *key {
                "pdf" => match read_pdf(path) {
                    Ok(info) => {
                        let thumb = (info.scan_pdf && !info.encrypted)
                            .then(|| pdf_thumbnail(path, 256).map(|_| ()));
                        (Ok(info.meta), Some(info.scan_pdf), thumb)
                    }
                    Err(e) => (Err(e), None, None),
                },
                "epub" => (read_epub(path), None, None),
                "mobi" | "azw3" => (read_mobi(path), None, None),
                _ => (Ok(BookMeta::default()), None, None), // djvu/chm: magic only
            };
            let ms = t0.elapsed().as_secs_f64() * 1000.0;
            s.ms_total += ms;
            s.ms_max = s.ms_max.max(ms);
            let expected = match *key {
                "pdf" => Format::Pdf,
                "epub" => Format::Epub,
                "mobi" | "azw3" => Format::Mobi,
                "djvu" => Format::Djvu,
                _ => Format::Chm,
            };
            if sniff(Path::new(path)) != expected {
                s.sniff_mismatch += 1;
            }
            match meta {
                Ok(m) => {
                    s.ok += 1;
                    s.title += m.title.is_some() as u64;
                    s.author += m.author.is_some() as u64;
                    s.isbn += m.isbn.is_some() as u64;
                    s.subject += m.subject.is_some() as u64;
                    s.drm_or_encrypted += !m.notes.is_empty() as u64;
                }
                Err(e) => *s.errors.entry(bucket(&e)).or_default() += 1,
            }
            if scan == Some(true) {
                s.scan += 1;
            }
            match thumb {
                Some(Ok(())) => s.thumb_ok += 1,
                Some(Err(e)) => *s.thumb_err.entry(bucket(&e)).or_default() += 1,
                None => {}
            }
        }
        let n = s.files.max(1) as f64;
        let v: Value = json!({
            "files": s.files, "ok": s.ok, "errors": s.errors,
            "with_title": s.title, "with_author": s.author, "with_isbn": s.isbn, "with_subject": s.subject,
            "drm_or_encrypted": s.drm_or_encrypted, "magic_mismatch": s.sniff_mismatch,
            "avg_ms": (s.ms_total / n * 10.0).round() / 10.0, "max_ms": s.ms_max.round(),
            "avg_mb": (s.bytes_total as f64 / n / 1_048_576.0 * 10.0).round() / 10.0,
            "max_mb": (s.bytes_max as f64 / 1_048_576.0).round(),
            "scan_pdf": s.scan, "thumbnail_ok": s.thumb_ok, "thumbnail_errors": s.thumb_err,
        });
        report.insert((*key).to_string(), v);
    }
    println!("{}", serde_json::to_string_pretty(&json!({
        "walked_entries": walked, "budget_secs": budget, "max_per_format": max_per, "formats": report
    })).unwrap());
}
