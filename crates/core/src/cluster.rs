//! Automatic grouping of books by content (docs/05 "Gom cụm tự động"): leader clustering on the
//! hashed vectors, then names from the most distinctive words of each group (c-TF-IDF), no LLM.

use std::collections::HashMap;

use crate::embed::{STOP, SparseVec, embed, mean};
use crate::normalize::fold_tokens;

/// A book joins the closest group when at least this similar to its centre.
pub const JOIN_THRESHOLD: f64 = 0.12;
pub const MIN_CLUSTER: usize = 3;
pub const LABEL_WORDS: usize = 4;
const REFINE_PASSES: usize = 2;

#[derive(Debug, Clone, PartialEq)]
pub struct Cluster {
    /// Indexes into the input slice.
    pub members: Vec<usize>,
    /// Distinctive words, best first, with the original diacritics.
    pub keywords: Vec<String>,
}

/// Inverted index over the (unit-length) centre vectors: the cosine of a book to every centre it
/// shares a word with is accumulated from the postings, so books are never compared with centres
/// they have nothing in common with (this is what keeps a library of mostly different titles fast).
struct Index {
    postings: HashMap<u32, Vec<(u32, f32)>>,
    scores: Vec<f32>,
    touched: Vec<u32>,
}

impl Index {
    fn new() -> Self {
        Index {
            postings: HashMap::new(),
            scores: Vec::new(),
            touched: Vec::new(),
        }
    }

    fn build(centres: &[SparseVec]) -> Self {
        let mut ix = Index::new();
        for c in centres {
            ix.push(c);
        }
        ix
    }

    fn push(&mut self, c: &SparseVec) -> usize {
        let id = self.scores.len();
        self.scores.push(0.0);
        for (i, v) in c.idx.iter().zip(&c.val) {
            self.postings.entry(*i).or_default().push((id as u32, *v));
        }
        id
    }

    /// The most similar centre, ties to the lowest id.
    fn best(&mut self, v: &SparseVec) -> Option<(usize, f64)> {
        for (i, x) in v.idx.iter().zip(&v.val) {
            if let Some(list) = self.postings.get(i) {
                for (c, cv) in list {
                    if self.scores[*c as usize] == 0.0 {
                        self.touched.push(*c);
                    }
                    self.scores[*c as usize] += x * cv;
                }
            }
        }
        let mut best: Option<(usize, f64)> = None;
        for c in self.touched.drain(..) {
            let s = f64::from(std::mem::take(&mut self.scores[c as usize]));
            let c = c as usize;
            if best.is_none_or(|(bc, bs)| s > bs || (s == bs && c < bc)) {
                best = Some((c, s));
            }
        }
        best
    }
}

/// Groups `texts`; groups smaller than `MIN_CLUSTER` are dropped. Biggest group first, ties by the
/// lowest member index, so the result is deterministic for a given input order.
///
/// Pass 0 picks leaders (a book far from every leader starts a group); the groups smaller than
/// `MIN_CLUSTER` are then dropped and the others replaced by their mean, and the remaining passes
/// only re-assign books to the nearest such mean.
pub fn cluster(texts: &[String]) -> Vec<Cluster> {
    let vecs: Vec<SparseVec> = texts.iter().map(|t| embed(t)).collect();
    let mut assign: Vec<Option<usize>> = vec![None; vecs.len()];
    let mut centres: Vec<SparseVec> = Vec::new();
    let mut ix = Index::new();
    for (i, v) in vecs.iter().enumerate() {
        if v.is_empty() {
            continue;
        }
        let slot = match ix.best(v) {
            Some((c, s)) if s >= JOIN_THRESHOLD => c,
            _ => {
                centres.push(v.clone());
                ix.push(v)
            }
        };
        assign[i] = Some(slot);
    }
    for _ in 0..REFINE_PASSES {
        let mut groups: Vec<Vec<usize>> = vec![Vec::new(); centres.len()];
        for (i, a) in assign.iter().enumerate() {
            if let Some(c) = a {
                groups[*c].push(i);
            }
        }
        // keep only real groups, as the mean of their members
        centres = groups
            .iter()
            .filter(|g| g.len() >= MIN_CLUSTER)
            .map(|g| mean(&g.iter().map(|&m| &vecs[m]).collect::<Vec<_>>()))
            .collect();
        ix = Index::build(&centres);
        assign = vecs
            .iter()
            .map(|v| {
                if v.is_empty() {
                    return None;
                }
                ix.best(v).filter(|&(_, s)| s >= JOIN_THRESHOLD).map(|(c, _)| c)
            })
            .collect();
    }
    let mut groups: Vec<Vec<usize>> = vec![Vec::new(); centres.len()];
    for (i, a) in assign.iter().enumerate() {
        if let Some(c) = a {
            groups[*c].push(i);
        }
    }
    groups.retain(|g| g.len() >= MIN_CLUSTER);
    groups.sort_by(|a, b| b.len().cmp(&a.len()).then(a[0].cmp(&b[0])));
    let labels = keywords_for(texts, &groups);
    groups
        .into_iter()
        .zip(labels)
        .map(|(members, keywords)| Cluster { members, keywords })
        .collect()
}

/// c-TF-IDF: a word scores high when frequent in its group and rare in the others.
fn keywords_for(texts: &[String], groups: &[Vec<usize>]) -> Vec<Vec<String>> {
    // folded word -> first lower-cased original spelling
    let mut spelling: HashMap<String, String> = HashMap::new();
    let mut tf: Vec<HashMap<String, f64>> = Vec::with_capacity(groups.len());
    let mut total: HashMap<String, f64> = HashMap::new();
    for g in groups {
        let mut m: HashMap<String, f64> = HashMap::new();
        for &i in g {
            let mut seen = std::collections::HashSet::new();
            for raw in texts[i].split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()) {
                let Some(f) = fold_tokens(raw).into_iter().next() else {
                    continue;
                };
                if f.chars().count() < 2 || f.chars().all(|c| c.is_ascii_digit()) || STOP.contains(&f.as_str()) {
                    continue;
                }
                spelling.entry(f.clone()).or_insert_with(|| raw.to_lowercase());
                // each book counts a word once so one long title cannot dominate
                if seen.insert(f.clone()) {
                    *m.entry(f.clone()).or_insert(0.0) += 1.0;
                    *total.entry(f).or_insert(0.0) += 1.0;
                }
            }
        }
        tf.push(m);
    }
    let avg = if groups.is_empty() {
        1.0
    } else {
        total.values().sum::<f64>() / groups.len() as f64
    };
    tf.into_iter()
        .map(|m| {
            let size: f64 = m.values().sum::<f64>().max(1.0);
            let mut scored: Vec<(String, f64)> = m
                .into_iter()
                .map(|(w, c)| {
                    let score = (c / size) * (1.0 + avg / total[&w]).ln();
                    (w, score)
                })
                .collect();
            scored.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
            scored
                .into_iter()
                .take(LABEL_WORDS)
                .map(|(w, _)| spelling[&w].clone())
                .collect()
        })
        .collect()
}
