//! Bulk-rename rules (docs/05, FR-21): pure functions from a file's facts to a new name.
//!
//! Rules run in order on the file name without its extension; the extension is never touched.
//! Templates use `{title}`, `{author}`, `{year}`, `{isbn}`, `{topic}` and `{name}` (the current
//! name); `[ ... ]` is an optional group that disappears as a whole when one of its fields is
//! empty, and `\` escapes the next character.

use regex::RegexBuilder;

use crate::classify::is_junk_title;
use crate::normalize::fold_tokens;
use serde::{Deserialize, Serialize};

use crate::mover::MAX_PATH_CHARS;

const MAX_REGEX_BYTES: usize = 1 << 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaseMode {
    Lower,
    Upper,
    Title,
    Sentence,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NumberPosition {
    Prefix,
    Suffix,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Rule {
    Cleanup {
        #[serde(default)]
        underscores_to_spaces: bool,
        #[serde(default)]
        strip_copy_markers: bool,
        #[serde(default)]
        strip_brackets: bool,
        #[serde(default)]
        collapse_spaces: bool,
        #[serde(default)]
        trim: bool,
    },
    Case {
        mode: CaseMode,
    },
    FindReplace {
        find: String,
        #[serde(default)]
        replace: String,
        #[serde(default)]
        regex: bool,
        #[serde(default)]
        case_sensitive: bool,
    },
    Template {
        pattern: String,
    },
    Numbering {
        #[serde(default = "one")]
        start: u32,
        #[serde(default = "one")]
        step: u32,
        #[serde(default)]
        width: u32,
        position: NumberPosition,
        #[serde(default)]
        separator: String,
    },
}

fn one() -> u32 {
    1
}

/// The standard filename template: `Tên sách - Tác giả (năm)`, parts dropped when unknown.
pub const DEFAULT_TEMPLATE: &str = "{title}[ - {author}][ ({year})]";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleError(pub String);

impl std::fmt::Display for RuleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug, Clone, Default)]
pub struct Facts {
    /// Current file name without extension.
    pub stem: String,
    pub title: Option<String>,
    pub author: Option<String>,
    pub year: Option<i32>,
    pub isbn: Option<String>,
    pub topic: Option<String>,
    /// Position of the file in the selection (0-based), for numbering.
    pub index: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// The new name without extension; empty when `missing` is not.
    pub stem: String,
    /// Names of required fields that had no value (or `name` when the result is empty).
    pub missing: Vec<String>,
}

// ------------------------------------------------------------------ template

#[derive(Debug, Clone, PartialEq, Eq)]
enum Piece {
    Text(String),
    Field(&'static str),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Group {
    optional: bool,
    pieces: Vec<Piece>,
}

fn canonical_field(name: &str) -> Option<&'static str> {
    Some(match name.trim().to_lowercase().as_str() {
        "title" | "tieu_de" => "title",
        "author" | "tac_gia" => "author",
        "year" | "nam" => "year",
        "isbn" => "isbn",
        "topic" | "chu_de" => "topic",
        "name" | "ten" => "name",
        _ => return None,
    })
}

fn bad(msg: impl Into<String>) -> RuleError {
    RuleError(msg.into())
}

fn parse_template(p: &str) -> Result<Vec<Group>, RuleError> {
    let mut groups = Vec::new();
    let mut cur = Group {
        optional: false,
        pieces: vec![],
    };
    let mut text = String::new();
    let mut in_opt = false;
    let mut chars = p.chars();
    let flush = |text: &mut String, g: &mut Group| {
        if !text.is_empty() {
            g.pieces.push(Piece::Text(std::mem::take(text)));
        }
    };
    while let Some(c) = chars.next() {
        match c {
            '\\' => text.push(chars.next().ok_or_else(|| bad("Mẫu kết thúc bằng dấu \\ thừa."))?),
            '[' => {
                if in_opt {
                    return Err(bad("Không được lồng [ ] trong mẫu."));
                }
                flush(&mut text, &mut cur);
                if !cur.pieces.is_empty() {
                    groups.push(std::mem::replace(
                        &mut cur,
                        Group {
                            optional: true,
                            pieces: vec![],
                        },
                    ));
                } else {
                    cur.optional = true;
                }
                in_opt = true;
            }
            ']' => {
                if !in_opt {
                    return Err(bad("Thiếu [ tương ứng với ] trong mẫu."));
                }
                flush(&mut text, &mut cur);
                groups.push(std::mem::replace(
                    &mut cur,
                    Group {
                        optional: false,
                        pieces: vec![],
                    },
                ));
                in_opt = false;
            }
            '{' => {
                flush(&mut text, &mut cur);
                let mut name = String::new();
                loop {
                    match chars.next() {
                        Some('}') => break,
                        Some('{') | None => return Err(bad("Thiếu } đóng trường trong mẫu.")),
                        Some(ch) => name.push(ch),
                    }
                }
                let f = canonical_field(&name).ok_or_else(|| {
                    bad(format!(
                        "Trường “{{{name}}}” không tồn tại. Dùng title, author, year, isbn, topic, name."
                    ))
                })?;
                cur.pieces.push(Piece::Field(f));
            }
            '}' => return Err(bad("Thừa } trong mẫu.")),
            _ => text.push(c),
        }
    }
    if in_opt {
        return Err(bad("Thiếu ] đóng nhóm tùy chọn trong mẫu."));
    }
    flush(&mut text, &mut cur);
    if !cur.pieces.is_empty() {
        groups.push(cur);
    }
    if groups
        .iter()
        .all(|g| g.pieces.iter().all(|p| matches!(p, Piece::Text(_))))
    {
        return Err(bad("Mẫu cần ít nhất một trường như {title}."));
    }
    Ok(groups)
}

