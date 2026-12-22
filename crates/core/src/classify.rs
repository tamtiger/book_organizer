//! Topic suggestions from the signals we have (docs/05). A pure function: the caller supplies the
//! topics, learned rules and facts, so the result is deterministic and easy to test.
//!
//! Each matching signal has a fixed weight; a topic's score is `1 - prod(1 - weight)` (noisy-or),
//! the best topic wins, and every contributing signal is reported as a Vietnamese reason.

use std::collections::{BTreeMap, HashMap};

use unicode_normalization::UnicodeNormalization;

use crate::normalize::fold_tokens;

pub const W_SUBJECT: f64 = 0.85;
/// A broad subject/folder match on a parent topic that has more specific children is only a
/// weak hint; a title keyword of the child should win over a generic embedded subject.
pub const W_SUBJECT_PARENT: f64 = 0.55;
pub const W_TITLE: f64 = 0.65;
pub const W_FOLDER: f64 = 0.55;
/// A title or subject that only hits one very broad phrase: listed for review, never bulk-assigned.
pub const W_GENERIC: f64 = 0.45;
const GENERIC_KEYWORDS: &[&str] = &["science", "khoa học", "war", "environment"];
/// A lone accented syllable never matches a name without marks ("Tra Loi" is not "trà"). These
/// phrases carry enough context to do so, and count wherever a topic lists their syllable.
const SYLLABLE_PHRASES: &[(&str, &[&str])] = &[
    (
        "toán",
        &[
            "toán cao cấp",
            "toán rời rạc",
            "toán đại cương",
            "toán lớp",
            "bài tập toán",
            "giải toán",
        ],
    ),
    (
        "luật",
        &[
            "bộ luật",
            "luật dân sự",
            "luật hình sự",
            "luật đất đai",
            "luật lao động",
            "luật doanh nghiệp",
            "luật thương mại",
        ],
    ),
    ("thuế", &["thuế thu nhập", "thuế giá trị", "luật thuế", "kê khai thuế"]),
    ("rượu", &["rượu vang"]),
    ("thiền", &["thiền định", "thiền tông"]),
    ("trà", &["trà đạo"]),
    ("truyện", &["truyện ngắn", "truyện tranh", "truyện cười"]),
    ("điện", &["mạch điện", "điện công nghiệp", "điện tử"]),
    ("đảng", &["đảng cộng sản"]),
];
/// Template author keywords (for example a genre author such as R. L. Stine).
pub const W_AUTHOR: f64 = 0.8;
/// Semantic similarity is a supporting signal: on its own it can reach `Medium` at most.
pub const W_SEMANTIC_MAX: f64 = 0.6;
/// Similarity below `SEM_FLOOR` is noise and at `SEM_FULL` the signal is at full weight.
pub const SEM_FLOOR: f64 = 0.18;
pub const SEM_FULL: f64 = 0.42;
/// Only a similarity at least this high (confidence >= 0.5 at default thresholds) becomes a
/// semantic suggestion; weaker matches stay unclassified instead of showing a wrong guess.
pub const SEM_SUGGEST: f64 = 0.38;
/// The best topic must be this far ahead of the runner-up, or the title is too ambiguous.
pub const SEM_MARGIN: f64 = 0.05;
/// Titles with fewer content words need a much stronger match before a semantic guess is trusted.
pub const SEM_MIN_WORDS: usize = 3;
pub const SEM_SHORT_FULL: f64 = 0.55;
/// Number of nearest assigned books averaged per topic.
pub const SEM_TOP_K: usize = 3;
/// A topic needs this many assigned books before its content counts as a signal.
pub const SEM_MIN_EXAMPLES: usize = 3;
pub const W_RULE_AUTHOR: f64 = 0.95;
pub const W_RULE_FOLDER: f64 = 0.9;

#[derive(Debug, Clone, PartialEq)]
pub struct TopicDef {
    pub id: i64,
    pub name: String,
    pub parent_id: Option<i64>,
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

/// Lower-case NFC tokens that keep their Vietnamese diacritics.
fn preserving_tokens(text: &str) -> Vec<String> {
    text.nfc()
        .collect::<String>()
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .map(String::from)
        .collect()
}

/// Base letters plus sorted combining marks of a preserved token. Tone placement may move the
/// mark to another vowel ("hóa"/"hoá", "khỏe"/"khoẻ") without changing the word, while a different
/// mark ("thơ"/"thở", "toán"/"toàn") still differs.
fn accent_key(token: &str) -> (String, Vec<u32>) {
    let mut base = String::new();
    let mut marks = Vec::new();
    for c in token.nfd() {
        if ('\u{0300}'..='\u{036f}').contains(&c) {
            marks.push(c as u32);
        } else {
            // `đ` stays itself: it is another letter than `d`, not a `d` with a mark
            base.push(c);
        }
    }
    marks.sort_unstable();
    (base, marks)
}

fn same_accent(a: &str, b: &str) -> bool {
    a == b || accent_key(a) == accent_key(b)
}

/// Whether a folded token is a syllable rather than an abbreviation such as "bds".
fn has_vowel(token: &str) -> bool {
    token.contains(['a', 'e', 'i', 'o', 'u', 'y'])
}

/// Folded tokens aligned one-to-one with [`preserving_tokens`] (same length and positions).
fn folded_tokens_of(preserved: &[String]) -> Vec<String> {
    preserved
        .iter()
        .map(|t| fold_tokens(t).into_iter().next().unwrap_or_default())
        .collect()
}

/// Whether a title is a placeholder or what an office program left behind.
pub fn is_junk_title(title: &str) -> bool {
    let lower: String = title.trim().nfc().collect::<String>().to_lowercase();
    matches!(
        lower.as_str(),
        "tài liệu không có tiêu đề"
            | "tài liệu chưa có tiêu đề"
            | "không có tiêu đề"
            | "không tiêu đề"
            | "untitled"
            | "untitled document"
            | "no title"
            | "document"
            | "powerpoint presentation"
            | "presentation1"
            | "slide 1"
    ) || [
        "microsoft word -",
        "microsoft powerpoint -",
        "new microsoft ",
        "bản sao của ",
        "copy of ",
    ]
    .iter()
    .any(|start| lower.starts_with(start))
        || [".doc", ".docx", ".ppt", ".pptx", ".xls", ".xlsx", ".indd", ".pmd"]
            .iter()
            .any(|ext| lower.ends_with(ext))
}

/// A placeholder title must not hide the real name in the file name.
pub fn effective_title(title: Option<&str>, path: &str) -> Option<String> {
    let title = title.map(str::trim).filter(|t| !t.is_empty());
    let placeholder = title.is_some_and(is_junk_title);
    if let Some(t) = title.filter(|_| !placeholder) {
        return Some(t.to_string());
    }
    let stem = std::path::Path::new(path)
        .file_stem()?
        .to_string_lossy()
        .trim()
        .to_string();
    (!stem.is_empty()).then_some(stem)
}

/// Keeps at most one semantic candidate: the best topic only when it is clearly ahead of the
/// runner-up, above the floor (or a higher bar for very short titles) and supported by enough
/// assigned examples.
pub fn choose_semantic(mut cands: Vec<Semantic>, words: usize) -> Vec<Semantic> {
    cands.retain(|s| s.examples >= SEM_MIN_EXAMPLES && s.similarity > SEM_FLOOR);
    cands.sort_by(|a, b| b.similarity.total_cmp(&a.similarity).then(a.topic_id.cmp(&b.topic_id)));
    let Some(best) = cands.first().copied() else {
        return Vec::new();
    };
    let second = cands.get(1).map_or(0.0, |s| s.similarity);
    let floor = if words < SEM_MIN_WORDS {
        SEM_SHORT_FULL
    } else {
        SEM_FLOOR.max(SEM_SUGGEST)
    };
    if best.similarity < floor || best.similarity - second < SEM_MARGIN {
        return Vec::new();
    }
    vec![best]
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

struct KeywordEntry {
    topic_idx: usize,
    original: String,
    folded: Vec<String>,
    preserved: Vec<String>,
}

/// Topic keywords folded once and indexed by their first token, so matching a whole library does
/// not re-fold every keyword for every book (a template with many topics has hundreds of them).
pub struct PreparedTopics<'a> {
    pub topics: &'a [TopicDef],
    by_first: HashMap<String, Vec<KeywordEntry>>,
    folded_names: Vec<Vec<String>>,
    preserved_names: Vec<Vec<String>>,
    /// True for a topic that has at least one direct child (its own keywords are broad).
    has_children: Vec<bool>,
}

impl<'a> PreparedTopics<'a> {
    pub fn new(topics: &'a [TopicDef]) -> Self {
        let mut by_first: HashMap<String, Vec<KeywordEntry>> = HashMap::new();
        for (idx, tp) in topics.iter().enumerate() {
            let implied = SYLLABLE_PHRASES
                .iter()
                .filter(|(word, _)| {
                    tp.keywords
                        .iter()
                        .any(|k| same_accent(&preserving_tokens(k).join(" "), word))
                })
                .flat_map(|(_, phrases)| phrases.iter().copied());
            for k in tp.keywords.iter().map(String::as_str).chain(implied) {
                let preserved = preserving_tokens(k);
                let folded = folded_tokens_of(&preserved);
                if let Some(first) = folded.first() {
                    by_first.entry(first.clone()).or_default().push(KeywordEntry {
                        topic_idx: idx,
                        original: k.to_string(),
                        folded,
                        preserved,
                    });
                }
            }
        }
        let folded_names = topics
            .iter()
            .map(|t| folded_tokens_of(&preserving_tokens(&t.name)))
            .collect();
        let preserved_names = topics.iter().map(|t| preserving_tokens(&t.name)).collect();
        let mut has_children = vec![false; topics.len()];
        for t in topics {
            if let Some(pid) = t.parent_id
                && let Some(pos) = topics.iter().position(|x| x.id == pid)
            {
                has_children[pos] = true;
            }
        }
        PreparedTopics {
            topics,
            by_first,
            folded_names,
            preserved_names,
            has_children,
        }
    }

