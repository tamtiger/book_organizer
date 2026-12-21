//! Dependency-free "embeddings": hashed word and character n-gram vectors of a book's title and
//! subject, compared by cosine similarity (docs/05). No model download, fully deterministic and
//! fast on CPU; it learns from the user's own assignments (topic centroids), which is why it works
//! for Vietnamese and for any topic scheme. A neural model can replace `embed` later without
//! touching the callers.

use std::collections::HashMap;

use unicode_normalization::UnicodeNormalization;

use crate::normalize::fold_tokens;

const DIM: u64 = 1 << 16;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SparseVec {
    /// Strictly increasing bucket numbers.
    pub idx: Vec<u32>,
    pub val: Vec<f32>,
}

impl SparseVec {
    pub fn is_empty(&self) -> bool {
        self.idx.is_empty()
    }
}

fn hash(kind: u8, s: &str) -> u32 {
    // FNV-1a over the kind byte and the text.
    let mut h: u64 = 0xcbf2_9ce4_8422_2325 ^ u64::from(kind);
    h = h.wrapping_mul(0x0100_0000_01b3);
    for b in s.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    (h % DIM) as u32
}

pub(crate) const STOP: &[&str] = &[
    "the", "and", "of", "for", "to", "in", "on", "a", "an", "with", "by", "pdf", "epub", "mobi", "ebook", "book",
    "sach", "va", "cua", "cho", "cac", "nhung", "mot", "la", "co", "trong", "ban", "tap", "phan", "edition",
];

/// Vietnamese stop words in their accented form, so "cờ" is not dropped just because "có" folds to
/// "co", and "trồng"/"trọng" are not dropped because of "trong".
const STOP_VI: &[&str] = &["và", "của", "các", "những", "một", "là", "có", "bạn", "tập", "phần"];

fn is_stop(preserved: &str, folded: &str) -> bool {
    if preserved == folded {
        STOP.contains(&preserved)
    } else {
        STOP_VI.contains(&preserved)
    }
}

/// The text a book is embedded from: title (or file name) and embedded subject.
pub fn text_of(title: Option<&str>, subject: Option<&str>, file_stem: &str) -> String {
    let t = title.map(str::trim).filter(|t| !t.is_empty()).unwrap_or(file_stem);
    match subject.map(str::trim).filter(|s| !s.is_empty()) {
        Some(s) => format!("{t} {s} {s}"),
        None => t.to_string(),
    }
}

pub fn embed(text: &str) -> SparseVec {
    let words: Vec<String> = fold_tokens(text)
        .into_iter()
        .filter(|w| w.chars().count() >= 2 && !w.chars().all(|c| c.is_ascii_digit()) && !STOP.contains(&w.as_str()))
        .collect();
    let mut tf: HashMap<u32, f32> = HashMap::new();
    let mut add = |h: u32, w: f32| *tf.entry(h).or_insert(0.0) += w;
    for w in &words {
        add(hash(1, w), 1.0);
        let chars: Vec<char> = w.chars().collect();
        if chars.len() >= 4 {
            for g in chars.windows(3) {
                add(hash(3, &g.iter().collect::<String>()), 0.3);
            }
        }
    }
    for pair in words.windows(2) {
        add(hash(2, &format!("{} {}", pair[0], pair[1])), 0.7);
    }
    let mut entries: Vec<(u32, f32)> = tf.into_iter().map(|(k, v)| (k, 1.0 + v.ln_1p())).collect();
    entries.sort_by_key(|e| e.0);
    let norm = entries.iter().map(|e| e.1 * e.1).sum::<f32>().sqrt();
    if norm == 0.0 {
        return SparseVec::default();
    }
    SparseVec {
        idx: entries.iter().map(|e| e.0).collect(),
        val: entries.iter().map(|e| e.1 / norm).collect(),
    }
}

/// Lower-case NFC tokens that keep their diacritics.
fn preserving_tokens(text: &str) -> Vec<String> {
    text.nfc()
        .collect::<String>()
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .map(String::from)
        .collect()
}

/// Content words of a text as `(preserving, folded)` pairs, in order.
fn classify_words(text: &str) -> Vec<(String, String)> {
    preserving_tokens(text)
        .into_iter()
        .filter_map(|t| {
            let f = fold_tokens(&t).into_iter().next().unwrap_or_default();
            if f.chars().count() < 2 || f.chars().all(|c| c.is_ascii_digit()) || is_stop(&t, &f) {
                None
            } else {
                Some((t, f))
            }
        })
        .collect()
}

/// Number of content words used by [`embed_classify`] (short titles are ambiguous).
pub fn content_word_count(text: &str) -> usize {
    classify_words(text).len()
}