fn field_value(f: &str, facts: &Facts) -> Option<String> {
    let v = match f {
        "title" => facts.title.clone(),
        "author" => facts.author.clone(),
        "year" => facts.year.map(|y| y.to_string()),
        "isbn" => facts.isbn.clone(),
        "topic" => facts.topic.clone(),
        _ => Some(facts.stem.clone()),
    };
    v.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

fn render_template(groups: &[Group], facts: &Facts, missing: &mut Vec<String>) -> String {
    let mut out = String::new();
    for g in groups {
        let mut part = String::new();
        let mut absent = false;
        for p in &g.pieces {
            match p {
                Piece::Text(t) => part.push_str(t),
                Piece::Field(f) => match field_value(f, facts) {
                    Some(v) => part.push_str(&v),
                    None => {
                        absent = true;
                        if !g.optional && !missing.iter().any(|m| m == f) {
                            missing.push((*f).to_string());
                        }
                    }
                },
            }
        }
        if !absent {
            out.push_str(&part);
        }
    }
    out
}

// ------------------------------------------------------------------ doubtful names

/// Words of a file name that say nothing about the book.
const FILLER_WORDS: &[&str] = &["img", "scan", "dsc", "file", "document", "doc", "ebook", "book", "pdf"];

/// Why a name built from the embedded title deserves a second look, or `None`.
/// `junk_title`: the title is what a program left behind. `unrelated`: the new name keeps fewer
/// than a third of the words the file is known by.
pub fn doubt_reason(old_stem: &str, new_stem: &str, title: Option<&str>) -> Option<&'static str> {
    let title = title.map(str::trim).filter(|t| !t.is_empty())?;
    if is_junk_title(title) {
        return Some("junk_title");
    }
    let old: Vec<String> = fold_tokens(old_stem)
        .into_iter()
        .filter(|w| w.chars().count() >= 3 && w.chars().all(char::is_alphabetic) && !FILLER_WORDS.contains(&w.as_str()))
        .collect();
    let new = fold_tokens(new_stem);
    let joined = new.concat();
    let kept = old
        .iter()
        .filter(|w| joined.contains(w.as_str()) || new.iter().any(|n| n.len() >= 5 && w.contains(n.as_str())))
        .count();
    (kept * 3 < old.len()).then_some("unrelated")
}

// ------------------------------------------------------------------ other rules

fn compile(find: &str, regex: bool, case_sensitive: bool) -> Result<regex::Regex, RuleError> {
    let pat = if regex { find.to_string() } else { regex::escape(find) };
    RegexBuilder::new(&pat)
        .case_insensitive(!case_sensitive)
        .size_limit(MAX_REGEX_BYTES)
        .dfa_size_limit(MAX_REGEX_BYTES)
        .build()
        .map_err(|e| {
            bad(format!(
                "Biểu thức tìm không hợp lệ: {}",
                e.to_string().lines().last().unwrap_or("lỗi cú pháp").trim()
            ))
        })
}

