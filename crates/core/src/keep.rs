//! "Which copy to keep" rules (docs/04), in priority order:
//! 1. preferred folder, 2. preferred format, 3. richer metadata, 4. larger size (same format),
//! 5. older creation date (falls back to modification date when the creation date is not
//!    trustworthy), then shorter path, then alphabetical.

use std::cmp::Reverse;

const DAY_NANOS: i64 = 86_400_000_000_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeepRules {
    /// Folder prefixes whose files are preferred. Compared case-insensitively.
    pub preferred_roots: Vec<String>,
    /// Extensions from most to least preferred; unlisted ones rank last.
    pub format_order: Vec<String>,
}

impl Default for KeepRules {
    fn default() -> Self {
        KeepRules {
            preferred_roots: Vec::new(),
            format_order: ["epub", "pdf", "mobi"].map(String::from).to_vec(),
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

fn norm_path(p: &str) -> String {
    p.replace('/', "\\").to_lowercase()
}

fn preferred_index(c: &Contender, rules: &KeepRules) -> usize {
    let path = norm_path(&c.path);
    rules
        .preferred_roots
        .iter()
        .position(|r| {
            let r = norm_path(r);
            let r = r.trim_end_matches('\\');
            !r.is_empty() && (path == r || path.starts_with(&format!("{r}\\")))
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
type Key = (usize, usize, Reverse<i64>, Reverse<i64>, i64, usize, String);

fn keys(items: &[Contender], rules: &KeepRules) -> (Vec<Key>, bool) {
    let same_ext = items.windows(2).all(|w| w[0].ext.eq_ignore_ascii_case(&w[1].ext));
    let by_ctime = use_ctime(items);
    let keys = items
        .iter()
        .map(|c| {
            (
                preferred_index(c, rules),
                format_rank(c, rules),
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
        [a, b, ..] => decide(&keys[*a], &keys[*b], &items[*a], by_ctime),
        _ => String::new(),
    };
    let sorted: Vec<Contender> = idx.iter().map(|&i| items[i].clone()).collect();
    *items = sorted;
    reason
}

fn decide(a: &Key, b: &Key, best: &Contender, by_ctime: bool) -> String {
    if a.0 != b.0 {
        "giữ bản nằm trong thư mục ưu tiên".to_string()
    } else if a.1 != b.1 {
        format!("giữ bản có định dạng ưu tiên ({})", best.ext.to_uppercase())
    } else if a.2 != b.2 {
        "giữ bản có metadata đầy đủ hơn".to_string()
    } else if a.3 != b.3 {
        "cùng định dạng: giữ bản có dung lượng lớn hơn".to_string()
    } else if a.4 != b.4 {
        if by_ctime {
            "giữ bản có ngày tạo cũ hơn".to_string()
        } else {
            "giữ bản có ngày sửa cũ hơn".to_string()
        }
    } else if a.5 != b.5 {
        "cùng ngày: giữ bản có đường dẫn ngắn hơn".to_string()
    } else {
        "mọi tiêu chí bằng nhau: giữ bản đứng đầu theo thứ tự chữ cái".to_string()
    }
}
