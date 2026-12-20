//! `bo-cli scan <dir>... --db <file> [--exclude <glob>]...`: scan then hash, print a summary.
//! Read-only on the scanned folders; only the DB file is written. The summary has counts only.

use std::path::PathBuf;
use std::process::ExitCode;

use bo_core::control::ScanControl;
use bo_core::hasher::hash_pending;
use bo_core::scanner::{RunStatus, ScanOptions, scan};
use bo_core::store::Store;

const USAGE: &str = "dùng: bo-cli scan <thư_mục>... --db <file> [--exclude <glob>]... [--all-extensions]\n  mặc định chỉ quét các đuôi file trong Cài đặt (như giao diện); --all-extensions quét mọi đuôi";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("lỗi: {msg}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() != Some("scan") {
        return Err(USAGE.into());
    }
    let (mut roots, mut db, mut opts) = (Vec::<PathBuf>::new(), None, ScanOptions::default());
    let mut all_extensions = false;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--db" => db = Some(PathBuf::from(args.next().ok_or(USAGE)?)),
            "--all-extensions" => all_extensions = true,
            "--exclude" => opts.excludes.push(args.next().ok_or(USAGE)?),
            s if s.starts_with("--") => return Err(format!("tùy chọn lạ {s}. {USAGE}")),
            _ => roots.push(PathBuf::from(a)),
        }
    }
    let db = db.ok_or(USAGE)?;
    if roots.is_empty() {
        return Err(USAGE.into());
    }
    if let Some(r) = roots.iter().find(|r| !r.is_dir()) {
        let _ = r;
        return Err("một thư mục cần quét không tồn tại hoặc không phải thư mục".into());
    }
    let mut store = Store::open(&db).map_err(|e| e.to_string())?;
    if !all_extensions {
        // The same filter as the GUI: the extensions saved in Settings (its default when none).
        opts.extensions = bo_core::settings::Settings::load(&store)
            .map_err(|e| e.to_string())?
            .scan_extensions;
    }
    let ctl = ScanControl::new();
    let s = scan(&mut store, &roots, &opts, &ctl, &mut |_| {}).map_err(|e| e.to_string())?;
    let h = hash_pending(&mut store, &ctl, &mut |_| {}).map_err(|e| e.to_string())?;
    println!(
        "scan {}: files={} errors={} reparse={} cloud_only={} | hashed: head_tail={} full={} read={}",
        match s.status {
            RunStatus::Completed => "completed",
            RunStatus::Cancelled => "cancelled",
        },
        s.files_seen,
        s.errors,
        s.reparse,
        s.cloud_only,
        h.head_tail_hashed,
        h.full_hashed,
        h.files_read
    );
    Ok(())
}
