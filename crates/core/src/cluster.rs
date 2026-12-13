//! Automatic grouping of books by content (docs/05 "Gom cụm tự động"): leader clustering on the
//! hashed vectors, then names from the most distinctive words of each group (c-TF-IDF), no LLM.

use std::collections::HashMap;

use crate::embed::{STOP, SparseVec, cosine, embed, mean};
use crate::normalize::fold_tokens;

/// A book joins the closest group when at least this similar to its centre.
pub const JOIN_THRESHOLD: f64 = 0.12;
pub const MIN_CLUSTER: usize = 3;
pub const LABEL_WORDS: usize = 4;
const PASSES: usize = 2;

#[derive(Debug, Clone, PartialEq)]
pub struct Cluster {
    /// Indexes into the input slice.
    pub members: Vec<usize>,
    /// Distinctive words, best first, with the original diacritics.
    pub keywords: Vec<String>,
}

/// Groups `texts`; groups smaller than `MIN_CLUSTER` are dropped. Biggest group first, ties by the
/// lowest member index, so the result is deterministic for a given input order.
pub fn cluster(texts: &[String]) -> Vec<Cluster> {
    let vecs: Vec<SparseVec> = texts.iter().map(|t| embed(t)).collect();
    let mut centres: Vec<SparseVec> = Vec::new();
    let mut assign: Vec<Option<usize>> = vec![None; vecs.len()];
    for pass in 0..PASSES {
        let mut groups: Vec<Vec<usize>> = vec![Vec::new(); centres.len()];
        for (i, v) in vecs.iter().enumerate() {
            if v.is_empty() {
                continue;
            }
            let best = centres
                .iter()
                .enumerate()
                .map(|(c, cv)| (c, f64::from(cosine(v, cv))))
                .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)));
            let slot = match best {
                Some((c, s)) if s >= JOIN_THRESHOLD => c,
                _ if pass == 0 => {
                    centres.push(v.clone());
                    groups.push(Vec::new());
                    centres.len() - 1
                }
                _ => continue,
            };
            groups[slot].push(i);
            if pass == 0 {
                // Online update only in the first pass; the second re-assigns against final centres.
                let members: Vec<&SparseVec> = groups[slot].iter().map(|&m| &vecs[m]).collect();
                centres[slot] = mean(&members);
            }
        }
        for (c, g) in groups.iter().enumerate() {
            let members: Vec<&SparseVec> = g.iter().map(|&m| &vecs[m]).collect();
            if !members.is_empty() {
                centres[c] = mean(&members);
            }
        }
        assign = vec![None; vecs.len()];
        for (c, g) in groups.iter().enumerate() {
            for &m in g {
                assign[m] = Some(c);
            }
        }
        if pass + 1 < PASSES {
            // Tiny groups seeded by one odd title would attract only themselves; drop them so
            // their books can be re-assigned to the real groups in the next pass.
            centres = centres
                .iter()
                .zip(&groups)
                .filter(|(_, g)| g.len() >= MIN_CLUSTER)
                .map(|(c, _)| c.clone())
                .collect();
        }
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