fn collapse(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn cleanup(mut s: String, underscores: bool, copy: bool, brackets: bool, collapse_sp: bool, trim: bool) -> String {
    if underscores {
        s = s.replace('_', " ");
    }
    if brackets {
        s = regex::Regex::new(r"\[[^\]]*\]")
            .expect("static regex")
            .replace_all(&s, "")
            .into_owned();
    }
    if copy {
        let re = regex::Regex::new(r"(?i)(\s*\(\d{1,3}\)|\s*-\s*copy|\s*\(copy\)|^copy of\s+)\s*$|^copy of\s+")
            .expect("static regex");
        s = s.trim_end_matches(['.', ' ']).to_string();
        loop {
            let next = re.replace(&s, "").into_owned();
            if next == s {
                break;
            }
            s = next;
        }
    }
    if collapse_sp {
        s = collapse(&s);
    }
    if trim {
        s = s.trim().trim_end_matches(['.', ' ']).trim_start().to_string();
    }
    s
}

fn title_case(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut start = true;
    for c in s.chars() {
        if c.is_alphanumeric() {
            if start {
                out.extend(c.to_uppercase());
            } else {
                out.extend(c.to_lowercase());
            }
            start = false;
        } else {
            out.push(c);
            start = !(c == '\'' || c == '’');
        }
    }
    out
}

fn sentence_case(s: &str) -> String {
    let mut done = false;
    s.chars()
        .map(|c| {
            if !done && c.is_alphanumeric() {
                done = true;
                c.to_uppercase().collect::<String>()
            } else {
                c.to_lowercase().collect::<String>()
            }
        })
        .collect()
}

/// Checks a rule without running it on a file; the messages are shown to the user as they are.
pub fn validate(rule: &Rule) -> Result<(), RuleError> {
    match rule {
        Rule::Template { pattern } => parse_template(pattern).map(|_| ()),
        Rule::FindReplace {
            find,
            regex,
            case_sensitive,
            ..
        } => {
            if find.is_empty() {
                return Err(bad("Ô “Tìm” không được để trống."));
            }
            compile(find, *regex, *case_sensitive).map(|_| ())
        }
        Rule::Numbering { start, step, width, .. } => {
            if *step == 0 || *step > 1_000_000 || *start > 1_000_000_000 || *width > 12 {
                return Err(bad(
                    "Đánh số: bước từ 1 đến 1.000.000, độ rộng tối đa 12, bắt đầu tối đa 1.000.000.000.",
                ));
            }
            Ok(())
        }
        Rule::Cleanup { .. } | Rule::Case { .. } => Ok(()),
    }
}

pub fn validate_all(rules: &[Rule]) -> Result<(), RuleError> {
    if rules.is_empty() {
        return Err(bad("Cần ít nhất một quy tắc."));
    }
    rules
        .iter()
        .enumerate()
        .try_for_each(|(i, r)| validate(r).map_err(|e| bad(format!("Quy tắc {}: {e}", i + 1))))
}

/// Runs `rules` in order. Errors only for invalid rules; missing data is reported in the outcome.
pub fn apply_rules(rules: &[Rule], facts: &Facts) -> Result<Outcome, RuleError> {
    let mut stem = facts.stem.clone();
    let mut missing = Vec::new();
    for r in rules {
        validate(r)?;
        stem = match r {
            Rule::Cleanup {
                underscores_to_spaces,
                strip_copy_markers,
                strip_brackets,
                collapse_spaces,
                trim,
            } => cleanup(
                stem,
                *underscores_to_spaces,
                *strip_copy_markers,
                *strip_brackets,
                *collapse_spaces,
                *trim,
            ),
            Rule::Case { mode } => match mode {
                CaseMode::Lower => stem.to_lowercase(),
                CaseMode::Upper => stem.to_uppercase(),
                CaseMode::Title => title_case(&stem),
                CaseMode::Sentence => sentence_case(&stem),
            },
            Rule::FindReplace {
                find,
                replace,
                regex,
                case_sensitive,
            } => {
                let re = compile(find, *regex, *case_sensitive)?;
                if *regex {
                    re.replace_all(&stem, replace.as_str()).into_owned()
                } else {
                    re.replace_all(&stem, regex::NoExpand(replace)).into_owned()
                }
            }
            Rule::Template { pattern } => {
                let groups = parse_template(pattern)?;
                let f = Facts {
                    stem: stem.clone(),
                    ..facts.clone()
                };
                render_template(&groups, &f, &mut missing)
            }
            Rule::Numbering {
                start,
                step,
                width,
                position,
                separator,
            } => {
                let n = u64::from(*start) + facts.index as u64 * u64::from(*step);
                let num = format!("{n:0w$}", w = *width as usize);
                match position {
                    NumberPosition::Prefix => format!("{num}{separator}{stem}"),
                    NumberPosition::Suffix => format!("{stem}{separator}{num}"),
                }
            }
        };
    }
    let mut stem = clean_stem(&stem);
    if !missing.is_empty() {
        stem.clear();
    } else if stem.is_empty() {
        missing.push("name".into());
    }
    Ok(Outcome { stem, missing })
}

/// Windows-safe file name part: forbidden characters become `_`, no trailing dots or spaces.
pub fn clean_stem(s: &str) -> String {
    let replaced: String = s
        .chars()
        .map(|c| {
            if c.is_control() || "<>:\"/\\|?*".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    collapse(&replaced).trim_end_matches(['.', ' ']).to_string()
}

/// Cuts `stem` so that `<folder>\<stem>.<ext>` fits in `max_chars`; never splits a character and
/// never returns an empty or dot/space-terminated name from a non-empty one.
pub fn fit_stem(stem: &str, ext: &str, folder_chars: usize, max_chars: usize) -> String {
    let overhead = folder_chars + 1 + if ext.is_empty() { 0 } else { ext.chars().count() + 1 };
    let budget = max_chars.saturating_sub(overhead).min(200);
    if stem.chars().count() <= budget || budget == 0 {
        return stem.to_string();
    }
    let cut: String = stem.chars().take(budget).collect();
    cut.trim_end_matches(['.', ' ']).to_string()
}

pub const DEFAULT_MAX_PATH: usize = MAX_PATH_CHARS;
