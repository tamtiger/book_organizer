//! Windows system folders that no library may be moved into, and the path normalisation that makes
//! the check hard to dodge: other spellings of the same folder (8.3 short names, trailing dots and
//! spaces, `.`/`..`, `\\localhost\c$\...` administrative shares, `\\.\` device prefix) all fold to
//! one lower-case form before they are compared.

use std::os::windows::ffi::{OsStrExt, OsStringExt};

use windows_sys::Win32::Storage::FileSystem::GetLongPathNameW;

const ENV_VARS: [&str; 6] = [
    "SystemRoot",
    "windir",
    "ProgramFiles",
    "ProgramFiles(x86)",
    "ProgramW6432",
    "ProgramData",
];

/// Names that mean "this machine" in a UNC path (the computer's own name is added from `host`).
const LOCAL_HOSTS: [&str; 3] = ["localhost", "127.0.0.1", "."];

/// System folders of this machine: `%SystemRoot%`, `%windir%`, `%ProgramFiles%`, `%ProgramFiles(x86)%`,
/// `%ProgramW6432%`, `%ProgramData%` and `C:\Windows`, read through `get` so a test can inject them.
pub fn system_dirs_from(get: &dyn Fn(&str) -> Option<String>) -> Vec<String> {
    let mut dirs: Vec<String> = ENV_VARS.iter().filter_map(|v| get(v)).collect();
    dirs.push(r"C:\Windows".into());
    let host = get("COMPUTERNAME");
    dirs.into_iter()
        .map(|d| fold(&d, host.as_deref()))
        .filter(|d| !d.is_empty())
        .collect()
}

/// [`system_dirs_from`] on the real environment.
pub fn system_dirs() -> Vec<String> {
    system_dirs_from(&|v| std::env::var(v).ok())
}

/// True when `path` is one of `system` (as returned by [`system_dirs_from`]) or lies inside one.
pub fn under_system_dir(path: &str, system: &[String], host: Option<&str>) -> bool {
    let d = fold(path, host);
    system
        .iter()
        .any(|s| d == *s || d.strip_prefix(s.as_str()).is_some_and(|rest| rest.starts_with('\\')))
}

/// Canonical lower-case form of a path for comparisons (see the module docs).
pub fn fold(path: &str, host: Option<&str>) -> String {
    let mut s = path.trim().replace('/', "\\");
    for prefix in [r"\\?\UNC\", r"\\.\UNC\"] {
        if let Some(rest) = s.strip_prefix(prefix) {
            s = format!(r"\\{rest}");
            break;
        }
    }
    for prefix in [r"\\?\", r"\\.\"] {
        if let Some(rest) = s.strip_prefix(prefix) {
            s = rest.to_string();
            break;
        }
    }
    if let Some(unc) = s.strip_prefix(r"\\") {
        let mut parts = unc.split('\\');
        let h = parts.next().unwrap_or("").to_lowercase();
        let share = parts.next().unwrap_or("").to_lowercase();
        let local = LOCAL_HOSTS.contains(&h.as_str()) || host.is_some_and(|n| n.to_lowercase() == h);
        let rest: Vec<&str> = parts.collect();
        if local {
            let b = share.as_bytes();
            if b.len() == 2 && b[0].is_ascii_alphabetic() && b[1] == b'$' {
                s = format!("{}:\\{}", &share[..1], rest.join("\\"));
            } else if share == "admin$" {
                s = format!(r"C:\Windows\{}", rest.join("\\"));
            }
        }
    }
    let mut comps: Vec<String> = Vec::new();
    for c in s.split('\\') {
        match c {
            "" | "." => {}
            ".." => {
                if comps.len() > 1 {
                    comps.pop();
                }
            }
            _ => {
                // Windows ignores trailing dots and spaces in a name
                let t = c.trim_end_matches(['.', ' ']);
                if !t.is_empty() {
                    comps.push(t.to_string());
                }
            }
        }
    }
    let joined = comps.join("\\");
    let expanded = if joined.contains('~') {
        long_form(&joined)
    } else {
        joined
    };
    expanded.to_lowercase()
}

/// Expands 8.3 short names of the part of `path` that exists (the rest is kept as written).
fn long_form(path: &str) -> String {
    let mut tail: Vec<&str> = Vec::new();
    let mut head = path;
    loop {
        if let Some(long) = get_long(head) {
            tail.reverse();
            return if tail.is_empty() {
                long
            } else {
                format!("{long}\\{}", tail.join("\\"))
            };
        }
        match head.rsplit_once('\\') {
            Some((h, t)) => {
                tail.push(t);
                head = h;
            }
            None => {
                tail.reverse();
                return path.to_string();
            }
        }
    }
}

fn get_long(path: &str) -> Option<String> {
    let src: Vec<u16> = std::ffi::OsStr::new(path).encode_wide().chain(Some(0)).collect();
    let mut buf = vec![0u16; 1024];
    // SAFETY: `src` is NUL-terminated and `buf` is a valid writable buffer of the stated length.
    let n = unsafe { GetLongPathNameW(src.as_ptr(), buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if n == 0 || n > buf.len() {
        return None;
    }
    Some(std::ffi::OsString::from_wide(&buf[..n]).to_string_lossy().into_owned())
}
