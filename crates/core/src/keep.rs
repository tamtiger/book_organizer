//! "Which copy to keep" rules (docs/04), in priority order:
//! 1. preferred folder, 2. categorised folder (not a generic/inbox folder), 3. preferred format,
//! 4. informative file name (scan marker, author, year), 5. richer metadata,
//! 6. larger size (same format), 7. older creation date (falls back to modification date when
//!    the creation date is not trustworthy), then shorter path, then alphabetical.

use std::cmp::Reverse;

const DAY_NANOS: i64 = 86_400_000_000_000;

/// Folder names treated as an inbox / not-yet-categorised place. Matched on the immediate parent
/// folder, case-insensitively (both unaccented and accented Vietnamese spellings are listed).
pub const DEFAULT_UNCATEGORIZED_FOLDERS: &[&str] = &[
    "other",
    "others",
    "khac",
    "khác",
    "chua phan loai",
    "chưa phân loại",
    "unsorted",
    "unclassified",
    "inbox",
    "download",
    "downloads",
    "tai ve",
    "tải về",
    "new",
    "moi",
    "mới",
    "mix",
    "tong hop",
    "tổng hợp",
    "temp",
    "tmp",
    "incoming",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeepRules {
    /// Folder prefixes whose files are preferred. Compared case-insensitively.
    pub preferred_roots: Vec<String>,
    /// Extensions from most to least preferred; unlisted ones rank last.
    pub format_order: Vec<String>,
    /// Immediate parent folder names considered uncategorised (compared case-insensitively).
    pub uncategorized_folders: Vec<String>,
    /// Whether a scan marker in the file name is treated as useful information; false prefers
    /// the non-scan copy instead.
    pub prefer_scan_names: bool,
}

impl Default for KeepRules {
    fn default() -> Self {
        KeepRules {
            preferred_roots: Vec::new(),
            format_order: ["epub", "pdf", "mobi"].map(String::from).to_vec(),
            uncategorized_folders: DEFAULT_UNCATEGORIZED_FOLDERS.iter().map(|s| s.to_string()).collect(),
            prefer_scan_names: true,
        }
    }
}

/// What the rules need to know about one copy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contender {
    pub path: String,
    pub ext: String,
    pub size: i64,
    pub mtime: i64,
    pub ctime: Option<i64>,
    /// Metadata completeness; no source yet in v0.2, so callers pass 0.
    pub meta_score: i64,
}

fn is_sep(c: char) -> bool {
    c == '\\' || c == '/'
}

fn norm_path(p: &str) -> String {
    p.replace('/', "\\").to_lowercase()
}

fn file_name(path: &str) -> &str {
    path.rsplit(is_sep).next().unwrap_or(path)
}

fn file_stem(path: &str) -> &str {
    let name = file_name(path);
    match name.rfind('.') {
        Some(i) if i > 0 => &name[..i],
        _ => name,
    }
}

fn parent_folder(path: &str) -> Option<&str> {
    let trimmed = path.trim_end_matches(is_sep);
    let idx = trimmed.rfind(is_sep)?;
    let parent = &trimmed[..idx];
    let name = parent.rsplit(is_sep).next().unwrap_or("");
    (!name.is_empty()).then_some(name)
}

fn folder_rank(c: &Contender, rules: &KeepRules) -> usize {
    match parent_folder(&c.path) {
        Some(name) => {
            let lower = name.trim().trim_end_matches('.').to_lowercase();
            let listed = rules
                .uncategorized_folders
                .iter()
                .any(|f| f.trim().trim_end_matches('.').to_lowercase() == lower);
            if listed { 1 } else { 0 }
        }
        None => 1,
    }
}

fn has_scan_marker(stem_lower: &str) -> bool {
    stem_lower.match_indices("scan").any(|(i, _)| {
        let before = stem_lower[..i].chars().next_back();
        let after = stem_lower[i + 4..].chars().next();
        !before.is_some_and(|c| c.is_alphanumeric()) && !after.is_some_and(|c| c.is_alphanumeric())
    })
}

fn has_author_suffix(stem: &str) -> bool {
    [" - ", " – ", " — "].iter().any(|sep| {
        stem.split_once(sep)
            .is_some_and(|(before, after)| !before.trim().is_empty() && !after.trim().is_empty())
    })
}

fn has_year(stem: &str) -> bool {
    let bytes = stem.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if i - start == 4 {
                if let Ok(y) = stem[start..i].parse::<u32>() {
                    if (1000..=2999).contains(&y) {
                        return true;
                    }
                }
            }
        } else {
            i += 1;
        }
    }
    false
}

fn has_copy_marker(stem_lower: &str) -> bool {
    let s = stem_lower.trim_end();
    if s.ends_with(')') {
        if let Some(open) = s.rfind('(') {
            let inside = &s[open + 1..s.len() - 1];
            // `(1)`, `(2)`... are copy counters; four digits like `(2008)` are a year.
            if !inside.is_empty() && inside.len() <= 3 && inside.chars().all(|c| c.is_ascii_digit()) {
                return true;
            }
        }
    }
    s.ends_with("- copy") || s.ends_with(" copy") || s.starts_with("copy of ")
}

