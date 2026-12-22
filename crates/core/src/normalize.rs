//! File-name normalisation for near-duplicate detection (docs/04).
//!
//! NFC, strip Vietnamese diacritics, lower-case, drop the extension, copy suffixes (`(1)`,
//! `- Copy`) and junk words, turn separators into spaces. Tokens that tell editions apart
//! (years, `3rd edition`, `v2`, `vol 3`, `tap 2`) are kept separately in `version_tokens`, so two
//! names that differ only there are "same book, other version" and not "suspected duplicate".

use unicode_normalization::UnicodeNormalization;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Normalized {
    /// Base tokens in name order (version tokens removed).
    pub tokens: Vec<String>,
    /// Sorted, de-duplicated version tokens such as `y2019`, `e3`, `v2`, `vol3`.
    pub version_tokens: Vec<String>,
    /// Sorted numbers that tell one volume or part of a set from another: bare numbers up to
    /// three digits and `tap`/`phan`/`vol`/`part`/`p` numbers. Years and editions are not these.
    pub parts: Vec<u32>,
    /// The `parts` that were written as `tap`/`phan`/`vol`/`part N`.
    pub volumes: Vec<u32>,
    /// Sorted unique base tokens joined by a space: equal keys mean the same name.
    pub key: String,
}

const JUNK: &[&str] = &["final", "edition", "ed", "edn"];

/// Strips combining marks after NFD and maps đ/Đ to d.
fn fold(s: &str) -> String {
    s.nfc()
        .nfd()
        .filter(|c| !('\u{0300}'..='\u{036f}').contains(c))
        .map(|c| if c == 'đ' || c == 'Đ' { 'd' } else { c })
        .flat_map(char::to_lowercase)
        .collect()
}

/// Lower-case, diacritic-free alphanumeric tokens of any text (no extension or version logic).
pub fn fold_tokens(text: &str) -> Vec<String> {
    let folded = fold(text);
    folded
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .map(String::from)
        .collect()
}

fn strip_extension(name: &str) -> &str {
    match name.rfind('.') {
        Some(i) if i > 0 => {
            let ext = &name[i + 1..];
            if (1..=5).contains(&ext.len()) && ext.chars().all(|c| c.is_ascii_alphanumeric()) {
                &name[..i]
            } else {
                name
            }
        }
        _ => name,
    }
}

/// Removes copy markers: a trailing `(n)`, `- copy`, ` copy`, `bản sao`, and a leading `copy of`.
fn strip_copy_markers(s: &str) -> String {
    let mut s = s.trim().to_string();
    loop {
        let before = s.clone();
        s = s.trim_end().to_string();
        if s.ends_with(')')
            && let Some(open) = s.rfind('(')
        {
            let inner = &s[open + 1..s.len() - 1];
            if (1..=3).contains(&inner.len()) && inner.chars().all(|c| c.is_ascii_digit()) {
                s.truncate(open);
            }
        }
        let t = s.trim_end().to_string();
        for suffix in ["- copy", "-copy", " copy", " ban sao", "- ban sao"] {
            if t.ends_with(suffix) {
                s = t[..t.len() - suffix.len()].to_string();
                break;
            }
        }
        if let Some(rest) = s.trim_start().strip_prefix("copy of ") {
            s = rest.to_string();
        }
        if s == before {
            return s;
        }
    }
}

fn is_year(t: &str) -> bool {
    t.len() == 4 && t.parse::<u32>().is_ok_and(|y| (1900..=2099).contains(&y))
}

fn ordinal(t: &str) -> Option<u32> {
    for suf in ["st", "nd", "rd", "th"] {
        if let Some(n) = t.strip_suffix(suf)
            && !n.is_empty()
            && n.chars().all(|c| c.is_ascii_digit())
        {
            return n.parse().ok();
        }
    }
    None
}

/// The volume or part number written as one token: `3`, `p2`, `tap4`.
fn part_number(t: &str) -> Option<u32> {
    let digits = ["tap", "phan", "vol", "part", "p", "t"]
        .iter()
        .find_map(|p| t.strip_prefix(p))
        .unwrap_or(t);
    let plain = !digits.is_empty() && digits.len() <= 3 && digits.bytes().all(|b| b.is_ascii_digit());
    plain.then(|| digits.parse().ok()).flatten()
}

/// Like [`parts_conflict`] for names that are only listed for review: a number that one side merely
/// has on top of the other ("Harry Potter 3 tap 1" / "Harry Potter tap 1") does not tell them apart,
/// while differing volume numbers ("tap 1" / "tap 2") always do.
pub fn volumes_conflict(a: &Normalized, b: &[u32], b_volumes: &[u32]) -> bool {
    // counted: "3 ... - 3" is not contained in "3 ... - 1"
    let within = |x: &[u32], y: &[u32]| {
        x.iter()
            .all(|n| x.iter().filter(|m| *m == n).count() <= y.iter().filter(|m| *m == n).count())
    };
    parts_conflict(&a.volumes, b_volumes) || (!within(&a.parts, b) && !within(b, &a.parts))
}

/// Two names belong to different volumes when both carry numbers and the numbers differ.
pub fn parts_conflict(a: &[u32], b: &[u32]) -> bool {
    !a.is_empty() && !b.is_empty() && a != b
}

pub fn normalize_name(file_name: &str) -> Normalized {
    let folded = fold(strip_extension(file_name));
    let cleaned = strip_copy_markers(&folded);
    let spaced: String = cleaned
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    let raw: Vec<&str> = spaced.split_whitespace().collect();
    let (mut tokens, mut versions, mut parts) = (Vec::new(), Vec::new(), Vec::new());
    let mut volumes: Vec<u32> = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        let t = raw[i];
        let next_num = raw
            .get(i + 1)
            .filter(|n| n.len() <= 3 && n.chars().all(|c| c.is_ascii_digit()));
        if is_year(t) {
            versions.push(format!("y{t}"));
        } else if let Some(n) = ordinal(t) {
            versions.push(format!("e{n}"));
        } else if let (true, Some(n)) = (matches!(t, "ed" | "edition" | "lan"), next_num) {
            versions.push(format!("e{n}"));
            i += 1;
        } else if let (true, Some(n)) = (matches!(t, "vol" | "volume" | "tap" | "phan" | "part"), next_num) {
            versions.push(format!("vol{n}"));
            parts.extend(n.parse::<u32>().ok());
            volumes.extend(n.parse::<u32>().ok());
            i += 1;
        } else if t.len() > 1 && t.starts_with('v') && t[1..].chars().all(|c| c.is_ascii_digit()) {
            versions.push(t.to_string());
        } else if !JUNK.contains(&t) {
            parts.extend(part_number(t));
            tokens.push(t.to_string());
        }
        i += 1;
    }
    versions.sort();
    versions.dedup();
    parts.sort_unstable();
    volumes.sort_unstable();
    let mut keyed = tokens.clone();
    keyed.sort();
    keyed.dedup();
    Normalized {
        tokens,
        version_tokens: versions,
        parts,
        volumes,
        key: keyed.join(" "),
    }
}
