//! Measuring how good the automatic suggestions are, on the books the user has assigned by hand.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use std::path::Path;

use crate::classify::{Facts, Level, suggest_prepared};
use crate::cluster::cluster;
use crate::embed::text_of;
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

/// More books than this are not clustered in one go (the work grows with books x groups).
pub const CLUSTER_MAX_FILES: usize = 50_000;

/// A group of not-yet-assigned books that look alike.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClusterDto {
    /// Position in the result; only meaningful for this response.
    pub id: u32,
    /// Distinctive words, best first.
    pub keywords: Vec<String>,
    pub size: u64,
    /// A few example titles (or file names).
    pub samples: Vec<String>,
    pub file_ids: Vec<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClustersDto {
    pub clusters: Vec<ClusterDto>,
    /// Unassigned books considered.
    pub considered: u64,
    /// Books left out because of `CLUSTER_MAX_FILES`.
    pub skipped: u64,
}

impl Service {
    /// Groups the books that have no topic yet; the user names a group and assigns it in one go.
    pub fn clusters(&self) -> Result<ClustersDto, ErrorDto> {
        let store = self.store()?;
        let ctx = load_ctx(&store, &self.embed_cache)?;
        let all: Vec<_> = ctx
            .rows
            .iter()
            .filter(|(f, _)| f.assigned.is_none())
            .map(|(f, _)| f)
            .collect();
        let skipped = all.len().saturating_sub(CLUSTER_MAX_FILES) as u64;
        let used = &all[..all.len().min(CLUSTER_MAX_FILES)];
        let name = |f: &crate::service_classify::FileRow| {
            f.title.clone().filter(|t| !t.trim().is_empty()).unwrap_or_else(|| {
                Path::new(&f.path)
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default()
            })
        };
        let texts: Vec<String> = used
            .iter()
            .map(|f| {
                let stem = Path::new(&f.path)
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default();
                text_of(f.title.as_deref(), f.subject.as_deref(), &stem)
            })
            .collect();
        let clusters = cluster(&texts)
            .into_iter()
            .enumerate()
            .map(|(i, c)| ClusterDto {
                id: i as u32,
                keywords: c.keywords,
                size: c.members.len() as u64,
                samples: c.members.iter().take(5).map(|&m| name(used[m])).collect(),
                file_ids: c.members.iter().map(|&m| used[m].id).collect(),
            })
            .collect();
        Ok(ClustersDto {
            clusters,
            considered: used.len() as u64,
            skipped,
        })
    }

    pub fn classification_report(&self) -> Result<ClassificationReportDto, ErrorDto> {
        let store = self.store()?;
        let ctx = load_ctx(&store, &self.embed_cache)?;
        let prepared = crate::classify::PreparedTopics::new(&ctx.defs);
        let mut scratch = ctx.semantic.scratch();
        let mut r = ClassificationReportDto {
            labelled: 0,
            topics_with_examples: ctx.semantic.topics.len() as u64,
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
                semantic: semantic_for(&ctx.semantic, &mut scratch, vec, f.semantic_doc, f.words),
            };
            let s = suggest_prepared(&facts, &prepared, &[], &ctx.thr);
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