/// How much useful information the file name carries: explicit scan marker, author after a
/// ` - ` separator, a plausible year; a trailing copy suffix lowers it when the name also carries
/// useful information. Plain names stay at 0 so the older tie-breakers still decide between them.
fn name_info(path: &str, prefer_scan_names: bool) -> i64 {
    let stem = file_stem(path);
    let lower = stem.to_lowercase();
    let scan = has_scan_marker(&lower);
    let author = has_author_suffix(stem);
    let year = has_year(stem);
    if !scan && !author && !year {
        return 0;
    }
    let mut score = 0;
    if scan {
        // A scan marker is either useful information (+2) or a demotion (-10) so any
        // non-scan copy outranks it regardless of other name cues.
        score += if prefer_scan_names { 2 } else { -10 };
    }
    if author {
        score += 2;
    }
    if year {
        score += 1;
    }
    if has_copy_marker(&lower) {
        score -= 2;
    }
    score
}

fn preferred_index(c: &Contender, rules: &KeepRules) -> usize {
    let path = norm_path(&c.path);
    let parts: Vec<&str> = path.split('\\').collect();
    let folders = &parts[..parts.len().saturating_sub(1)];
    rules
        .preferred_roots
        .iter()
        .position(|r| {
            let r = norm_path(r);
            let r = r.trim_end_matches('\\');
            if r.is_empty() {
                return false;
            }
            if r.contains('\\') || r.contains(':') {
                path == r || path.starts_with(&format!("{r}\\"))
            } else {
                folders.iter().any(|part| *part == r)
            }
        })
        .unwrap_or(usize::MAX)
}

fn format_rank(c: &Contender, rules: &KeepRules) -> usize {
    rules
        .format_order
        .iter()
        .position(|e| e.eq_ignore_ascii_case(&c.ext))
        .unwrap_or(rules.format_order.len())
}

/// Creation date is only used when every contender has one and none looks like a copy
/// (created more than a day after it was last modified).
fn use_ctime(items: &[Contender]) -> bool {
    items
        .iter()
        .all(|c| c.ctime.is_some_and(|ct| ct > 0 && ct - c.mtime <= DAY_NANOS))
}

/// Sort key per contender; the tuple order is the rule order, so the sort is a total order.
type Key = (
    usize,
    usize,
    usize,
    Reverse<i64>,
    Reverse<i64>,
    Reverse<i64>,
    i64,
    usize,
    String,
);

fn keys(items: &[Contender], rules: &KeepRules) -> (Vec<Key>, bool) {
    let same_ext = items.windows(2).all(|w| w[0].ext.eq_ignore_ascii_case(&w[1].ext));
    let by_ctime = use_ctime(items);
    let keys = items
        .iter()
        .map(|c| {
            (
                preferred_index(c, rules),
                folder_rank(c, rules),
                format_rank(c, rules),
                Reverse(name_info(&c.path, rules.prefer_scan_names)),
                Reverse(c.meta_score),
                Reverse(if same_ext { c.size } else { 0 }),
                if by_ctime { c.ctime.unwrap_or(0) } else { c.mtime },
                c.path.len(),
                c.path.clone(),
            )
        })
        .collect();
    (keys, by_ctime)
}

/// Orders `items` best-to-keep first and returns the Vietnamese reason that decided between
/// the first two. With a single item the reason is empty.
pub fn rank(items: &mut Vec<Contender>, rules: &KeepRules) -> String {
    let (keys, by_ctime) = keys(items, rules);
    let mut idx: Vec<usize> = (0..items.len()).collect();
    idx.sort_by(|&a, &b| keys[a].cmp(&keys[b]));
    let reason = match idx.as_slice() {
        [a, b, ..] => decide(&keys[*a], &keys[*b], &items[*a], by_ctime, rules),
        _ => String::new(),
    };
    let sorted: Vec<Contender> = idx.iter().map(|&i| items[i].clone()).collect();
    *items = sorted;
    reason
}

/// Per-member explanation derived from the same keys that order the copies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeepDetail {
    pub path: String,
    pub rank: usize,
    pub factors: Vec<String>,
    pub summary: String,
}

fn effective_date(c: &Contender, by_ctime: bool) -> i64 {
    if by_ctime { c.ctime.unwrap_or(0) } else { c.mtime }
}

