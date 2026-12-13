//! Measuring how good the automatic suggestions are, on the books the user has assigned by hand.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::classify::{Facts, Level, suggest};
use crate::service::{ErrorDto, Service};
use crate::service_classify::{load_ctx, semantic_for};

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LevelAccuracyDto {
    pub n: u64,
    pub correct: u64,
}

/// Leave-one-out check: every hand-assigned book is suggested again without its own assignment
/// (and without learned rules), then compared with the topic the user chose.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassificationReportDto {
    /// Books the user assigned by hand.
    pub labelled: u64,
    /// Topics that have enough assigned books for the content signal.
    pub topics_with_examples: u64,
    /// Books that got a confident (high or medium) suggestion.
    pub predicted: u64,
    pub correct: u64,
    /// `correct / predicted`; `None` without predictions.
    pub accuracy: Option<f64>,
    /// `predicted / labelled`; `None` without labelled books.
    pub coverage: Option<f64>,
    /// Per confidence level (`high`, `medium`, `low`) over books that got any topic.
    pub by_level: BTreeMap<String, LevelAccuracyDto>,
}

impl Service {
    pub fn classification_report(&self) -> Result<ClassificationReportDto, ErrorDto> {
        let store = self.store()?;
        let ctx = load_ctx(&store)?;
        let mut r = ClassificationReportDto {
            labelled: 0,
            topics_with_examples: ctx
                .centroids
                .values()
                .filter(|c| c.n >= crate::classify::SEM_MIN_EXAMPLES)
                .count() as u64,
            predicted: 0,
            correct: 0,
            accuracy: None,
            coverage: None,
            by_level: BTreeMap::new(),
        };
        for (f, vec) in &ctx.rows {
            let Some(truth) = f.assigned else { continue };
            r.labelled += 1;
            let facts = Facts {
                title: f.title.clone(),
                author: f.author.clone(),
                subject: f.subject.clone(),
                folder: f.folder.clone(),
                is_scan: f.is_scan,
                semantic: semantic_for(&ctx.centroids, vec, Some(truth)),
            };
            let s = suggest(&facts, &ctx.defs, &[], &ctx.thr);
            let Some(topic) = s.topic_id else { continue };
            let hit = topic == truth;
            let e = r.by_level.entry(s.level.as_str().to_string()).or_default();
            e.n += 1;
            e.correct += u64::from(hit);
            if s.level != Level::Low {
                r.predicted += 1;
                r.correct += u64::from(hit);
            }
        }
        r.accuracy = (r.predicted > 0).then(|| r.correct as f64 / r.predicted as f64);
        r.coverage = (r.labelled > 0).then(|| r.predicted as f64 / r.labelled as f64);
        Ok(r)
    }
}