    /// First keyword matching each topic in `tokens`, indexed by topic position, together with its
    /// token count (longer phrases are more specific and win over shorter ones).
    fn matches<'b>(&'b self, folded: &[String], preserved: &[String]) -> Vec<Option<(&'b str, usize)>> {
        let mut out: Vec<Option<(&'b str, usize)>> = vec![None; self.topics.len()];
        let mut best_len = vec![0usize; self.topics.len()];
        for i in 0..folded.len() {
            let Some(cands) = self.by_first.get(&folded[i]) else {
                continue;
            };
            for entry in cands {
                let len = entry.folded.len();
                if len == 0 || i + len > folded.len() || len <= best_len[entry.topic_idx] {
                    continue;
                }
                let ok = (0..len).all(|j| {
                    if folded[i + j] != entry.folded[j] {
                        return false;
                    }
                    let keyword_accented = entry.folded[j] != entry.preserved[j];
                    let text_accented = folded[i + j] != preserved[i + j];
                    // If both sides carry diacritics they must agree up to tone placement; an
                    // unaccented source (common in file names) is still accepted through the
                    // folded form.
                    if keyword_accented && text_accented {
                        return same_accent(&preserved[i + j], &entry.preserved[j]);
                    }
                    // A lone accented syllable says too little when the source has no marks:
                    // "Tra Loi" is not "trà" and "Do Dang" is not "đảng".
                    !(len == 1 && keyword_accented && has_vowel(&entry.folded[j]))
                });
                if ok {
                    best_len[entry.topic_idx] = len;
                    out[entry.topic_idx] = Some((entry.original.as_str(), len));
                }
            }
        }
        out
    }

    fn name_matches(&self, topic_idx: usize, folded: &[String], preserved: &[String]) -> bool {
        let want_folded = &self.folded_names[topic_idx];
        let want_preserved = &self.preserved_names[topic_idx];
        if folded.is_empty() || folded.len() != want_folded.len() {
            return false;
        }
        (0..folded.len()).all(|j| {
            if folded[j] != want_folded[j] {
                return false;
            }
            let keyword_accented = want_folded[j] != want_preserved[j];
            let text_accented = folded[j] != preserved[j];
            !(keyword_accented && text_accented && !same_accent(&preserved[j], &want_preserved[j]))
        })
    }
}

/// Whether an existing assignment is backed by the improved keyword matching: a title/subject
/// keyword, the topic name as the folder, or a folder phrase of at least `min_folder_tokens`
/// words. Used to keep old folder-only or diacritic-collision assignments out of the semantic
/// neighbour index without deleting any user data.
pub fn assignment_supported(
    prepared: &PreparedTopics<'_>,
    facts: &Facts,
    topic_id: i64,
    min_folder_tokens: usize,
) -> bool {
    let Some(idx) = prepared.topics.iter().position(|t| t.id == topic_id) else {
        return false;
    };
    let title_pres = preserving_tokens(facts.title.as_deref().unwrap_or(""));
    let title_fold = folded_tokens_of(&title_pres);
    let subject_pres = preserving_tokens(facts.subject.as_deref().unwrap_or(""));
    let subject_fold = folded_tokens_of(&subject_pres);
    let author_pres = preserving_tokens(facts.author.as_deref().unwrap_or(""));
    let author_fold = folded_tokens_of(&author_pres);
    let folder_pres = preserving_tokens(facts.folder.as_deref().unwrap_or(""));
    let folder_fold = folded_tokens_of(&folder_pres);
    if prepared.matches(&title_fold, &title_pres)[idx].is_some()
        || prepared.matches(&subject_fold, &subject_pres)[idx].is_some()
        || prepared.matches(&author_fold, &author_pres)[idx].is_some()
    {
        return true;
    }
    prepared.matches(&folder_fold, &folder_pres)[idx].is_some_and(|(_, n)| n >= min_folder_tokens)
        || prepared.name_matches(idx, &folder_fold, &folder_pres)
}

/// Whether the old (diacritic-folding, folder-inclusive) template matcher would have assigned
/// `topic_id` to these facts. Used only by the one-time legacy assignment reclassification so a
/// manual assignment that the template could not have produced is left untouched.
pub fn legacy_template_matched(facts: &Facts, topics: &[TopicDef], topic_id: i64) -> bool {
    let Some(tp) = topics.iter().find(|t| t.id == topic_id) else {
        return false;
    };
    let title = fold_tokens(facts.title.as_deref().unwrap_or(""));
    let subject = fold_tokens(facts.subject.as_deref().unwrap_or(""));
    let folder = fold_tokens(facts.folder.as_deref().unwrap_or(""));
    let fields = [&title, &subject, &folder];
    for k in &tp.keywords {
        let phrase = fold_tokens(k);
        if phrase.is_empty() {
            continue;
        }
        if fields
            .iter()
            .any(|tokens| tokens.windows(phrase.len()).any(|w| w == phrase.as_slice()))
        {
            return true;
        }
    }
    let name = fold_tokens(&tp.name);
    !name.is_empty() && folder == name
}

pub fn suggest_matches_prepared(
    facts: &Facts,
    prepared: &PreparedTopics<'_>,
    rules: &[Rule],
    t: &Thresholds,
) -> Vec<Suggestion> {
    let topics = prepared.topics;
    let title_pres = preserving_tokens(facts.title.as_deref().unwrap_or(""));
    let title_fold = folded_tokens_of(&title_pres);
    let subject_pres = preserving_tokens(facts.subject.as_deref().unwrap_or(""));
    let subject_fold = folded_tokens_of(&subject_pres);
    let author_pres = preserving_tokens(facts.author.as_deref().unwrap_or(""));
    let author_fold = folded_tokens_of(&author_pres);
    let folder_pres = preserving_tokens(facts.folder.as_deref().unwrap_or(""));
    let folder_fold = folded_tokens_of(&folder_pres);
    let author_key = facts.author.as_deref().map(rule_key).unwrap_or_default();
    let folder_key = folder_fold.join(" ");
    let child_ids: std::collections::HashSet<i64> =
        topics.iter().filter(|t| t.parent_id.is_some()).map(|t| t.id).collect();

    // topic id -> (weights, reasons, longest matched keyword in tokens, is a child topic)
    let mut found: BTreeMap<i64, (Vec<f64>, Vec<Reason>, usize, bool)> = BTreeMap::new();
    let mut add = |id: i64, w: f64, signal: &'static str, text: String, specific: usize| {
        let e = found.entry(id).or_default();
        e.0.push(w);
        e.1.push(Reason { signal, text });
        e.2 = e.2.max(specific);
        e.3 |= child_ids.contains(&id);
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
                    0,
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
                    0,
                );
            }
            _ => {}
        }
    }
    let subject_hits = prepared.matches(&subject_fold, &subject_pres);
    let title_hits = prepared.matches(&title_fold, &title_pres);
    let author_hits = prepared.matches(&author_fold, &author_pres);
    let folder_hits = prepared.matches(&folder_fold, &folder_pres);
    // If a specific child topic matched a direct signal (title/author/folder), its parent topic
    // must not win by adding a broad subject/title keyword match (for example subject "Văn học"
    // should not beat child "Truyện ngắn - Tản văn" matched by the title).
    let idx_of_id: HashMap<i64, usize> = topics.iter().enumerate().map(|(i, t)| (t.id, i)).collect();
    let mut has_direct_child_hit = vec![false; topics.len()];
    for j in 0..topics.len() {
        let direct = title_hits[j].is_some()
            || author_hits[j].is_some()
            || folder_hits[j].is_some()
            || prepared.name_matches(j, &folder_fold, &folder_pres);
        if !direct {
            continue;
        }
        let mut cur = topics[j].parent_id;
        for _ in 0..64 {
            let Some(pid) = cur else { break };
            let Some(&pi) = idx_of_id.get(&pid) else { break };
            has_direct_child_hit[pi] = true;
            cur = topics[pi].parent_id;
        }
    }
    for (idx, tp) in topics.iter().enumerate() {
        let has_children = prepared.has_children[idx];
        let folder_is_name = prepared.name_matches(idx, &folder_fold, &folder_pres);
        if has_children && !folder_is_name && has_direct_child_hit[idx] {
            continue;
        }
        if let Some((k, n)) = subject_hits[idx] {
            // A broad parent keyword inside metadata is weaker than a child title match.
            let w = match () {
                _ if GENERIC_KEYWORDS.contains(&k) => W_GENERIC,
                _ if has_children => W_SUBJECT_PARENT,
                _ => W_SUBJECT,
            };
            add(tp.id, w, "subject", format!("chủ đề nhúng trong sách khớp “{k}”"), n);
        }
        if let Some((k, n)) = title_hits[idx] {
            let w = if GENERIC_KEYWORDS.contains(&k) {
                W_GENERIC
            } else {
                W_TITLE
            };
            add(tp.id, w, "title", format!("tiêu đề chứa “{k}”"), n);
        }
        if let Some((k, n)) = author_hits[idx] {
            add(tp.id, W_AUTHOR, "author", format!("tác giả khớp “{k}”"), n);
        }
        let folder_is_name = prepared.name_matches(idx, &folder_fold, &folder_pres);
        if folder_is_name {
            let name_len = prepared.folded_names[idx].len().max(1);
            if let Some((k, n)) = folder_hits[idx] {
                add(
                    tp.id,
                    W_FOLDER,
                    "folder",
                    format!("tên thư mục khớp “{k}”"),
                    n.max(name_len),
                );
            } else {
                add(
                    tp.id,
                    W_FOLDER,
                    "folder",
                    format!("thư mục cùng tên chủ đề “{}”", tp.name),
                    name_len,
                );
            }
        } else if let Some((k, n)) = folder_hits[idx]
            && !has_children
        {
            add(tp.id, W_FOLDER, "folder", format!("tên thư mục khớp “{k}”"), n);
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
        let used = s.examples.min(SEM_TOP_K);
        add(
            s.topic_id,
            W_SEMANTIC_MAX * strength,
            "semantic",
            format!(
                "tiêu đề tương tự {} sách bạn đã gán vào “{name}” ({}%)",
                used,
                (s.similarity * 100.0).round() as i64
            ),
            0,
        );
    }
    let mut out: Vec<(Suggestion, usize, bool)> = found
        .into_iter()
        .map(|(id, (ws, rs, specific, is_child))| {
            let score = 1.0 - ws.iter().map(|w| 1.0 - w).product::<f64>();
            (
                Suggestion {
                    topic_id: Some(id),
                    confidence: score,
                    level: level_for(score, t),
                    reasons: rs,
                    is_scan: facts.is_scan,
                },
                specific,
                is_child,
            )
        })
        .collect();
    // Highest score first; then the more specific keyword phrase, a child topic over its
    // parent, and finally the lower topic id.
    out.sort_by(|(a, sa, ca), (b, sb, cb)| {
        b.confidence
            .total_cmp(&a.confidence)
            .then_with(|| sb.cmp(sa))
            .then_with(|| cb.cmp(ca))
            .then(a.topic_id.cmp(&b.topic_id))
    });
    out.into_iter().map(|(s, _, _)| s).collect()
}

