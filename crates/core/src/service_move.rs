//! Move preview/apply/undo for the UI. Part of `Service`.

use std::collections::HashMap;
use std::path::Path;

use rusqlite::OptionalExtension;
use serde::{Deserialize, Serialize};

use crate::control::ScanControl;
use crate::mover::{MoveOptions, MovePlan, MoveRequest, MoveStatus, apply_moves, plan_moves, sanitize_component};
use crate::service::{ApplyResultDto, ErrorDto, Service, apply_result_dto, sqlite_err, store_err};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveItemDto {
    pub file_id: i64,
    pub topic_id: i64,
}

/// A move to an exact path (used by renaming).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveToDto {
    pub file_id: i64,
    pub to: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveOpDto {
    pub file_id: i64,
    pub from: String,
    pub to: String,
    pub size: u64,
    /// The name was taken, so a numbered suffix was added.
    pub renamed: bool,
    pub cross_volume: bool,
    /// `planned` or `blocked`.
    pub status: String,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MovePlanDto {
    pub ops: Vec<MoveOpDto>,
    pub planned_count: u64,
    pub blocked_count: u64,
    pub renamed_count: u64,
    pub cross_volume_count: u64,
    pub total_bytes: u64,
}

fn plan_dto(p: &MovePlan) -> MovePlanDto {
    let ops: Vec<MoveOpDto> = p
        .ops
        .iter()
        .map(|o| MoveOpDto {
            file_id: o.file_id,
            from: o.from.clone(),
            to: o.to.clone(),
            size: o.pre_size.max(0) as u64,
            renamed: o.renamed,
            cross_volume: o.cross_volume,
            status: if o.status == MoveStatus::Planned {
                "planned"
            } else {
                "blocked"
            }
            .into(),
            reason: match &o.status {
                MoveStatus::Blocked(b) => Some(b.code().to_string()),
                MoveStatus::Planned => None,
            },
        })
        .collect();
    let planned: Vec<&MoveOpDto> = ops.iter().filter(|o| o.status == "planned").collect();
    MovePlanDto {
        planned_count: planned.len() as u64,
        blocked_count: (ops.len() - planned.len()) as u64,
        renamed_count: planned.iter().filter(|o| o.renamed).count() as u64,
        cross_volume_count: planned.iter().filter(|o| o.cross_volume).count() as u64,
        total_bytes: planned.iter().map(|o| o.size).sum(),
        ops,
    }
}

fn bad_dest() -> ErrorDto {
    ErrorDto::new("bad_dest", "Thư mục đích phải là đường dẫn đầy đủ (ví dụ D:\\Sách).")
}

/// Windows folders no library should be moved into: `%SystemRoot%`, `%ProgramFiles%`,
/// `%ProgramFiles(x86)%`, `%ProgramData%` (and `C:\Windows` when the variables are missing).
fn system_dirs() -> Vec<String> {
    let mut dirs: Vec<String> = [
        "SystemRoot",
        "windir",
        "ProgramFiles",
        "ProgramFiles(x86)",
        "ProgramW6432",
        "ProgramData",
    ]
    .iter()
    .filter_map(|v| std::env::var(v).ok())
    .collect();
    dirs.push(r"C:\Windows".into());
    dirs.into_iter()
        .map(|d| crate::mover::normalize_dir(&d).to_lowercase())
        .filter(|d| !d.is_empty())
        .collect()
}

/// True when `dir` is a system folder or inside one (case-insensitive, on folder boundaries).
fn under_system_dir(dir: &str) -> bool {
    let d = crate::mover::normalize_dir(dir).to_lowercase();
    system_dirs()
        .iter()
        .any(|s| d == *s || d.strip_prefix(s.as_str()).is_some_and(|rest| rest.starts_with('\\')))
}

/// Exact destinations must be absolute plain paths, as the topic layout's root must be.
fn check_exact_dests(items: &[MoveToDto]) -> Result<Vec<MoveRequest>, ErrorDto> {
    items
        .iter()
        .map(|i| {
            let to = i.to.trim();
            if to.is_empty() || !Path::new(to).is_absolute() || to.starts_with(r"\\?\") {
                return Err(ErrorDto::new(
                    "bad_dest",
                    "Đường dẫn đích phải là đường dẫn đầy đủ (ví dụ D:\\Sách\\tên.pdf).",
                ));
            }
            Ok(MoveRequest {
                file_id: i.file_id,
                to: to.to_string(),
            })
        })
        .collect()
}

impl Service {
    /// Folder path of every topic below the destination root, names made filesystem-safe.
    fn topic_dirs(&self, store: &crate::store::Store) -> Result<HashMap<i64, Vec<String>>, ErrorDto> {
        let mut st = store
            .conn()
            .prepare("SELECT id, name, parent_id FROM topics")
            .map_err(sqlite_err)?;
        let rows: Vec<(i64, String, Option<i64>)> = st
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .map_err(sqlite_err)?
            .collect::<Result<_, _>>()
            .map_err(sqlite_err)?;
        let by_id: HashMap<i64, (String, Option<i64>)> = rows.iter().map(|(i, n, p)| (*i, (n.clone(), *p))).collect();
        let mut out = HashMap::new();
        for (id, _, _) in &rows {
            let mut chain = Vec::new();
            let mut cur = Some(*id);
            while let Some(c) = cur {
                let Some((name, parent)) = by_id.get(&c) else { break };
                chain.push(sanitize_component(name));
                cur = *parent;
                if chain.len() > 16 {
                    break;
                }
            }
            chain.reverse();
            out.insert(*id, chain);
        }
        Ok(out)
    }

    fn requests_for_topics(
        &self,
        store: &crate::store::Store,
        dest_root: &str,
        items: &[MoveItemDto],
    ) -> Result<Vec<MoveRequest>, ErrorDto> {
        let root = crate::mover::normalize_dir(dest_root);
        let root = root.as_str();
        if root.is_empty() || !Path::new(root).is_absolute() || root.starts_with(r"\\?\") {
            return Err(bad_dest());
        }
        if under_system_dir(root) {
            return Err(ErrorDto::new(
                "dest_system_dir",
                "Không thể di chuyển vào thư mục hệ thống của Windows (Windows, Program Files, ProgramData). Hãy chọn thư mục khác.",
            ));
        }
        let dirs = self.topic_dirs(store)?;
        let mut reqs = Vec::with_capacity(items.len());
        for it in items {
            let Some(chain) = dirs.get(&it.topic_id) else {
                return Err(ErrorDto::new("unknown_topic", "Chủ đề không tồn tại."));
            };
            let from: Option<String> = store
                .conn()
                .query_row("SELECT path FROM files WHERE id = ?1", [it.file_id], |r| r.get(0))
                .optional()
                .map_err(sqlite_err)?;
            let name = from
                .as_deref()
                .and_then(|p| Path::new(p).file_name())
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let mut to = root.replace('/', "\\");
            for c in chain {
                to.push('\\');
                to.push_str(c);
            }
            to.push('\\');
            to.push_str(&name);
            reqs.push(MoveRequest {
                file_id: it.file_id,
                to,
            });
        }
        Ok(reqs)
    }

    /// Plan (nothing is touched) for moving the given files into `<dest_root>\<topic path>\`.
    pub fn preview_move(&self, dest_root: &str, items: &[MoveItemDto]) -> Result<MovePlanDto, ErrorDto> {
        let store = self.store()?;
        let reqs = self.requests_for_topics(&store, dest_root, items)?;
        let plan = plan_moves(&store, &reqs, &MoveOptions::default()).map_err(store_err)?;
        Ok(plan_dto(&plan))
    }

    /// Re-plans from the same inputs and moves; nothing is held between preview and apply.
    pub fn apply_move(
        &self,
        dest_root: &str,
        items: &[MoveItemDto],
        ctl: &ScanControl,
    ) -> Result<ApplyResultDto, ErrorDto> {
        let mut store = self.store()?;
        let reqs = self.requests_for_topics(&store, dest_root, items)?;
        let opts = MoveOptions {
            dest_root: Some(crate::mover::normalize_dir(dest_root).into()),
            ..Default::default()
        };
        let plan = plan_moves(&store, &reqs, &opts).map_err(store_err)?;
        let s = apply_moves(&mut store, &plan, &*self.recycler, ctl, &opts).map_err(store_err)?;
        Ok(apply_result_dto(&s))
    }

    /// Plan for moves to exact paths (renaming and other layouts).
    pub fn preview_move_to(&self, items: &[MoveToDto]) -> Result<MovePlanDto, ErrorDto> {
        let store = self.store()?;
        let reqs = check_exact_dests(items)?;
        let plan = plan_moves(&store, &reqs, &MoveOptions::default()).map_err(store_err)?;
        Ok(plan_dto(&plan))
    }

    pub fn apply_move_to(&self, items: &[MoveToDto], ctl: &ScanControl) -> Result<ApplyResultDto, ErrorDto> {
        let mut store = self.store()?;
        let reqs = check_exact_dests(items)?;
        let opts = MoveOptions::default();
        let plan = plan_moves(&store, &reqs, &opts).map_err(store_err)?;
        let s = apply_moves(&mut store, &plan, &*self.recycler, ctl, &opts).map_err(store_err)?;
        Ok(apply_result_dto(&s))
    }
}
