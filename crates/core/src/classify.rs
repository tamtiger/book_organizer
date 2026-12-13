//! Topic suggestions from the signals we have (docs/05). A pure function: the caller supplies the
//! topics, learned rules and facts, so the result is deterministic and easy to test.
//!
//! Each matching signal has a fixed weight; a topic's score is `1 - prod(1 - weight)` (noisy-or),
//! the best topic wins, and every contributing signal is reported as a Vietnamese reason.

use std::collections::BTreeMap;

use crate::normalize::fold_tokens;

pub const W_SUBJECT: f64 = 0.85;
pub const W_TITLE: f64 = 0.65;
pub const W_FOLDER: f64 = 0.55;
pub const W_SEMANTIC_MAX: f64 = 0.85;
/// Similarity to a topic's centroid below this is noise; at `SEM_FULL` the signal is at full weight.
pub const SEM_FLOOR: f64 = 0.08;
pub const SEM_FULL: f64 = 0.25;
/// A topic needs this many assigned books before its content counts as a signal.
pub const SEM_MIN_EXAMPLES: usize = 3;
pub const W_RULE_AUTHOR: f64 = 0.95;
pub const W_RULE_FOLDER: f64 = 0.9;

#[derive(Debug, Clone, PartialEq)]
pub struct TopicDef {
    pub id: i64,
    pub name: String,
    pub keywords: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleKind {
    Author,
    Folder,
}

impl RuleKind {
    pub fn as_str(self) -> &'static str {
        match self {
            RuleKind::Author => "author",
            RuleKind::Folder => "folder",
        }
    }
    pub fn parse(s: &str) -> Option<RuleKind> {
        match s {
            "author" => Some(RuleKind::Author),
            "folder" => Some(RuleKind::Folder),
            _ => None,
        }
    }
}

/// A learned rule; `pattern` is already folded with [`rule_key`].
#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    pub kind: RuleKind,
    pub pattern: String,
    pub topic_id: i64,
}

#[derive(Debug, Clone, Default)]
pub struct Facts {
    pub title: Option<String>,
    pub author: Option<String>,
    pub subject: Option<String>,
    pub folder: Option<String>,
    pub is_scan: bool,
    /// Content similarity to each topic's assigned books (computed by the caller).
    pub semantic: Vec<Semantic>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Semantic {
    pub topic_id: i64,
    pub similarity: f64,
    pub examples: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thresholds {
    pub high: f64,
    pub low: f64,
}

impl Default for Thresholds {
    fn default() -> Self {
        Thresholds { high: 0.8, low: 0.5 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    High,
    Medium,
    Low,
}

impl Level {
    pub fn as_str(self) -> &'static str {
        match self {
            Level::High => "high",
            Level::Medium => "medium",
            Level::Low => "low",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reason {
    /// `subject`, `title`, `folder`, `rule_author` or `rule_folder`.
    pub signal: &'static str,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Suggestion {
    pub topic_id: Option<i64>,
    pub confidence: f64,
    pub level: Level,
    pub reasons: Vec<Reason>,
    pub is_scan: bool,
}

/// The key under which an author or folder rule is stored and matched.
pub fn rule_key(text: &str) -> String {
    fold_tokens(text).join(" ")
}

fn contains_phrase(tokens: &[String], phrase: &[String]) -> bool {
    !phrase.is_empty() && tokens.windows(phrase.len()).any(|w| w == phrase)
}

fn matched_keyword<'a>(tokens: &[String], topic: &'a TopicDef) -> Option<&'a str> {
    topic
        .keywords
        .iter()
        .find(|k| contains_phrase(tokens, &fold_tokens(k)))
        .map(String::as_str)
}

pub fn level_for(confidence: f64, t: &Thresholds) -> Level {
    if confidence >= t.high {
        Level::High
    } else if confidence >= t.low {
        Level::Medium
    } else {
        Level::Low
    }
}

pub fn suggest(facts: &Facts, topics: &[TopicDef], rules: &[Rule], t: &Thresholds) -> Suggestion {
    let subject = fold_tokens(facts.subject.as_deref().unwrap_or(""));
    let title = fold_tokens(facts.title.as_deref().unwrap_or(""));
    let folder = fold_tokens(facts.folder.as_deref().unwrap_or(""));
    let author_key = facts.author.as_deref().map(rule_key).unwrap_or_default();
    let folder_key = folder.join(" ");

    // topic id -> (weights, reasons)
    let mut found: BTreeMap<i64, (Vec<f64>, Vec<Reason>)> = BTreeMap::new();
    let mut add = |id: i64, w: f64, signal: &'static str, text: String| {
        let e = found.entry(id).or_default();
        e.0.push(w);
        e.1.push(Reason { signal, text });
    };
    for r in rules {
        match r.kind {
            RuleKind::Author if !author_key.is_empty() && r.pattern == author_key => {
                let name = topics
                    .iter()
                    .find(|x| x.id == r.topic_id)
                    .map_or("?", |x| x.name.as_str());
                add(
                    r.topic_id,
                    W_RULE_AUTHOR,
                    "rule_author",
                    format!("quy tắc bạn đã dạy: tác giả này thuộc “{name}”"),
                );
            }
            RuleKind::Folder if !folder_key.is_empty() && r.pattern == folder_key => {
                let name = topics
                    .iter()
                    .find(|x| x.id == r.topic_id)
                    .map_or("?", |x| x.name.as_str());
                add(
                    r.topic_id,
                    W_RULE_FOLDER,
                    "rule_folder",
                    format!("quy tắc bạn đã dạy: thư mục này thuộc “{name}”"),
                );
            }
            _ => {}
        }
    }
    for tp in topics {
        if let Some(k) = matched_keyword(&subject, tp) {
            add(
                tp.id,
                W_SUBJECT,
                "subject",
                format!("chủ đề nhúng trong sách khớp “{k}”"),
            );
        }
        if let Some(k) = matched_keyword(&title, tp) {
            add(tp.id, W_TITLE, "title", format!("tiêu đề chứa “{k}”"));
        }
        if let Some(k) = matched_keyword(&folder, tp) {
            add(tp.id, W_FOLDER, "folder", format!("tên thư mục khớp “{k}”"));
        } else if !folder.is_empty() && folder == fold_tokens(&tp.name) {
            add(
                tp.id,
                W_FOLDER,
                "folder",
                format!("thư mục cùng tên chủ đề “{}”", tp.name),
            );
        }
    }
    for s in &facts.semantic {
        if s.examples < SEM_MIN_EXAMPLES || s.similarity <= SEM_FLOOR {
            continue;
        }
        let strength = ((s.similarity - SEM_FLOOR) / (SEM_FULL - SEM_FLOOR)).clamp(0.0, 1.0);
        let name = topics
            .iter()
            .find(|x| x.id == s.topic_id)
            .map_or("?", |x| x.name.as_str());
        add(
            s.topic_id,
            W_SEMANTIC_MAX * strength,
            "semantic",
            format!(
                "nội dung giống {} sách bạn đã gán vào “{name}” ({}%)",
                s.examples,
                (s.similarity * 100.0).round() as i64
            ),
        );
    }
    let best = found
        .into_iter()
        .map(|(id, (ws, rs))| (id, 1.0 - ws.iter().map(|w| 1.0 - w).product::<f64>(), rs))
        // highest score; the lower topic id wins ties so the result is stable
        .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)));
    match best {
        Some((id, score, reasons)) => Suggestion {
            topic_id: Some(id),
            confidence: score,
            level: level_for(score, t),
            reasons,
            is_scan: facts.is_scan,
        },
        None => Suggestion {
            topic_id: None,
            confidence: 0.0,
            level: Level::Low,
            reasons: Vec::new(),
            is_scan: facts.is_scan,
        },
    }
}