pub fn suggest_matches(facts: &Facts, topics: &[TopicDef], rules: &[Rule], t: &Thresholds) -> Vec<Suggestion> {
    let prepared = PreparedTopics::new(topics);
    suggest_matches_prepared(facts, &prepared, rules, t)
}

pub fn suggest_prepared(facts: &Facts, prepared: &PreparedTopics<'_>, rules: &[Rule], t: &Thresholds) -> Suggestion {
    let mut all = suggest_matches_prepared(facts, prepared, rules, t);
    if all.is_empty() {
        Suggestion {
            topic_id: None,
            confidence: 0.0,
            level: Level::Low,
            reasons: Vec::new(),
            is_scan: facts.is_scan,
        }
    } else {
        all.remove(0)
    }
}

pub fn suggest(facts: &Facts, topics: &[TopicDef], rules: &[Rule], t: &Thresholds) -> Suggestion {
    let prepared = PreparedTopics::new(topics);
    suggest_prepared(facts, &prepared, rules, t)
}

/// Built-in starter topics (Vietnamese). Keywords are matched after diacritics are removed.
pub const TEMPLATE_VI: &[(&str, &[&str])] = &[
    (
        "Văn học",
        &[
            "văn học",
            "tiểu thuyết",
            "truyện",
            "truyện ngắn",
            "tản văn",
            "thơ ca",
            "bài thơ",
            "tập thơ",
            "tuyển tập thơ",
            "thơ tình",
            "nhà thơ",
            "thi ca",
            "văn học kinh điển",
            "tác phẩm kinh điển",
            "bút ký",
            "phê bình văn học",
            "nguyễn nhật ánh",
            "literature",
            "fiction",
            "novel",
            "poetry",
            "classic",
            "short story",
            "essay",
        ],
    ),
    (
        "Thiếu nhi",
        &[
            "thiếu nhi",
            "sách thiếu nhi",
            "truyện thiếu nhi",
            "văn học thiếu nhi",
            "nhi đồng",
            "mầm non",
            "mẫu giáo",
            "sách tranh",
            "truyện cổ tích",
            "đồng dao",
            "children",
            "children's books",
            "kids",
            "picture book",
            "fairy tale",
        ],
    ),
    (
        "Manga - Comic",
        &[
            "manga",
            "comic",
            "truyện tranh",
            "manhwa",
            "manhua",
            "graphic novel",
            "anime",
            "comics",
        ],
    ),
    (
        "Kinh tế - Quản trị",
        &[
            "kinh tế",
            "kinh doanh",
            "quản trị",
            "lãnh đạo",
            "marketing",
            "bán hàng",
            "tài chính",
            "ngân hàng",
            "chứng khoán",
            "bất động sản",
            "bđs",
            "đầu tư",
            "khởi nghiệp",
            "làm giàu",
            "doanh nghiệp",
            "doanh nhân",
            "thương hiệu",
            "quảng cáo",
            "tiếp thị",
            "apple",
            "kế toán",
            "kiểm toán",
            "thuế",
            "nhân sự",
            "việc làm",
            "thương mại",
            "business",
            "economics",
            "management",
            "leadership",
            "finance",
            "accounting",
            "investment",
            "sales",
            "startup",
            "entrepreneur",
        ],
    ),
    (
        "Tâm lý - Kỹ năng sống",
        &[
            "tâm lý",
            "tâm lý học",
            "kỹ năng sống",
            "phát triển bản thân",
            "đắc nhân tâm",
            "thói quen",
            "giao tiếp",
            "thuyết phục",
            "nghị lực",
            "thành công",
            "hạnh phúc",
            "chánh niệm",
            "tự giúp",
            "rèn luyện nhân cách",
            "selfhelp",
            "kỹ năng mềm",
            "tư duy tích cực",
            "self help",
            "self-help",
            "psychology",
            "habits",
            "mindset",
            "mindfulness",
            "confidence",
            "success",
            "personal development",
        ],
    ),
    (
        "Nuôi dạy con - Gia đình",
        &[
            "nuôi dạy con",
            "nuôi con",
            "dạy con",
            "dạy trẻ",
            "nuôi dạy trẻ",
            "làm cha mẹ",
            "cẩm nang làm cha mẹ",
            "cha mẹ",
            "gia đình",
            "hôn nhân",
            "tình mẫu tử",
            "tình phụ tử",
            "parenting",
            "family",
            "marriage",
            "child care",
            "baby care",
        ],
    ),
    (
        "Giáo dục - Giáo trình",
        &[
            "giáo dục",
            "giáo trình",
            "sư phạm",
            "giảng dạy",
            "dạy học",
            "giáo khoa",
            "sách giáo khoa",
            "tham khảo",
            "luyện thi",
            "ôn thi",
            "đề thi",
            "bài tập",
            "học tập",
            "textbook",
            "study guide",
            "exam",
            "education",
            "teaching",
        ],
    ),
    (
        "Ngoại ngữ - Từ điển",
        &[
            "ngoại ngữ",
            "tiếng anh",
            "tiếng nhật",
            "tiếng hàn",
            "tiếng trung",
            "tiếng hoa",
            "tiếng pháp",
            "tiếng đức",
            "tiếng tây ban nha",
            "ielts",
            "toeic",
            "toefl",
            "jlpt",
            "topik",
            "hsk",
            "ngữ pháp",
            "từ vựng",
            "từ điển",
            "dictionary",
            "english",
            "japanese",
            "korean",
            "chinese",
            "french",
            "language study",
            "grammar",
            "vocabulary",
        ],
    ),
    (
        "Lịch sử - Địa lý",
        &[
            "lịch sử",
            "địa lý",
            "địa lý học",
            "lịch sử việt nam",
            "lịch sử thế giới",
            "khảo cổ",
            "cổ sử",
            "history",
            "geography",
            "archaeology",
        ],
    ),
    (
        "Chính trị - Pháp lý - Triết học",
        &[
            "chính trị",
            "pháp luật",
            "pháp lý",
            "luật",
            "hiến pháp",
            "triết học",
            "tư tưởng",
            "mác lê nin",
            "hồ chí minh",
            "đảng",
            "nhà nước",
            "chủ nghĩa",
            "politics",
            "political",
            "law",
            "legal",
            "philosophy",
        ],
    ),
    (
        "Tôn giáo - Tâm linh",
        &[
            "tôn giáo",
            "tâm linh",
            "phật giáo",
            "phật học",
            "kinh phật",
            "công giáo",
            "thiên chúa",
            "kinh thánh",
            "hồi giáo",
            "kinh dịch",
            "phong thủy",
            "tướng số",
            "religion",
            "buddhism",
            "christianity",
            "bible",
            "islam",
            "spirituality",
            "feng shui",
        ],
    ),
    (
        "Khoa học - Toán học",
        &[
            "khoa học",
            "khoa học tự nhiên",
            "toán học",
            "toán",
            "vật lý",
            "hóa học",
            "sinh học",
            "thiên văn",
            "vũ trụ",
            "địa chất",
            "khí tượng",
            "môi trường",
            "science",
            "mathematics",
            "math",
            "physics",
            "chemistry",
            "biology",
            "astronomy",
            "geology",
            "environment",
        ],
    ),
    (
        "Công nghệ thông tin - Lập trình",
        &[
            "lập trình",
            "tin học",
            "công nghệ thông tin",
            "công nghệ phần mềm",
            "python",
            "java",
            "javascript",
            "typescript",
            "rust",
            "golang",
            "cpp",
            "c sharp",
            "sql",
            "database",
            "cơ sở dữ liệu",
            "thuật toán",
            "cấu trúc dữ liệu",
            "machine learning",
            "deep learning",
            "học máy",
            "học sâu",
            "mạng nơ ron",
            "neural network",
            "trí tuệ nhân tạo",
            "chatgpt",
            "prompt",
            "llm",
            "gemini",
            "windows",
            "linux",
            "máy tính",
            "mạng máy tính",
            "an ninh mạng",
            "lập trình web",
            "developer",
            "programming",
            "software",
            "computer",
            "algorithm",
            "data science",
            "cybersecurity",
            "devops",
        ],
    ),
    (
        "Kỹ thuật - Công nghệ",
        &[
            "kỹ thuật",
            "công nghệ",
            "cơ khí",
            "điện",
            "điện tử",
            "tự động hóa",
            "xây dựng",
            "kiến trúc",
            "thiết kế xây dựng",
            "công nghệ thực phẩm",
            "dầu khí",
            "giao thông",
            "engineering",
            "technology",
            "mechanical",
            "electrical",
            "electronics",
            "automation",
            "architecture",
            "construction",
            "food technology",
        ],
    ),
    (
        "Y học - Sức khỏe",
        &[
            "y học",
            "y khoa",
            "y thuật",
            "y dược",
            "dược học",
            "bệnh học",
            "chẩn đoán",
            "điều trị",
            "giải phẫu",
            "sinh lý",
            "dinh dưỡng",
            "sức khỏe",
            "chăm sóc sức khỏe",
            "tâm thần",
            "nha khoa",
            "đông y",
            "medicine",
            "medical",
            "health",
            "nutrition",
            "anatomy",
            "nursing",
            "disease",
            "therapy",
            "dental",
        ],
    ),
    (
        "Nông nghiệp - Làm vườn - Thú nuôi",
        &[
            "nông nghiệp",
            "nông lâm ngư nghiệp",
            "làm vườn",
            "trồng trọt",
            "chăn nuôi",
            "thú nuôi",
            "thú cưng",
            "cây cảnh",
            "hoa lan",
            "bonsai",
            "nuôi chim",
            "nuôi cá",
            "thủy sản",
            "lâm nghiệp",
            "gardening",
            "farming",
            "pets",
            "pet care",
            "agriculture",
            "aquaculture",
        ],
    ),
    (
        "Nấu ăn - Nội trợ",
        &[
            "nấu ăn",
            "ẩm thực",
            "món ăn",
            "công thức nấu",
            "nội trợ",
            "nữ công gia chánh",
            "làm bánh",
            "đồ uống",
            "cà phê",
            "pha chế",
            "cooking",
            "cookbook",
            "recipe",
            "food",
            "beverage",
            "baking",
        ],
    ),
    (
        "Tiểu sử - Hồi ký",
        &[
            "tiểu sử",
            "hồi ký",
            "tự truyện",
            "chân dung nhân vật",
            "biography",
            "autobiography",
            "memoir",
        ],
    ),
    (
        "Văn hóa - Nghệ thuật - Du lịch",
        &[
            "văn hóa",
            "văn hóa học",
            "nghệ thuật",
            "mỹ thuật",
            "hội họa",
            "điêu khắc",
            "nhiếp ảnh",
            "thời trang",
            "âm nhạc",
            "du lịch",
            "danh lam thắng cảnh",
            "culture",
            "art",
            "painting",
            "photography",
            "fashion",
            "music",
            "travel",
            "tourism",
        ],
    ),
    (
        "Thể thao - Giải trí",
        &[
            "thể thao",
            "thể dục",
            "bóng đá",
            "bóng rổ",
            "cầu lông",
            "bơi lội",
            "võ thuật",
            "cờ vua",
            "cờ tướng",
            "cờ vây",
            "trò chơi",
            "board game",
            "giải trí",
            "sở thích",
            "sports",
            "fitness",
            "football",
            "soccer",
            "martial arts",
            "chess",
            "recreation",
            "hobby",
            "hobbies",
            "puzzle",
            "humor",
        ],
    ),
    (
        "Truyền thông - Báo chí",
        &[
            "truyền thông",
            "báo chí",
            "tạp chí",
            "truyền thông đại chúng",
            "journalism",
            "media",
            "communication",
            "newspaper",
            "magazine",
        ],
    ),
    (
        "Tổng hợp - Bách khoa",
        &[
            "bách khoa",
            "từ điển bách khoa",
            "tổng hợp",
            "kiến thức chung",
            "encyclopedia",
            "general knowledge",
            "reference",
            "miscellany",
        ],
    ),
    ("Khác", &[]),
];