/// Classification embedding: like [`embed`] but keeps Vietnamese diacritics as the primary
/// signal (so "tiền" and "tiên", "tướng" and "tương" are different words) and adds a lower-weight
/// folded copy so unaccented file names still match accented titles.
pub fn embed_classify(text: &str) -> SparseVec {
    let words = classify_words(text);
    let mut tf: HashMap<u32, f32> = HashMap::new();
    let mut add = |h: u32, w: f32| *tf.entry(h).or_insert(0.0) += w;
    for (t, f) in &words {
        add(hash(1, t), 1.0);
        if t != f {
            add(hash(1, f), 0.5);
        }
        let chars: Vec<char> = t.chars().collect();
        if chars.len() >= 4 {
            for g in chars.windows(3) {
                add(hash(3, &g.iter().collect::<String>()), 0.3);
            }
            if t != f {
                let folded: Vec<char> = f.chars().collect();
                if folded.len() >= 4 {
                    for g in folded.windows(3) {
                        add(hash(3, &g.iter().collect::<String>()), 0.15);
                    }
                }
            }
        }
    }
    for pair in words.windows(2) {
        let ((t1, f1), (t2, f2)) = (&pair[0], &pair[1]);
        add(hash(2, &format!("{t1} {t2}")), 0.7);
        if t1 != f1 || t2 != f2 {
            add(hash(2, &format!("{f1} {f2}")), 0.35);
        }
    }
    let mut entries: Vec<(u32, f32)> = tf.into_iter().map(|(k, v)| (k, 1.0 + v.ln_1p())).collect();
    entries.sort_by_key(|e| e.0);
    let norm = entries.iter().map(|e| e.1 * e.1).sum::<f32>().sqrt();
    if norm == 0.0 {
        return SparseVec::default();
    }
    SparseVec {
        idx: entries.iter().map(|e| e.0).collect(),
        val: entries.iter().map(|e| e.1 / norm).collect(),
    }
}

pub fn cosine(a: &SparseVec, b: &SparseVec) -> f32 {
    let (mut i, mut j, mut dot) = (0, 0, 0.0f32);
    while i < a.idx.len() && j < b.idx.len() {
        match a.idx[i].cmp(&b.idx[j]) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                dot += a.val[i] * b.val[j];
                i += 1;
                j += 1;
            }
        }
    }
    dot
}

/// Running sum of unit vectors; similarity to the (normalized) mean without materializing it.
#[derive(Debug, Clone, Default)]
pub struct Centroid {
    sum: HashMap<u32, f32>,
    pub n: usize,
}

impl Centroid {
    pub fn add(&mut self, v: &SparseVec) {
        if v.is_empty() {
            return;
        }
        for (i, x) in v.idx.iter().zip(&v.val) {
            *self.sum.entry(*i).or_insert(0.0) += x;
        }
        self.n += 1;
    }

    fn dot(&self, v: &SparseVec) -> f32 {
        v.idx
            .iter()
            .zip(&v.val)
            .map(|(i, x)| self.sum.get(i).copied().unwrap_or(0.0) * x)
            .sum()
    }

    fn sq_norm(&self) -> f32 {
        self.sum.values().map(|x| x * x).sum()
    }

    pub fn similarity(&self, v: &SparseVec) -> f32 {
        let n = self.sq_norm().sqrt();
        if n == 0.0 { 0.0 } else { self.dot(v) / n }
    }

    /// Similarity of `v` to this centroid as if `v` itself (one of its members) were not in it,
    /// together with the member count without it. For leave-one-out evaluation.
    pub fn similarity_without(&self, v: &SparseVec) -> (f32, usize) {
        let dot = self.dot(v);
        let sq = (self.sq_norm() - 2.0 * dot + 1.0).max(0.0);
        let n = sq.sqrt();
        (if n < 1e-6 { 0.0 } else { (dot - 1.0) / n }, self.n.saturating_sub(1))
    }
}

/// Mean of unit vectors, normalized; for clustering.
pub fn mean(vs: &[&SparseVec]) -> SparseVec {
    let mut c = Centroid::default();
    for v in vs {
        c.add(v);
    }
    let mut entries: Vec<(u32, f32)> = c.sum.into_iter().collect();
    entries.sort_by_key(|e| e.0);
    let norm = entries.iter().map(|e| e.1 * e.1).sum::<f32>().sqrt();
    if norm == 0.0 {
        return SparseVec::default();
    }
    SparseVec {
        idx: entries.iter().map(|e| e.0).collect(),
        val: entries.iter().map(|e| e.1 / norm).collect(),
    }
}
