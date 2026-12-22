//! Topics, suggestions, assignments and thumbnails for the UI (docs/05). Part of `Service`.

use std::path::Path;

use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};

use std::collections::HashMap;
use std::sync::Arc;

use crate::classify::{
    FICTION_GROUP_NAME, Facts, PreparedTopics, Rule, RuleKind, SEM_MIN_EXAMPLES, SEM_TOP_K, Semantic,
    TEMPLATE_CHILDREN_VI, TEMPLATE_FICTION_VI, TEMPLATE_VI, Thresholds, TopicDef, choose_semantic, effective_title,
    legacy_template_matched, rule_key, suggest_matches_prepared, suggest_prepared,
};
use crate::embed::{SparseVec, embed_classify, text_of};
use crate::metadata::pdf_thumbnail;
use crate::service::{ErrorDto, Service, sqlite_err, store_err};
use crate::settings::Settings;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicDto {
    pub id: i64,
    pub name: String,
    pub parent_id: Option<i64>,
    pub keywords: Vec<String>,
    pub position: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReasonDto {
    pub signal: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BookPickDto {
    pub file_id: i64,
    pub topic_id: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SuggestionDto {
    pub file_id: i64,
    pub path: String,
    pub title: Option<String>,
    pub author: Option<String>,
    pub year: Option<i32>,
    pub is_scan: bool,
    /// Added to the library since the "new books" list was last cleared.
    pub is_new: bool,
    pub topic_id: Option<i64>,
    /// Secondary topic tags (never includes `topic_id`).
    pub tag_ids: Vec<i64>,
    pub confidence: f64,
    /// `assigned`, `high`, `medium` or `low`.
    pub level: String,
    pub assigned: bool,
    /// Who assigned an assigned book: `manual` (the user) or `auto` (accepted in bulk).
    pub source: Option<String>,
    pub reasons: Vec<ReasonDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SuggestionFilterDto {
    pub level: Option<String>,
    pub topic_id: Option<i64>,
    pub only_scans: bool,
    /// Only books added since the "new books" list was last cleared.
    pub only_new: bool,
    /// Case-insensitive text the file path must contain.
    pub query: Option<String>,
    pub limit: usize,
    pub offset: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LevelCountsDto {
    pub high: u64,
    pub medium: u64,
    pub low: u64,
    pub assigned: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SuggestionPageDto {
    pub total: u64,
    /// Per level, over the topic and scan filters but ignoring the level filter (for the tabs).
    pub counts: LevelCountsDto,
    /// Effective topic (assigned or suggested) -> number of files, over the scan filter only.
    pub topic_counts: std::collections::BTreeMap<i64, u64>,
    /// Books added since the "new books" list was last cleared, over the scan filter and the text only.
    pub new_count: u64,
    pub items: Vec<SuggestionDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssignDto {
    pub file_ids: Vec<i64>,
    /// `None` clears the assignment.
    pub topic_id: Option<i64>,
    /// `author` or `folder`: also remember the rule for future files.
    pub remember: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssignResultDto {
    pub assigned: u64,
    pub rules_added: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TagDto {
    pub file_ids: Vec<i64>,
    pub topic_id: i64,
    /// `true` adds the tag, `false` removes it.
    pub add: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TagResultDto {
    pub updated: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateApplyDto {
    pub topics: Vec<TopicDto>,
    pub created_topics: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SuggestionApplyDto {
    /// Pass it back to `undo_suggestions` to take exactly this acceptance back.
    pub batch_id: i64,
    pub assigned: u64,
    pub tagged: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassificationExclusionDto {
    pub id: i64,
    pub path: String,
    /// `file` or `folder`.
    pub kind: String,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExclusionChangeDto {
    pub id: i64,
    pub path: String,
    pub kind: String,
    pub added: bool,
    pub hidden_files: u64,
}

pub(super) fn err(code: &str, msg: &str) -> ErrorDto {
    ErrorDto::new(code, msg)
}

pub(super) fn unknown_topic() -> ErrorDto {
    err("unknown_topic", "Chủ đề không tồn tại.")
}

pub(super) fn clean_name(name: &str) -> Result<String, ErrorDto> {
    let n = name.trim();
    if n.is_empty() || n.chars().count() > 80 {
        return Err(err("bad_topic", "Tên chủ đề không được để trống và tối đa 80 ký tự."));
    }
    Ok(n.to_string())
}

pub(super) fn split_keywords(s: &str) -> Vec<String> {
    s.split(',')
        .map(|k| k.trim().to_string())
        .filter(|k| !k.is_empty())
        .collect()
}

mod ctx;
mod exclusions;
mod semantic_index;
mod suggest;
mod topics;

pub(crate) use ctx::*;
pub(crate) use exclusions::*;
pub(crate) use semantic_index::*;
use topics::topics_of;
pub(crate) use topics::{migrate_v12, migrate_v13, migrate_v14, refresh_template_keywords};