/// Name of the parent topic that groups story genres.
pub const FICTION_GROUP_NAME: &str = "Thể loại truyện";

/// Story genres under [`FICTION_GROUP_NAME`]. Keywords are matched after diacritics are removed.
pub const TEMPLATE_FICTION_VI: &[(&str, &[&str])] = &[
    (
        "Kiếm hiệp",
        &[
            "kiếm hiệp",
            "võ hiệp",
            "võ lâm",
            "giang hồ",
            "hiệp khách",
            "kiếm khách",
            "võ công",
            "nội công",
            "wuxia",
            "martial arts",
            "kim dung",
            "cổ long",
        ],
    ),
    (
        "Tiên hiệp",
        &[
            "tiên hiệp",
            "tu tiên",
            "tu chân",
            "tu luyện",
            "tu đạo",
            "luyện đan",
            "tông môn",
            "tiên nhân",
            "xianxia",
            "cultivation",
        ],
    ),
    (
        "Huyền huyễn",
        &[
            "huyền huyễn",
            "huyền ảo",
            "kỳ huyễn",
            "ma pháp",
            "phép thuật",
            "đấu khí",
            "đấu kỹ",
            "xuanhuan",
            "fantasy",
        ],
    ),
    (
        "Khoa huyễn",
        &[
            "khoa huyễn",
            "khoa học viễn tưởng",
            "viễn tưởng",
            "phi thuyền",
            "robot",
            "mecha",
            "sci-fi",
            "science fiction",
            "cyberpunk",
        ],
    ),
    ("Đô thị", &["đô thị", "tổng tài", "urban"]),
    (
        "Dị giới",
        &[
            "dị giới",
            "dị thế",
            "thế giới khác",
            "dị thế đại lục",
            "isekai",
            "other world",
        ],
    ),
    (
        "Dị năng",
        &[
            "dị năng",
            "siêu năng lực",
            "siêu năng",
            "năng lực đặc biệt",
            "siêu anh hùng",
            "dị năng giả",
            "esper",
            "superpower",
        ],
    ),
    (
        "Hệ thống",
        &["nhiệm vụ hệ thống", "level up", "thăng cấp", "bảng nhiệm vụ"],
    ),
    (
        "Võng du",
        &[
            "võng du",
            "game online",
            "trò chơi ảo",
            "thế giới game",
            "e-sports",
            "esports",
            "thể thao điện tử",
            "virtual reality",
        ],
    ),
    (
        "Xuyên không",
        &[
            "xuyên không",
            "xuyên việt",
            "xuyên thời gian",
            "time travel",
            "transmigration",
        ],
    ),
    ("Trọng sinh", &["trọng sinh", "trùng sinh", "reincarnation", "rebirth"]),
    (
        "Xuyên nhanh",
        &[
            "xuyên nhanh",
            "nhanh xuyên",
            "xuyên qua thế giới",
            "quick transmigration",
        ],
    ),
    (
        "Linh dị - Kinh dị",
        &[
            "linh dị",
            "kinh dị",
            "ma quái",
            "quỷ dị",
            "quỷ ám",
            "hồn ma",
            "horror",
            "ghost",
            "supernatural",
            "rùng rợn",
            "kỳ bí",
            "kì bí",
            "những chuyện kỳ bí",
            "những chuyện kì bí",
            "r. l. stine",
            "r.l. stine",
            "stephen king",
            "darren shan",
        ],
    ),
    (
        "Trinh thám",
        &[
            "trinh thám",
            "phá án",
            "thám tử",
            "mystery",
            "detective",
            "crime",
            "thriller",
            "agatha christie",
            "arthur conan doyle",
            "phạm cao củng",
            "phạm cao cũng",
            "thám tử kỳ phát",
            "maurice leblanc",
            "arsène lupin",
            "arsene lupin",
            "tần minh",
            "pháp y tần minh",
        ],
    ),
    (
        "Quân sự",
        &[
            "quân sự",
            "quân đội",
            "chiến tranh",
            "quân nhân",
            "chiến trường",
            "military",
            "war",
        ],
    ),
    (
        "Lịch sử",
        &["dã sử", "triều đại", "lịch sử trung hoa", "historical fiction"],
    ),
    (
        "Cung đấu - Cổ đại",
        &[
            "cung đấu",
            "hậu cung",
            "cung đình",
            "hoàng cung",
            "gia đấu",
            "trạch đấu",
            "cổ trang",
        ],
    ),
    (
        "Quan trường",
        &["quan trường", "quan chức", "chốn quan trường", "công sở", "quan tham"],
    ),
    (
        "Ngôn tình",
        &["ngôn tình", "lãng mạn", "sủng", "ngược tâm", "ngọt sủng", "romance"],
    ),
    (
        "Đam mỹ",
        &["đam mỹ", "boy love", "bl", "nam x nam", "nam nhân x nam nhân"],
    ),
    ("Bách hợp", &["bách hợp", "girl love", "gl", "nữ x nữ"]),
    (
        "Light Novel",
        &["light novel", "lightnovel", "tiểu thuyết nhẹ", "novel nhật"],
    ),
    (
        "Mạt thế",
        &[
            "mạt thế",
            "tận thế",
            "xác sống",
            "zombie",
            "apocalypse",
            "post-apocalyptic",
        ],
    ),
    ("Điền văn", &["điền văn", "slice of life"]),
    (
        "Nữ cường",
        &[
            "nữ cường",
            "nữ chính mạnh mẽ",
            "đại nữ chủ",
            "nữ thần",
            "strong female lead",
        ],
    ),
    ("Hài hước", &["hài hước", "hóm hỉnh", "comedy", "humor"]),
    (
        "Thám hiểm - Phiêu lưu",
        &["thám hiểm", "phiêu lưu", "adventure", "exploration"],
    ),
    ("Vô hạn lưu", &["vô hạn lưu", "vô hạn", "luân hồi", "infinite flow"]),
];

