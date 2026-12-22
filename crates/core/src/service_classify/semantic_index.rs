//! The example-based index that suggests topics by similarity to what the user assigned.
use super::*;

pub(crate) struct SemanticTopic {
    pub id: i64,
    pub count: usize,
}

/// Inverted index over the assigned books' vectors: per-topic scores are the mean of the closest
/// `SEM_TOP_K` assigned titles. This avoids the size bias of a raw centroid (big topics used to
/// accumulate many small word overlaps while a single exact match in a big topic was diluted).
pub(crate) struct SemanticIndex {
    pub topics: Vec<SemanticTopic>,
    pub(super) postings: HashMap<u32, Vec<(u32, f32)>>,
    pub(super) doc_topic: Vec<u32>,
}

pub(crate) struct SemanticScratch {
    scores: Vec<f32>,
    touched: Vec<u32>,
    top: Vec<[f32; SEM_TOP_K]>,
}

impl SemanticIndex {
    pub fn scratch(&self) -> SemanticScratch {
        SemanticScratch {
            scores: vec![0.0; self.doc_topic.len()],
            touched: Vec::new(),
            top: vec![[0.0; SEM_TOP_K]; self.topics.len()],
        }
    }

    pub(super) fn candidates(&self, scratch: &mut SemanticScratch, v: &SparseVec, skip: Option<u32>) -> Vec<Semantic> {
        scratch.touched.clear();
        scratch.top.fill([0.0; SEM_TOP_K]);
        let mut matched_norm_sq = 0.0f32;
        for (&idx, &qval) in v.idx.iter().zip(&v.val) {
            let Some(list) = self.postings.get(&idx) else {
                continue;
            };
            let mut matched = false;
            for &(doc, dval) in list {
                if Some(doc) == skip {
                    continue;
                }
                matched = true;
                let slot = &mut scratch.scores[doc as usize];
                if *slot == 0.0 {
                    scratch.touched.push(doc);
                }
                *slot += qval * dval;
            }
            if matched {
                matched_norm_sq += qval * qval;
            }
        }
        // Words that never occur in any assigned title must not dilute the comparison.
        let scale = if matched_norm_sq > 0.0 {
            1.0 / matched_norm_sq.sqrt()
        } else {
            return Vec::new();
        };
        for doc in scratch.touched.drain(..) {
            let s = std::mem::take(&mut scratch.scores[doc as usize]) * scale;
            if s <= 0.0 {
                continue;
            }
            let ti = self.doc_topic[doc as usize] as usize;
            let top = &mut scratch.top[ti];
            if s > top[0] {
                top[2] = top[1];
                top[1] = top[0];
                top[0] = s;
            } else if s > top[1] {
                top[2] = top[1];
                top[1] = s;
            } else if s > top[2] {
                top[2] = s;
            }
        }
        let skip_topic = skip.map(|d| self.doc_topic[d as usize]);
        let mut out = Vec::new();
        for (ti, tp) in self.topics.iter().enumerate() {
            let eff = tp.count - usize::from(skip_topic == Some(ti as u32));
            if eff < SEM_MIN_EXAMPLES {
                continue;
            }
            let sum: f32 = scratch.top[ti].iter().sum();
            let denom = SEM_TOP_K.min(eff) as f32;
            let similarity = if denom > 0.0 { f64::from(sum / denom) } else { 0.0 };
            if similarity > 0.0 {
                out.push(Semantic {
                    topic_id: tp.id,
                    similarity,
                    examples: eff,
                });
            }
        }
        out
    }
}