/// Built-in starter topics (Vietnamese). Keywords are matched after diacritics are removed.
pub const TEMPLATE_VI: &[(&str, &[&str])] = &[
    (
        "Lập trình",
        &[
            "lập trình",
            "programming",
            "python",
            "java",
            "javascript",
            "rust",
            "golang",
            "sql",
            "giải thuật",
            "algorithm",
            "phần mềm",
            "software",
            "linux",
            "cơ sở dữ liệu",
            "database",
            "machine learning",
            "công nghệ thông tin",
            "developer",
            "clean code",
        ],
    ),
    (
        "Kinh tế",
        &[
            "kinh tế",
            "economics",
            "tài chính",
            "finance",
            "marketing",
            "quản trị",
            "management",
            "kế toán",
            "accounting",
            "business",
            "khởi nghiệp",
            "startup",
            "đầu tư",
            "investment",
        ],
    ),
    (
        "Văn học",
        &[
            "văn học",
            "tiểu thuyết",
            "novel",
            "truyện",
            "thơ",
            "poetry",
            "literature",
            "fiction",
        ],
    ),
    (
        "Khoa học",
        &[
            "khoa học",
            "science",
            "vật lý",
            "physics",
            "hóa học",
            "chemistry",
            "sinh học",
            "biology",
            "toán học",
            "mathematics",
            "thiên văn",
            "astronomy",
        ],
    ),
    (
        "Kỹ năng sống",
        &[
            "kỹ năng",
            "phát triển bản thân",
            "self help",
            "lãnh đạo",
            "leadership",
            "giao tiếp",
            "habits",
            "đắc nhân tâm",
        ],
    ),
    (
        "Giáo khoa",
        &["sách giáo khoa", "giáo khoa", "textbook", "bài tập", "ôn thi", "đề thi"],
    ),
    ("Lịch sử", &["lịch sử", "history", "chiến tranh", "cách mạng"]),
    (
        "Ngoại ngữ",
        &[
            "tiếng anh",
            "english",
            "ielts",
            "toeic",
            "ngữ pháp",
            "grammar",
            "từ vựng",
            "tiếng nhật",
            "tiếng hàn",
            "từ điển",
        ],
    ),
    (
        "Y học",
        &[
            "y học",
            "medicine",
            "giải phẫu",
            "anatomy",
            "dược",
            "sức khỏe",
            "điều dưỡng",
            "nursing",
        ],
    ),
    ("Khác", &[]),
];