/// One child topic: its name and keywords.
pub type TemplateChild = (&'static str, &'static [&'static str]);

/// Child topics under built-in top-level topics (besides the story genres under
/// [`FICTION_GROUP_NAME`]). Each entry is `(parent topic name, [(child name, keywords)..])`.
/// Parent topics keep broad keywords; children hold the more specific sub-category keywords.
pub const TEMPLATE_CHILDREN_VI: &[(&str, &[TemplateChild])] = &[
    (
        "Văn học",
        &[
            ("Tiểu thuyết", &["tiểu thuyết", "novel", "tiểu thuyết gia"]),
            (
                "Truyện ngắn - Tản văn",
                &["truyện ngắn", "tản văn", "bút ký", "tạp văn", "short story", "essay"],
            ),
            (
                "Thơ - Thi ca",
                &[
                    "bài thơ",
                    "tập thơ",
                    "tuyển tập thơ",
                    "thơ tình",
                    "nhà thơ",
                    "thi ca",
                    "thơ ca",
                    "poetry",
                ],
            ),
            (
                "Nghiên cứu - Phê bình văn học",
                &[
                    "phê bình văn học",
                    "nghiên cứu văn học",
                    "lý luận văn học",
                    "văn học sử",
                ],
            ),
        ],
    ),
    (
        "Thiếu nhi",
        &[
            (
                "Sách tranh - Mầm non",
                &[
                    "sách tranh",
                    "mầm non",
                    "mẫu giáo",
                    "picture book",
                    "tập tô",
                    "nhận biết",
                ],
            ),
            (
                "Truyện cổ tích - Ngụ ngôn",
                &[
                    "truyện cổ tích",
                    "cổ tích",
                    "ngụ ngôn",
                    "đồng dao",
                    "thần thoại",
                    "truyện dân gian",
                    "fairy tale",
                ],
            ),
            (
                "Truyện thiếu nhi",
                &[
                    "truyện thiếu nhi",
                    "văn học thiếu nhi",
                    "truyện thanh thiếu niên",
                    "children's books",
                    "kids",
                    "thiếu niên",
                    "tuổi teen",
                ],
            ),
            (
                "Kiến thức - Khám phá thiếu nhi",
                &[
                    "bách khoa thiếu nhi",
                    "khám phá",
                    "vì sao",
                    "khoa học vui",
                    "thế giới động vật",
                    "sách kiến thức",
                ],
            ),
        ],
    ),
    (
        "Manga - Comic",
        &[
            ("Manga", &["manga", "manhwa", "manhua", "shonen", "seinen", "shoujo"]),
            (
                "Truyện tranh - Comic",
                &["truyện tranh", "comic", "comics", "graphic novel", "truyện tranh màu"],
            ),
        ],
    ),
    (
        "Kinh tế - Quản trị",
        &[
            (
                "Đầu tư - Chứng khoán",
                &[
                    "đầu tư",
                    "chứng khoán",
                    "cổ phiếu",
                    "trái phiếu",
                    "quỹ đầu tư",
                    "phân tích kỹ thuật",
                    "phân tích cơ bản",
                    "forex",
                    "tiền ảo",
                    "crypto",
                    "trading",
                    "chứng quyền",
                    "phái sinh",
                    "vnindex",
                    "investing",
                    "investment",
                    "investments",
                    "securities",
                    "stock",
                    "stocks",
                ],
            ),
            (
                "Bất động sản",
                &[
                    "bất động sản",
                    "bđs",
                    "nhà đất",
                    "địa ốc",
                    "dự án bất động sản",
                    "môi giới bất động sản",
                    "cho thuê",
                    "real estate",
                ],
            ),
            (
                "Tài chính - Ngân hàng - Bảo hiểm",
                &[
                    "tài chính",
                    "ngân hàng",
                    "kế toán",
                    "kiểm toán",
                    "thuế",
                    "bảo hiểm",
                    "bảo hiểm nhân thọ",
                    "bảo hiểm y tế",
                    "tín dụng",
                    "tiền tệ",
                    "finance",
                    "banking",
                    "accounting",
                    "insurance",
                ],
            ),
            (
                "Quản trị - Lãnh đạo",
                &[
                    "quản trị",
                    "lãnh đạo",
                    "quản lý",
                    "nhân sự",
                    "quản trị doanh nghiệp",
                    "quản lý dự án",
                    "quản lý nhân sự",
                    "leadership",
                    "management",
                    "human resources",
                ],
            ),
            (
                "Marketing - Bán hàng",
                &[
                    "marketing",
                    "bán hàng",
                    "quảng cáo",
                    "thương hiệu",
                    "tiếp thị",
                    "quảng bá",
                    "sales",
                    "branding",
                    "public relations",
                ],
            ),
            (
                "Kinh doanh - Khởi nghiệp",
                &[
                    "kinh doanh",
                    "khởi nghiệp",
                    "doanh nghiệp",
                    "doanh nhân",
                    "startup",
                    "entrepreneur",
                    "business",
                    "làm giàu",
                    "bí quyết kinh doanh",
                ],
            ),
            (
                "Kinh tế học",
                &[
                    "kinh tế học",
                    "kinh tế vĩ mô",
                    "kinh tế vi mô",
                    "kinh tế lượng",
                    "chính sách kinh tế",
                    "kinh tế chính trị",
                    "economics",
                ],
            ),
        ],
    ),
    (
        "Tâm lý - Kỹ năng sống",
        &[
            (
                "Tâm lý học",
                &[
                    "tâm lý",
                    "tâm lý học",
                    "tâm lý ứng dụng",
                    "hành vi",
                    "cảm xúc",
                    "trí tuệ xúc cảm",
                    "psychology",
                ],
            ),
            (
                "Phát triển bản thân",
                &[
                    "phát triển bản thân",
                    "kỹ năng sống",
                    "selfhelp",
                    "self help",
                    "self-help",
                    "tự giúp",
                    "thói quen",
                    "sống tích cực",
                    "thành công",
                    "nghị lực",
                    "hạnh phúc",
                    "rèn luyện nhân cách",
                    "personal development",
                    "habits",
                    "mindset",
                    "confidence",
                    "success",
                ],
            ),
            (
                "Giao tiếp - Đàm phán",
                &[
                    "giao tiếp",
                    "thuyết phục",
                    "đàm phán",
                    "thương lượng",
                    "ứng xử",
                    "kỹ năng mềm",
                    "nghệ thuật giao tiếp",
                    "đắc nhân tâm",
                    "communication",
                    "negotiation",
                ],
            ),
            (
                "Chánh niệm - Thiền",
                &[
                    "chánh niệm",
                    "thiền",
                    "mindfulness",
                    "tỉnh thức",
                    "sống chậm",
                    "buông bỏ",
                ],
            ),
        ],
    ),
    (
        "Nuôi dạy con - Gia đình",
        &[
            (
                "Nuôi dạy con",
                &[
                    "nuôi dạy con",
                    "nuôi con",
                    "dạy con",
                    "dạy trẻ",
                    "nuôi dạy trẻ",
                    "làm cha mẹ",
                    "cẩm nang làm cha mẹ",
                    "kỷ luật tích cực",
                    "parenting",
                ],
            ),
            (
                "Gia đình - Hôn nhân",
                &[
                    "gia đình",
                    "hôn nhân",
                    "vợ chồng",
                    "tình yêu",
                    "tình cảm gia đình",
                    "family",
                    "marriage",
                ],
            ),
            (
                "Thai giáo - Chăm sóc trẻ",
                &[
                    "thai giáo",
                    "mang thai",
                    "sinh nở",
                    "chăm sóc trẻ sơ sinh",
                    "trẻ sơ sinh",
                    "child care",
                    "baby care",
                ],
            ),
        ],
    ),
    (
        "Giáo dục - Giáo trình",
        &[
            (
                "Giáo dục - Sư phạm",
                &[
                    "giáo dục",
                    "sư phạm",
                    "giảng dạy",
                    "dạy học",
                    "giáo dục học",
                    "education",
                    "teaching",
                    "phương pháp giáo dục",
                ],
            ),
            (
                "Giáo trình - Tham khảo",
                &[
                    "giáo trình",
                    "giáo khoa",
                    "sách giáo khoa",
                    "tham khảo",
                    "bài tập",
                    "luyện thi",
                    "ôn thi",
                    "đề thi",
                    "textbook",
                    "exam",
                    "study guide",
                ],
            ),
            (
                "Phương pháp học tập",
                &[
                    "phương pháp học",
                    "học tập",
                    "kỹ năng học",
                    "ghi nhớ",
                    "học nhanh",
                    "study skills",
                ],
            ),
        ],
    ),
    (
        "Ngoại ngữ - Từ điển",
        &[
            (
                "Tiếng Anh",
                &[
                    "tiếng anh",
                    "english",
                    "ielts",
                    "toeic",
                    "toefl",
                    "ngữ pháp tiếng anh",
                    "từ vựng tiếng anh",
                ],
            ),
            (
                "Tiếng Trung - Nhật - Hàn",
                &[
                    "tiếng trung",
                    "tiếng nhật",
                    "tiếng hàn",
                    "tiếng hoa",
                    "hsk",
                    "jlpt",
                    "topik",
                    "chinese",
                    "japanese",
                    "korean",
                ],
            ),
            (
                "Tiếng khác",
                &[
                    "tiếng pháp",
                    "tiếng đức",
                    "tiếng tây ban nha",
                    "french",
                    "german",
                    "spanish",
                ],
            ),
            (
                "Từ điển - Ngôn ngữ học",
                &[
                    "từ điển",
                    "dictionary",
                    "ngôn ngữ học",
                    "linguistics",
                    "ngữ pháp",
                    "từ vựng",
                ],
            ),
        ],
    ),
    (
        "Lịch sử - Địa lý",
        &[
            (
                "Lịch sử Việt Nam",
                &[
                    "lịch sử việt nam",
                    "kháng chiến",
                    "truyền thống dân tộc",
                    "lịch sử dân tộc",
                    "nhà trần",
                    "nhà lý",
                    "nhà lê",
                    "nhà nguyễn",
                    "triều trần",
                    "triều lý",
                    "triều lê",
                    "triều nguyễn",
                    "bạch đằng",
                ],
            ),
            (
                "Lịch sử thế giới",
                &[
                    "lịch sử thế giới",
                    "lịch sử châu âu",
                    "lịch sử trung quốc",
                    "la mã cổ đại",
                    "trung cổ",
                    "world history",
                ],
            ),
            (
                "Địa lý - Địa chất",
                &[
                    "địa lý",
                    "địa lý học",
                    "địa chất",
                    "bản đồ",
                    "khí hậu",
                    "đại dương",
                    "geography",
                    "geology",
                ],
            ),
            (
                "Khảo cổ - Nhân học",
                &["khảo cổ", "nhân học", "cổ sử", "archaeology", "anthropology"],
            ),
        ],
    ),
    (
        "Chính trị - Pháp lý - Triết học",
        &[
            (
                "Chính trị - Tư tưởng",
                &[
                    "chính trị",
                    "tư tưởng",
                    "mác lê nin",
                    "hồ chí minh",
                    "đảng",
                    "nhà nước",
                    "chủ nghĩa",
                    "politics",
                    "political",
                ],
            ),
            (
                "Pháp luật - Pháp lý",
                &[
                    "pháp luật",
                    "pháp lý",
                    "luật",
                    "hiến pháp",
                    "bộ luật",
                    "hợp đồng",
                    "tố tụng",
                    "law",
                    "legal",
                ],
            ),
            ("Triết học", &["triết học", "logic học", "đạo đức học", "philosophy"]),
        ],
    ),
    (
        "Tôn giáo - Tâm linh",
        &[
            (
                "Phật giáo",
                &[
                    "phật giáo",
                    "phật học",
                    "kinh phật",
                    "thiền",
                    "chánh niệm",
                    "thích nhất hạnh",
                    "buddhism",
                ],
            ),
            (
                "Tôn giáo khác - Tín ngưỡng",
                &[
                    "công giáo",
                    "thiên chúa",
                    "kinh thánh",
                    "hồi giáo",
                    "tôn giáo",
                    "tín ngưỡng",
                    "religion",
                    "christianity",
                    "islam",
                ],
            ),
            (
                "Tâm linh - Huyền học",
                &[
                    "tâm linh",
                    "phong thủy",
                    "kinh dịch",
                    "tướng số",
                    "tử vi",
                    "chiêm tinh",
                    "osho",
                    "spirituality",
                    "feng shui",
                ],
            ),
        ],
    ),
    (
        "Khoa học - Toán học",
        &[
            (
                "Toán học",
                &[
                    "toán",
                    "toán học",
                    "đại số",
                    "hình học",
                    "giải tích",
                    "xác suất",
                    "thống kê",
                    "mathematics",
                    "math",
                ],
            ),
            (
                "Vật lý - Thiên văn",
                &[
                    "vật lý",
                    "thiên văn",
                    "vũ trụ",
                    "lượng tử",
                    "tương đối",
                    "hành tinh",
                    "physics",
                    "astronomy",
                ],
            ),
            (
                "Hóa học - Sinh học",
                &[
                    "hóa học",
                    "sinh học",
                    "hóa sinh",
                    "vi sinh",
                    "di truyền",
                    "tiến hóa",
                    "chemistry",
                    "biology",
                ],
            ),
            (
                "Khoa học Trái đất - Môi trường",
                &[
                    "địa chất",
                    "khí tượng",
                    "môi trường",
                    "khí hậu",
                    "sinh thái",
                    "đại dương",
                    "geology",
                    "environment",
                ],
            ),
        ],
    ),
    (
        "Công nghệ thông tin - Lập trình",
        &[
            (
                "Lập trình - Phần mềm",
                &[
                    "lập trình",
                    "python",
                    "java",
                    "javascript",
                    "typescript",
                    "rust",
                    "golang",
                    "cpp",
                    "c sharp",
                    "css",
                    "html",
                    "sql",
                    "database",
                    "cơ sở dữ liệu",
                    "thuật toán",
                    "cấu trúc dữ liệu",
                    "lập trình web",
                    "website",
                    "developer",
                    "programming",
                    "software",
                    "algorithm",
                    "devops",
                ],
            ),
            (
                "Trí tuệ nhân tạo - Dữ liệu",
                &[
                    "trí tuệ nhân tạo",
                    "machine learning",
                    "deep learning",
                    "học máy",
                    "học sâu",
                    "mô hình học sâu",
                    "mạng nơ ron",
                    "neural network",
                    "chatgpt",
                    "prompt",
                    "llm",
                    "gemini",
                    "data science",
                    "big data",
                    "phân tích dữ liệu",
                    "khoa học dữ liệu",
                    "generative ai",
                    "học tăng cường",
                ],
            ),
            (
                "Mạng - An ninh mạng",
                &[
                    "mạng máy tính",
                    "an ninh mạng",
                    "bảo mật",
                    "cybersecurity",
                    "hacking",
                    "quản trị mạng",
                    "linux",
                    "windows",
                    "hệ điều hành",
                    "máy chủ",
                    "server",
                ],
            ),
            (
                "Tin học văn phòng - Ứng dụng",
                &[
                    "tin học",
                    "tin học văn phòng",
                    "word",
                    "excel",
                    "powerpoint",
                    "office",
                    "máy tính",
                    "computer",
                    "phần mềm",
                    "ứng dụng",
                ],
            ),
        ],
    ),
    (
        "Kỹ thuật - Công nghệ",
        &[
            (
                "Cơ khí - Xây dựng",
                &[
                    "cơ khí",
                    "xây dựng",
                    "kiến trúc",
                    "kết cấu",
                    "vật liệu",
                    "cầu đường",
                    "thiết kế xây dựng",
                    "mechanical",
                    "architecture",
                    "construction",
                ],
            ),
            (
                "Điện - Điện tử - Tự động hóa",
                &[
                    "điện",
                    "điện tử",
                    "tự động hóa",
                    "vi điều khiển",
                    "plc",
                    "robot",
                    "cơ điện tử",
                    "electrical",
                    "electronics",
                    "automation",
                ],
            ),
            (
                "Công nghệ thực phẩm - Chế biến",
                &["công nghệ thực phẩm", "chế biến", "bảo quản", "food technology"],
            ),
            (
                "Dầu khí - Năng lượng",
                &[
                    "dầu khí",
                    "năng lượng",
                    "năng lượng tái tạo",
                    "điện mặt trời",
                    "điện gió",
                ],
            ),
        ],
    ),
    (
        "Y học - Sức khỏe",
        &[
            (
                "Y học lâm sàng - Dược",
                &[
                    "y học",
                    "y khoa",
                    "y dược",
                    "y thuật",
                    "dược học",
                    "bệnh học",
                    "chẩn đoán",
                    "điều trị",
                    "giải phẫu",
                    "nha khoa",
                    "ung thư",
                    "tim mạch",
                    "medicine",
                    "medical",
                    "nursing",
                    "dental",
                    "disease",
                ],
            ),
            (
                "Dinh dưỡng - Sống khỏe",
                &[
                    "dinh dưỡng",
                    "sức khỏe",
                    "chăm sóc sức khỏe",
                    "giảm cân",
                    "sống khỏe",
                    "yoga",
                    "health",
                    "nutrition",
                ],
            ),
            (
                "Đông y - Y học cổ truyền",
                &[
                    "đông y",
                    "y học cổ truyền",
                    "châm cứu",
                    "thảo dược",
                    "bấm huyệt",
                    "thuốc nam",
                    "khí công",
                ],
            ),
            (
                "Tâm thần - Tâm lý trị liệu",
                &[
                    "tâm thần",
                    "tâm lý trị liệu",
                    "trầm cảm",
                    "lo âu",
                    "rối loạn",
                    "psychiatry",
                    "psychotherapy",
                ],
            ),
        ],
    ),
    (
        "Nông nghiệp - Làm vườn - Thú nuôi",
        &[
            (
                "Trồng trọt - Làm vườn",
                &[
                    "nông nghiệp",
                    "nông lâm ngư nghiệp",
                    "trồng trọt",
                    "làm vườn",
                    "cây cảnh",
                    "hoa lan",
                    "bonsai",
                    "rau",
                    "lâm nghiệp",
                    "gardening",
                    "farming",
                    "agriculture",
                ],
            ),
            (
                "Chăn nuôi - Thú nuôi",
                &[
                    "chăn nuôi",
                    "thú nuôi",
                    "thú cưng",
                    "nuôi chim",
                    "nuôi cá",
                    "thủy sản",
                    "pets",
                    "pet care",
                    "aquaculture",
                ],
            ),
        ],
    ),
    (
        "Nấu ăn - Nội trợ",
        &[
            (
                "Nấu ăn - Ẩm thực",
                &[
                    "nấu ăn",
                    "ẩm thực",
                    "món ăn",
                    "công thức nấu",
                    "làm bánh",
                    "cooking",
                    "cookbook",
                    "recipe",
                    "food",
                    "baking",
                ],
            ),
            (
                "Đồ uống - Pha chế",
                &["đồ uống", "cà phê", "trà", "pha chế", "rượu", "beverage", "coffee"],
            ),
            (
                "Nội trợ - Gia chánh",
                &["nội trợ", "nữ công gia chánh", "dọn nhà", "tổ chức nhà cửa"],
            ),
        ],
    ),
    (
        "Tiểu sử - Hồi ký",
        &[
            (
                "Tiểu sử - Chân dung",
                &[
                    "tiểu sử",
                    "chân dung",
                    "chân dung nhân vật",
                    "danh nhân",
                    "nhân vật",
                    "biography",
                ],
            ),
            (
                "Hồi ký - Tự truyện",
                &["hồi ký", "tự truyện", "tự thuật", "memoir", "autobiography"],
            ),
        ],
    ),
    (
        "Văn hóa - Nghệ thuật - Du lịch",
        &[
            (
                "Văn hóa - Truyền thống",
                &[
                    "văn hóa",
                    "văn hóa học",
                    "truyền thống",
                    "phong tục",
                    "lễ hội",
                    "culture",
                ],
            ),
            (
                "Nghệ thuật - Mỹ thuật",
                &[
                    "nghệ thuật",
                    "mỹ thuật",
                    "hội họa",
                    "điêu khắc",
                    "âm nhạc",
                    "nhiếp ảnh",
                    "thời trang",
                    "art",
                    "painting",
                    "sculpture",
                    "photography",
                    "fashion",
                    "music",
                ],
            ),
            (
                "Du lịch - Khám phá",
                &[
                    "du lịch",
                    "danh lam thắng cảnh",
                    "cẩm nang du lịch",
                    "tourism",
                    "travel",
                ],
            ),
        ],
    ),
    (
        "Thể thao - Giải trí",
        &[
            (
                "Thể thao - Thể dục",
                &[
                    "thể thao",
                    "thể dục",
                    "bóng đá",
                    "bóng rổ",
                    "cầu lông",
                    "bơi lội",
                    "võ thuật",
                    "fitness",
                    "sports",
                    "football",
                    "soccer",
                    "martial arts",
                ],
            ),
            (
                "Cờ - Trò chơi - Giải trí",
                &[
                    "cờ vua",
                    "cờ tướng",
                    "cờ vây",
                    "trò chơi",
                    "board game",
                    "giải trí",
                    "sở thích",
                    "puzzle",
                    "chess",
                    "recreation",
                    "hobby",
                    "hobbies",
                    "humor",
                ],
            ),
        ],
    ),
];

/// Number of child topics defined under top-level general topics.
pub fn template_child_count() -> usize {
    TEMPLATE_CHILDREN_VI.iter().map(|(_, children)| children.len()).sum()
}