fn member_summary(a: &Key, b: &Key, by_ctime: bool) -> String {
    if a.0 != b.0 {
        "Không ở thư mục ưu tiên".to_string()
    } else if a.1 != b.1 {
        "Thư mục chưa phân loại".to_string()
    } else if a.2 != b.2 {
        "Định dạng ít ưu tiên hơn".to_string()
    } else if a.3 != b.3 {
        "Tên file ít thông tin hơn".to_string()
    } else if a.4 != b.4 {
        "Metadata ít đầy đủ hơn".to_string()
    } else if a.5 != b.5 {
        "Dung lượng nhỏ hơn".to_string()
    } else if a.6 != b.6 {
        if by_ctime {
            "Ngày tạo mới hơn".to_string()
        } else {
            "Ngày sửa mới hơn".to_string()
        }
    } else if a.7 != b.7 {
        "Đường dẫn dài hơn".to_string()
    } else {
        "Thứ tự chữ cái xếp sau".to_string()
    }
}

/// Explains each contender in input order: its rank in the keep order, positive factors that
/// apply to it and a short summary of why it is kept or loses to the kept copy.
pub fn explain(items: &[Contender], rules: &KeepRules) -> Vec<KeepDetail> {
    let (keys, by_ctime) = keys(items, rules);
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by(|&a, &b| keys[a].cmp(&keys[b]));
    let best = order.first().copied();
    let same_ext = items.windows(2).all(|w| w[0].ext.eq_ignore_ascii_case(&w[1].ext));
    items
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let rank = order.iter().position(|&x| x == i).unwrap_or(0);
            let mut factors: Vec<String> = Vec::new();
            if preferred_index(c, rules) != usize::MAX {
                factors.push("Thư mục ưu tiên".to_string());
            }
            if folder_rank(c, rules) == 0 {
                factors.push("Thư mục đã phân loại".to_string());
            }
            if format_rank(c, rules) < rules.format_order.len() {
                factors.push(format!("Định dạng ưu tiên ({})", c.ext.to_uppercase()));
            }
            if name_info(&c.path, rules.prefer_scan_names) > 0 {
                factors.push("Tên file đầy đủ thông tin".to_string());
            }
            if c.meta_score > 0 {
                factors.push("Metadata đầy đủ".to_string());
            }
            if items.len() > 1 {
                let others = || items.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, o)| o);
                if same_ext
                    && items.iter().any(|o| !std::ptr::eq(o, c) && c.size > o.size)
                    && others().all(|o| c.size >= o.size)
                {
                    factors.push("Dung lượng lớn hơn".to_string());
                }
                let date = effective_date(c, by_ctime);
                if items
                    .iter()
                    .enumerate()
                    .any(|(j, o)| j != i && date < effective_date(o, by_ctime))
                    && others().all(|o| date <= effective_date(o, by_ctime))
                {
                    factors.push(
                        if by_ctime {
                            "Ngày tạo cũ hơn"
                        } else {
                            "Ngày sửa cũ hơn"
                        }
                        .to_string(),
                    );
                }
                if items
                    .iter()
                    .enumerate()
                    .any(|(j, o)| j != i && c.path.len() < o.path.len())
                    && others().all(|o| c.path.len() <= o.path.len())
                {
                    factors.push("Đường dẫn ngắn hơn".to_string());
                }
            }
            let summary = if rank == 0 {
                "Được đề xuất giữ".to_string()
            } else if let Some(b) = best {
                member_summary(&keys[i], &keys[b], by_ctime)
            } else {
                String::new()
            };
            KeepDetail {
                path: c.path.clone(),
                rank,
                factors,
                summary,
            }
        })
        .collect()
}

fn decide(a: &Key, b: &Key, best: &Contender, by_ctime: bool, rules: &KeepRules) -> String {
    if a.0 != b.0 {
        "giữ bản nằm trong thư mục ưu tiên".to_string()
    } else if a.1 != b.1 {
        "giữ bản nằm trong thư mục đã phân loại".to_string()
    } else if a.2 != b.2 {
        format!("giữ bản có định dạng ưu tiên ({})", best.ext.to_uppercase())
    } else if a.3 != b.3 {
        let best_stem = file_stem(&best.path).to_lowercase();
        if !rules.prefer_scan_names && !has_scan_marker(&best_stem) {
            "giữ bản có tên file đầy đủ thông tin hơn (ưu tiên bản gốc không scan)".to_string()
        } else {
            "giữ bản có tên file đầy đủ thông tin hơn".to_string()
        }
    } else if a.4 != b.4 {
        "giữ bản có metadata đầy đủ hơn".to_string()
    } else if a.5 != b.5 {
        "cùng định dạng: giữ bản có dung lượng lớn hơn".to_string()
    } else if a.6 != b.6 {
        if by_ctime {
            "giữ bản có ngày tạo cũ hơn".to_string()
        } else {
            "giữ bản có ngày sửa cũ hơn".to_string()
        }
    } else if a.7 != b.7 {
        "cùng ngày: giữ bản có đường dẫn ngắn hơn".to_string()
    } else {
        "mọi tiêu chí bằng nhau: giữ bản đứng đầu theo thứ tự chữ cái".to_string()
    }
}
