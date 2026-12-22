//! Bulk rename preview and saved rule sets for the UI. Part of `Service`.

use std::path::Path;

use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::control::ScanControl;
use crate::mover::{MoveOptions, MoveRequest, MoveStatus, apply_moves, plan_moves};
use crate::rename::{DEFAULT_MAX_PATH, Facts, Rule, apply_rules, doubt_reason, fit_stem, validate_all};
use crate::service::{ApplyResultDto, ErrorDto, Service, apply_result_dto, sqlite_err, store_err};
use crate::settings::{kv_get, kv_set};
use crate::store::Store;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameRequestDto {
    pub file_ids: Vec<i64>,
    pub rules: Vec<Rule>,
    /// Files left out of the apply (unticked in the preview). Numbering is still computed over all
    /// `file_ids`, so the names match the preview.
    #[serde(default)]
    pub exclude_ids: Vec<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameRowDto {
    pub file_id: i64,
    pub path: String,
    pub old_name: String,
    /// Final name (after any conflict suffix); equals `old_name` unless `status` is `changed`.
    pub new_name: String,
    /// `changed`, `unchanged`, `missing_data` or `blocked`.
    pub status: String,
    /// For `missing_data`: the missing fields; for `blocked`: the block code.
    pub reason: Option<String>,
    /// A numbered suffix was added because the name was taken.
    pub suffixed: bool,
    /// The new name was cut short to fit the path length limit.
    pub truncated: bool,
    /// `junk_title` or `unrelated` when the name comes from a title that should be checked first.
    pub doubt: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenamePlanDto {
    pub rows: Vec<RenameRowDto>,
    pub changed_count: u64,
    pub unchanged_count: u64,
    pub missing_count: u64,
    pub blocked_count: u64,
    pub suffixed_count: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RulesetDto {
    pub id: i64,
    pub name: String,
    pub rules: Vec<Rule>,
}

/// One selected file with the name the rules produced for it.
pub(crate) struct RenameItem {
    pub file_id: i64,
    pub path: String,
    pub old_name: String,
    pub outcome: Outcome,
}

pub(crate) enum Outcome {
    /// New name, whether it was cut short to fit the path limit, and why it is doubtful.
    Changed(String, bool, Option<&'static str>),
    Unchanged,
    Missing(String),
}

fn bad_rule(e: impl std::fmt::Display) -> ErrorDto {
    ErrorDto::new("bad_rule", &e.to_string())
}

/// Runs the rules over the selected files (numbering follows path order).
pub(crate) fn rename_items(store: &Store, ids: &[i64], rules: &[Rule]) -> Result<Vec<RenameItem>, ErrorDto> {
    validate_all(rules).map_err(bad_rule)?;
    let mut rows: Vec<(i64, String, Facts, String)> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for &id in ids {
        if !seen.insert(id) {
            continue;
        }
        let r = store
            .conn()
            .query_row(
                "SELECT f.path, b.title, b.author, b.year, b.isbn,
                        (SELECT t.name FROM assignments a JOIN topics t ON t.id = a.topic_id WHERE a.file_id = f.id)
                 FROM files f LEFT JOIN book_meta b ON b.file_id = f.id WHERE f.id = ?1 AND f.status = 'ok'",
                [id],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, Option<String>>(1)?,
                        r.get::<_, Option<String>>(2)?,
                        r.get::<_, Option<i32>>(3)?,
                        r.get::<_, Option<String>>(4)?,
                        r.get::<_, Option<String>>(5)?,
                    ))
                },
            )
            .optional()
            .map_err(sqlite_err)?;
        let Some((path, title, author, year, isbn, topic)) = r else {
            continue;
        };
        let p = Path::new(&path);
        let stem = p
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        rows.push((
            id,
            path.clone(),
            Facts {
                stem,
                title,
                author,
                year,
                isbn,
                topic,
                index: 0,
            },
            path,
        ));
    }
    rows.sort_by_key(|r| r.1.to_lowercase());
    let mut out = Vec::with_capacity(rows.len());
    for (i, (id, path, mut facts, _)) in rows.into_iter().enumerate() {
        facts.index = i;
        let p = Path::new(&path);
        let ext = p
            .extension()
            .map(|e| e.to_string_lossy().into_owned())
            .unwrap_or_default();
        let old_name = p
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let folder = p.parent().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default();
        let o = apply_rules(rules, &facts).map_err(bad_rule)?;
        // only names built from the embedded title can be wrong in a way the user did not type
        let uses_title = rules
            .iter()
            .any(|r| matches!(r, Rule::Template { pattern } if pattern.contains("{title}")));
        let outcome = if !o.missing.is_empty() {
            Outcome::Missing(o.missing.join(", "))
        } else {
            let stem = fit_stem(&o.stem, &ext, folder.chars().count(), DEFAULT_MAX_PATH);
            let cut = stem != o.stem;
            let new_name = if ext.is_empty() { stem } else { format!("{stem}.{ext}") };
            if new_name == old_name {
                Outcome::Unchanged
            } else {
                let doubt = uses_title
                    .then(|| doubt_reason(&facts.stem, &new_name, facts.title.as_deref()))
                    .flatten();
                Outcome::Changed(new_name, cut, doubt)
            }
        };
        out.push(RenameItem {
            file_id: id,
            path,
            old_name,
            outcome,
        });
    }
    Ok(out)
}

pub(crate) fn move_requests(items: &[RenameItem]) -> Vec<MoveRequest> {
    items
        .iter()
        .filter_map(|i| match &i.outcome {
            Outcome::Changed(n, ..) => Some(MoveRequest {
                file_id: i.file_id,
                to: Path::new(&i.path).with_file_name(n).to_string_lossy().into_owned(),
            }),
            _ => None,
        })
        .collect()
}

/// Resolves the rules for `req` and plans the renames; shared by preview and apply.
fn build_plan(store: &Store, req: &RenameRequestDto) -> Result<(Vec<RenameItem>, RenamePlanDto), ErrorDto> {
    let items = rename_items(store, &req.file_ids, &req.rules)?;
    let opts = MoveOptions {
        allow_chain: true,
        ..Default::default()
    };
    let plan = plan_moves(store, &move_requests(&items), &opts).map_err(store_err)?;
    let mut rows = Vec::with_capacity(items.len());
    for it in &items {
        let mut row = RenameRowDto {
            file_id: it.file_id,
            path: it.path.clone(),
            old_name: it.old_name.clone(),
            new_name: it.old_name.clone(),
            status: "unchanged".into(),
            reason: None,
            suffixed: false,
            truncated: false,
            doubt: None,
        };
        match &it.outcome {
            Outcome::Unchanged => {}
            Outcome::Missing(f) => {
                row.status = "missing_data".into();
                row.reason = Some(f.clone());
            }
            Outcome::Changed(_, cut, doubt) => {
                // a swapped file has two ops (park, finish); the last one carries the final name
                let op = plan.ops.iter().rev().find(|o| o.file_id == it.file_id);
                match op.map(|o| &o.status) {
                    Some(MoveStatus::Planned) => {
                        let o = op.expect("planned op");
                        row.status = "changed".into();
                        row.new_name = Path::new(&o.to)
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_default();
                        row.suffixed = o.renamed;
                        row.truncated = *cut;
                        row.doubt = doubt.map(str::to_string);
                    }
                    Some(MoveStatus::Blocked(b)) => {
                        row.status = "blocked".into();
                        row.reason = Some(b.code().to_string());
                    }
                    None => {}
                }
            }
        }
        rows.push(row);
    }
    let n = |s: &str| rows.iter().filter(|r| r.status == s).count() as u64;
    Ok((
        items,
        RenamePlanDto {
            changed_count: n("changed"),
            unchanged_count: n("unchanged"),
            missing_count: n("missing_data"),
            blocked_count: n("blocked"),
            suffixed_count: rows.iter().filter(|r| r.suffixed).count() as u64,
            rows,
        },
    ))
}

/// Settings key of the single stored preview slot: JSON `[request_key, plan_digest]`.
const PREVIEW_KEY: &str = "rename_preview";

/// Identifies a rename request (files and rules, not the exclusions) between preview and apply.
fn request_key(req: &RenameRequestDto) -> String {
    serde_json::to_string(&(&req.file_ids, &req.rules)).unwrap_or_default()
}

/// Fingerprint of everything a preview promises: every row's file, name and status.
fn plan_digest(plan: &RenamePlanDto) -> String {
    let json = serde_json::to_vec(&plan.rows).unwrap_or_default();
    blake3::hash(&json).to_hex().to_string()
}

impl Service {
    /// What the rules would do; touches nothing. Remembers the plan so [`Service::apply_rename`]
    /// can refuse to apply a different one if the data changes before the user confirms.
    pub fn rename_preview(&self, req: &RenameRequestDto) -> Result<RenamePlanDto, ErrorDto> {
        let store = self.store()?;
        let (_, plan) = build_plan(&store, req)?;
        // One slot, overwritten by every preview: the latest preview is the only one apply honours.
        let slot = serde_json::to_string(&(request_key(req), plan_digest(&plan))).unwrap_or_default();
        kv_set(&store, PREVIEW_KEY, &slot).map_err(store_err)?;
        Ok(plan)
    }

    /// Renames for real: re-plans from the same inputs, refuses if the plan differs from the last
    /// preview of the same request, and runs through the move journal, so it can be undone like any
    /// other batch.
    pub fn apply_rename(&self, req: &RenameRequestDto, ctl: &ScanControl) -> Result<ApplyResultDto, ErrorDto> {
        let mut store = self.store()?;
        let (mut items, current) = build_plan(&store, req)?;
        // Bound to the preview the user confirmed (kept in the database, so it also holds after a
        // restart): if the data moved since, the plan is not the one they saw, so refuse.
        let last: Option<(String, String)> = kv_get(&store, PREVIEW_KEY)
            .map_err(store_err)?
            .and_then(|v| serde_json::from_str(&v).ok());
        if let Some((key, digest)) = last.as_ref()
            && *key == request_key(req)
            && *digest != plan_digest(&current)
        {
            return Err(ErrorDto::new(
                "rename_plan_changed",
                "Dữ liệu đã thay đổi kể từ lúc xem trước. Hãy xem trước lại rồi áp dụng.",
            ));
        }
        store
            .conn()
            .execute("DELETE FROM settings WHERE key = ?1", [PREVIEW_KEY])
            .map_err(sqlite_err)?;
        items.retain(|i| !req.exclude_ids.contains(&i.file_id));
        let opts = MoveOptions {
            allow_chain: true,
            ..Default::default()
        };
        let plan = plan_moves(&store, &move_requests(&items), &opts).map_err(store_err)?;
        let s = apply_moves(&mut store, &plan, &*self.recycler, ctl, &opts).map_err(store_err)?;
        // Parking a file under a temporary name is bookkeeping, not an extra file: report files.
        let legs: u64 = store
            .conn()
            .query_row(
                "SELECT COUNT(*) FROM ops WHERE batch_id = ?1 AND state = 'done' AND dest LIKE '%\\.bo-swap-%.tmp'",
                [s.batch_id],
                |r| r.get::<_, i64>(0),
            )
            .map_err(sqlite_err)? as u64;
        Ok(ApplyResultDto {
            done: s.done.saturating_sub(legs),
            ..apply_result_dto(&s)
        })
    }

    pub fn rulesets(&self) -> Result<Vec<RulesetDto>, ErrorDto> {
        let store = self.store()?;
        let mut st = store
            .conn()
            .prepare("SELECT id, name, rules_json FROM rename_rulesets ORDER BY name COLLATE NOCASE")
            .map_err(sqlite_err)?;
        let rows = st
            .query_map([], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))
            })
            .map_err(sqlite_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(sqlite_err)?;
        Ok(rows
            .into_iter()
            .filter_map(|(id, name, json)| {
                serde_json::from_str(&json)
                    .ok()
                    .map(|rules| RulesetDto { id, name, rules })
            })
            .collect())
    }

    /// Saves under `name` (an existing set with the same name, any letter case, is replaced).
    pub fn save_ruleset(&self, name: &str, rules: &[Rule]) -> Result<RulesetDto, ErrorDto> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 80 {
            return Err(ErrorDto::new(
                "bad_ruleset_name",
                "Tên bộ quy tắc không được để trống và tối đa 80 ký tự.",
            ));
        }
        validate_all(rules).map_err(bad_rule)?;
        let json = serde_json::to_string(rules).map_err(|_| bad_rule("Không lưu được quy tắc."))?;
        let store = self.store()?;
        let existing: Option<i64> = store
            .conn()
            .query_row(
                "SELECT id FROM rename_rulesets WHERE name = ?1 COLLATE NOCASE",
                [name],
                |r| r.get(0),
            )
            .optional()
            .map_err(sqlite_err)?;
        let id = match existing {
            Some(id) => {
                store
                    .conn()
                    .execute(
                        "UPDATE rename_rulesets SET name = ?1, rules_json = ?2 WHERE id = ?3",
                        params![name, json, id],
                    )
                    .map_err(sqlite_err)?;
                id
            }
            None => {
                store
                    .conn()
                    .execute(
                        "INSERT INTO rename_rulesets (name, rules_json, created_at) VALUES (?1, ?2, strftime('%s','now'))",
                        params![name, json],
                    )
                    .map_err(sqlite_err)?;
                store.conn().last_insert_rowid()
            }
        };
        Ok(RulesetDto {
            id,
            name: name.to_string(),
            rules: rules.to_vec(),
        })
    }

    pub fn delete_ruleset(&self, id: i64) -> Result<(), ErrorDto> {
        let store = self.store()?;
        let n = store
            .conn()
            .execute("DELETE FROM rename_rulesets WHERE id = ?1", [id])
            .map_err(sqlite_err)?;
        if n == 0 {
            return Err(ErrorDto::new("unknown_ruleset", "Bộ quy tắc không tồn tại."));
        }
        Ok(())
    }
}
