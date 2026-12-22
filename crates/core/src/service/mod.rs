//! Application service used by the UI shell: scan, list duplicate groups, preview/apply a plan,
//! history, undo and crash recovery, all as serde DTOs (camelCase JSON).
//!
//! Stateless on purpose: every call opens its own connection to the DB file (WAL, so reads work
//! while a scan writes), and `apply` re-plans from the user's selection instead of trusting a
//! plan held in memory. Error messages are Vietnamese and never contain file paths.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::bookmeta::{extract_pending, pending_count};
use crate::control::ScanControl;
use crate::dedupe::{Group, exact_groups_with};
use crate::executor::{self, ApplySummary, Recycler};
use crate::hasher::hash_pending;
use crate::namehint::NameOrder;
use crate::planner::{self, OpStatus, Plan, PlanError, Selection};
use crate::recycle::caps_for;
use crate::scanner::{Progress, RunStatus, ScanError, ScanOptions, scan as scan_roots};
use crate::scanner_roots::{mark_offline, normalize_roots};
use crate::settings::Settings;
use crate::similar::{SimilarGroup, similar_groups};
use crate::store::{Store, StoreError};

pub use crate::service_classify::{
    AssignDto, AssignResultDto, BookPickDto, ClassificationExclusionDto, ExclusionChangeDto, LevelCountsDto, ReasonDto,
    SuggestionApplyDto, SuggestionDto, SuggestionFilterDto, SuggestionPageDto, TagDto, TagResultDto, TemplateApplyDto,
    TopicDto,
};
pub use crate::service_export::ExportResultDto;
pub use crate::service_move::{MoveItemDto, MoveOpDto, MovePlanDto, MoveToDto};
pub use crate::service_new::LastScanDto;
pub use crate::service_rename::{RenamePlanDto, RenameRequestDto, RenameRowDto, RulesetDto};
pub use crate::service_roots::RootDto;
pub use crate::service_semantic::{ClassificationReportDto, ClusterDto, ClustersDto, LevelAccuracyDto};

mod dto;
mod map;

pub use dto::*;
pub(crate) use map::*;

fn root_missing_err() -> ErrorDto {
    ErrorDto::new("root_not_found", "Thư mục cần quét không hợp lệ.")
}

/// `delete`, `move` or `rename`. A rename is stored as a move that stays in its folder, which also
/// identifies the batches of older versions.
fn batch_kind(conn: &rusqlite::Connection, id: i64) -> rusqlite::Result<String> {
    let mut st = conn.prepare("SELECT kind, path, dest FROM ops WHERE batch_id = ?1")?;
    let ops: Vec<(String, String, Option<String>)> = st
        .query_map([id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let folder = |p: &str| p.rsplit_once(['\\', '/']).map(|(f, _)| f.to_lowercase());
    let renamed = !ops.is_empty()
        && ops
            .iter()
            .all(|(k, from, to)| k == "move" && to.as_deref().is_some_and(|t| folder(t) == folder(from)));
    Ok(match ops.first() {
        _ if renamed => "rename".into(),
        Some((kind, ..)) => kind.clone(),
        None => "delete".into(),
    })
}

/// Files of a folder that was unreachable at the last scan are not touched: their copies may
/// not be where the index says.
fn block_offline(store: &Store, plan: &mut Plan) -> rusqlite::Result<()> {
    let mut st = store
        .conn()
        .prepare("SELECT 1 FROM files f JOIN roots r ON r.id = f.root_id WHERE f.id = ?1 AND r.online = 0")?;
    for op in &mut plan.ops {
        if op.status == OpStatus::Planned && st.exists([op.file_row_id])? {
            op.status = OpStatus::Blocked(planner::BlockReason::RootOffline);
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- service

pub struct Service {
    pub(crate) db: PathBuf,
    pub(crate) recycler: Arc<dyn Recycler + Send + Sync>,
    /// Content vectors reused between suggestion pages, reports and clusters.
    pub(crate) embed_cache: crate::service_classify::EmbedCache,
}

impl Service {
    pub fn new(db: PathBuf, recycler: Arc<dyn Recycler + Send + Sync>) -> Self {
        Service {
            db,
            recycler,
            embed_cache: Default::default(),
        }
    }

    /// How many content vectors were computed (not reused) so far; for tests and diagnostics.
    #[doc(hidden)]
    pub fn embed_computations(&self) -> u64 {
        self.embed_cache.computed()
    }

    /// Cheap synchronous validation so callers can refuse a bad scan request immediately.
    pub fn check_roots(roots: &[PathBuf]) -> Result<(), ErrorDto> {
        if roots.is_empty() {
            return Err(ErrorDto::new("no_roots", "Chưa chọn thư mục nào để quét."));
        }
        // A folder that is gone (unplugged drive) is skipped by the scan; only "none reachable" fails.
        if !roots.iter().any(|r| r.is_dir()) {
            return Err(ErrorDto::new(
                "root_not_found",
                "Không có thư mục nào để quét tồn tại hoặc truy cập được.",
            ));
        }
        Ok(())
    }

    pub(crate) fn store(&self) -> Result<Store, ErrorDto> {
        Store::open(&self.db).map_err(store_err)
    }

    /// Scan then hash. `progress` is called from this thread with monotonic counters.
    pub fn scan(
        &self,
        roots: &[PathBuf],
        excludes: &[String],
        ctl: &ScanControl,
        progress: &mut dyn FnMut(&ProgressDto),
    ) -> Result<ScanResultDto, ErrorDto> {
        self.scan_inner(roots, excludes, ctl, progress, true)
    }

    /// A scan started by the folder watcher: same work, but it does not replace the remembered
    /// folders (the watcher may scan only the reachable part of them).
    pub fn scan_watched(
        &self,
        roots: &[PathBuf],
        excludes: &[String],
        ctl: &ScanControl,
        progress: &mut dyn FnMut(&ProgressDto),
    ) -> Result<ScanResultDto, ErrorDto> {
        self.scan_inner(roots, excludes, ctl, progress, false)
    }

    fn scan_inner(
        &self,
        roots: &[PathBuf],
        excludes: &[String],
        ctl: &ScanControl,
        progress: &mut dyn FnMut(&ProgressDto),
        remember: bool,
    ) -> Result<ScanResultDto, ErrorDto> {
        Self::check_roots(roots)?;
        let mut store = self.store()?;
        let (reachable, missing): (Vec<PathBuf>, Vec<PathBuf>) = roots.iter().cloned().partition(|r| r.is_dir());
        let offline = normalize_roots(&missing).map_err(|_| root_missing_err())?;
        let online = normalize_roots(&reachable).map_err(|_| root_missing_err())?;
        mark_offline(store.conn(), &offline).map_err(sqlite_err)?;
        let settings = Settings::load(&store).map_err(store_err)?;
        let opts = ScanOptions {
            excludes: excludes.to_vec(),
            extensions: crate::settings::normalize_extensions(&settings.scan_extensions),
            skip_project_folders: settings.skip_project_folders,
            project_folders: settings.project_folders.clone(),
        };
        let mut last = Progress::default();
        let s = scan_roots(&mut store, &online, &opts, ctl, &mut |p| {
            last = *p;
            progress(&ProgressDto {
                phase: "scanning".into(),
                files_seen: p.files_seen,
                files_hashed: 0,
                errors: p.errors,
                done: 0,
                total: 0,
            });
        })
        .map_err(scan_err)?;
        if s.status == RunStatus::Completed {
            crate::service_new::after_scan(&store, remember.then_some((roots, excludes))).map_err(store_err)?;
        }
        let mut res = ScanResultDto {
            status: s.status.as_str().to_string(),
            files_seen: s.files_seen,
            errors: s.errors,
            reparse: s.reparse,
            cloud_only: s.cloud_only,
            head_tail_hashed: 0,
            full_hashed: 0,
            metadata_read: 0,
            scan_pdfs: 0,
            offline_roots: offline.iter().map(|p| p.to_string_lossy().into_owned()).collect(),
            skipped_project_dirs: s.skipped_project_dirs,
        };
        if s.status == RunStatus::Cancelled {
            progress(&ProgressDto {
                phase: "cancelled".into(),
                files_seen: last.files_seen,
                files_hashed: 0,
                errors: last.errors,
                done: 0,
                total: 0,
            });
            return Ok(res);
        }
        progress(&ProgressDto {
            phase: "hashing".into(),
            files_seen: s.files_seen,
            files_hashed: 0,
            errors: s.errors,
            done: 0,
            total: 0,
        });
        let h = hash_pending(&mut store, ctl, &mut |p| {
            progress(&ProgressDto {
                phase: if p.comparing { "comparing" } else { "hashing" }.into(),
                files_seen: s.files_seen,
                files_hashed: p.files_hashed,
                errors: s.errors + p.errors,
                done: p.done,
                total: p.total,
            });
        })
        .map_err(scan_err)?;
        res.head_tail_hashed = h.head_tail_hashed;
        res.full_hashed = h.full_hashed;
        res.errors += h.errors;
        if !ctl.is_cancelled() {
            let hashed = h.head_tail_hashed + h.full_hashed;
            let total = pending_count(&store).map_err(scan_err)?;
            let m = extract_pending(&mut store, ctl, NameOrder::default(), &mut |n| {
                progress(&ProgressDto {
                    phase: "reading".into(),
                    files_seen: s.files_seen,
                    files_hashed: hashed.max(n),
                    errors: res.errors,
                    done: n,
                    total,
                });
            })
            .map_err(scan_err)?;
            res.metadata_read = m.read;
            res.scan_pdfs = m.scan_pdfs;
        }
        let phase = if ctl.is_cancelled() { "cancelled" } else { "done" };
        if ctl.is_cancelled() {
            res.status = "cancelled".into();
        }
        progress(&ProgressDto {
            phase: phase.into(),
            files_seen: s.files_seen,
            files_hashed: h.head_tail_hashed + h.full_hashed,
            errors: res.errors,
            done: 0,
            total: 0,
        });
        Ok(res)
    }

    /// Files the last completed scan could not open or read (`status = 'error'`), by path, at most
    /// `limit`. Rows of roots that scan did not cover (offline, dropped from the list) are older
    /// news and are not listed.
    pub fn scan_errors(&self, limit: usize) -> Result<Vec<ScanErrorDto>, ErrorDto> {
        let store = self.store()?;
        let mut st = store
            .conn()
            .prepare(
                "SELECT path, COALESCE(error_reason, 'unreadable') FROM files
                 WHERE status = 'error'
                   AND last_seen_run = (SELECT MAX(id) FROM scan_runs WHERE status = 'completed')
                 ORDER BY path LIMIT ?1",
            )
            .map_err(sqlite_err)?;
        let rows = st
            .query_map([limit as i64], |r| {
                Ok(ScanErrorDto {
                    path: r.get(0)?,
                    reason: r.get(1)?,
                })
            })
            .map_err(sqlite_err)?
            .collect::<Result<_, _>>()
            .map_err(sqlite_err)?;
        Ok(rows)
    }

    /// Duplicate groups, most reclaimable space first (ties by id for a stable order).
    pub fn groups(&self) -> Result<Vec<GroupDto>, ErrorDto> {
        let store = self.store()?;
        let rules = Settings::load(&store).map_err(store_err)?.keep_rules();
        let mut gs: Vec<GroupDto> = exact_groups_with(&store, &rules)
            .map_err(store_err)?
            .iter()
            .map(|g| group_dto(g, &rules))
            .collect();
        gs.sort_by(|a, b| {
            b.reclaimable_bytes
                .cmp(&a.reclaimable_bytes)
                .then_with(|| a.id.cmp(&b.id))
        });
        Ok(gs)
    }

    /// Suspected duplicates (by name/size), most members first. Review only.
    pub fn similar_groups(&self) -> Result<SimilarReportDto, ErrorDto> {
        let store = self.store()?;
        let settings = Settings::load(&store).map_err(store_err)?;
        let dismissed = self.dismissed(&store)?;
        let r = similar_groups(&store, &settings.params(), &settings.keep_rules(), &Default::default())
            .map_err(store_err)?;
        let mut all: Vec<SimilarGroupDto> = r.groups.iter().map(similar_dto).collect();
        all.sort_by(|a, b| b.members.len().cmp(&a.members.len()).then_with(|| a.id.cmp(&b.id)));
        let (hidden, groups) = all.into_iter().partition(|g| dismissed.contains(&g.id));
        Ok(SimilarReportDto {
            groups,
            dismissed: hidden,
            comparisons: r.stats.comparisons,
            skipped_blocks: r.stats.skipped_blocks,
            skipped_files: r.stats.skipped_files,
        })
    }

    /// The files of one batch in the order they were run. The temporary name used to swap two
    /// files is folded away: the file shows its original name.
    pub fn batch_files(&self, batch_id: i64) -> Result<Vec<BatchFileDto>, ErrorDto> {
        let store = self.store()?;
        let mut st = store
            .conn()
            .prepare("SELECT path, dest, state FROM ops WHERE batch_id = ?1 ORDER BY seq")
            .map_err(sqlite_err)?;
        let rows: Vec<BatchFileDto> = st
            .query_map([batch_id], |r| {
                Ok(BatchFileDto {
                    from: r.get(0)?,
                    to: r.get(1)?,
                    state: r.get(2)?,
                })
            })
            .map_err(sqlite_err)?
            .collect::<Result<_, _>>()
            .map_err(sqlite_err)?;
        let parked: std::collections::HashMap<String, String> = rows
            .iter()
            .filter_map(|f| {
                let to = f.to.as_deref()?;
                to.contains(".bo-swap-").then(|| (to.to_string(), f.from.clone()))
            })
            .collect();
        Ok(rows
            .into_iter()
            .filter(|f| !f.to.as_deref().is_some_and(|t| t.contains(".bo-swap-")))
            .map(|mut f| {
                if let Some(original) = parked.get(&f.from) {
                    f.from = original.clone();
                }
                f
            })
            .collect())
    }

    /// Why a folder cannot be added to the scan list, if it cannot.
    pub fn check_root(&self, path: &str) -> Result<(), ErrorDto> {
        match std::fs::metadata(crate::scanner::long_path(std::path::Path::new(path))) {
            Ok(m) if m.is_dir() => Ok(()),
            Ok(_) => Err(ErrorDto::new("root_is_file", "Đây là một file, không phải thư mục.")),
            Err(_) => Err(ErrorDto::new(
                "root_missing",
                "Không tìm thấy thư mục này, hoặc không truy cập được.",
            )),
        }
    }

    fn dismissed(&self, store: &Store) -> Result<std::collections::HashSet<String>, ErrorDto> {
        let mut st = store.conn().prepare("SELECT key FROM dismissals").map_err(sqlite_err)?;
        let set = st
            .query_map([], |r| r.get::<_, String>(0))
            .map_err(sqlite_err)?
            .collect::<Result<_, _>>()
            .map_err(sqlite_err)?;
        Ok(set)
    }

    /// Marks a suspected group as "not a duplicate" so it is not listed again.
    pub fn dismiss_similar(&self, group_id: &str) -> Result<(), ErrorDto> {
        if !group_id.starts_with("s:") || group_id.len() > 64 {
            return Err(ErrorDto::new(
                "unknown_group",
                "Nhóm được chọn không còn tồn tại, hãy quét lại.",
            ));
        }
        let store = self.store()?;
        store
            .conn()
            .execute("INSERT OR IGNORE INTO dismissals (key) VALUES (?1)", [group_id])
            .map_err(sqlite_err)?;
        Ok(())
    }

    /// Takes back "not a duplicate": the group is listed again.
    pub fn restore_similar(&self, group_id: &str) -> Result<(), ErrorDto> {
        self.store()?
            .conn()
            .execute("DELETE FROM dismissals WHERE key = ?1", [group_id])
            .map_err(sqlite_err)?;
        Ok(())
    }

    pub fn settings(&self) -> Result<SettingsDto, ErrorDto> {
        Settings::load(&self.store()?).map_err(store_err)
    }

    pub fn save_settings(&self, s: &SettingsDto) -> Result<SettingsDto, ErrorDto> {
        let mut clean = s.clone();
        clean.scan_extensions = crate::settings::normalize_extensions(&clean.scan_extensions);
        clean.uncategorized_folders = clean
            .uncategorized_folders
            .iter()
            .map(|f| f.trim().to_lowercase())
            .collect();
        clean.project_folders = clean.project_folders.iter().map(|f| f.trim().to_lowercase()).collect();
        clean.validate().map_err(|m| ErrorDto::new("bad_settings", &m))?;
        clean.format_order = clean.format_order.iter().map(|e| e.to_lowercase()).collect();
        clean.save(&self.store()?).map_err(store_err)?;
        Ok(clean)
    }

    /// The path to show in Explorer: only files the app has indexed and that still exist.
    pub fn reveal_target(&self, path: &str) -> Result<PathBuf, ErrorDto> {
        let store = self.store()?;
        let known: i64 = store
            .conn()
            .query_row("SELECT COUNT(*) FROM files WHERE path = ?1", [path], |r| r.get(0))
            .map_err(sqlite_err)?;
        if known == 0 || path.contains('"') {
            return Err(ErrorDto::new(
                "unknown_path",
                "File này không nằm trong danh sách đã quét.",
            ));
        }
        let p = PathBuf::from(path);
        if !p.exists() {
            return Err(ErrorDto::new(
                "file_missing",
                "File không còn ở vị trí này. Hãy quét lại.",
            ));
        }
        Ok(p)
    }

    fn build_plan(&self, store: &Store, sels: &[SelectionDto]) -> Result<Plan, ErrorDto> {
        let rules = Settings::load(store).map_err(store_err)?.keep_rules();
        let groups = exact_groups_with(store, &rules).map_err(store_err)?;
        let mut selections = Vec::new();
        for s in sels {
            let hash = from_hex(&s.group_id).ok_or_else(|| plan_err(PlanError::UnknownGroup { group_hash: vec![] }))?;
            selections.push(Selection {
                group_hash: hash,
                delete: s.delete_ids.clone(),
            });
        }
        let caps = caps_for(store).map_err(store_err)?;
        let mut plan = planner::plan(&groups, &selections, &caps).map_err(plan_err)?;
        block_offline(store, &mut plan).map_err(sqlite_err)?;
        Ok(plan)
    }

    pub fn preview(&self, sels: &[SelectionDto]) -> Result<PlanDto, ErrorDto> {
        let store = self.store()?;
        Ok(plan_dto(&self.build_plan(&store, sels)?))
    }

    /// Re-plans from `sels` and executes; nothing is held between preview and apply.
    pub fn apply(&self, sels: &[SelectionDto], ctl: &ScanControl) -> Result<ApplyResultDto, ErrorDto> {
        let mut store = self.store()?;
        let plan = self.build_plan(&store, sels)?;
        let s = executor::apply(&mut store, &plan, &*self.recycler, ctl).map_err(store_err)?;
        Ok(apply_result_dto(&s))
    }

    pub fn history(&self) -> Result<HistoryDto, ErrorDto> {
        let store = self.store()?;
        let conn = store.conn();
        let mut st = conn
            .prepare("SELECT id, CAST(created_at AS INTEGER), status FROM batches ORDER BY id DESC")
            .map_err(sqlite_err)?;
        let rows: Vec<(i64, i64, String)> = st
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .map_err(sqlite_err)?
            .collect::<Result<_, _>>()
            .map_err(sqlite_err)?;
        let mut batches = Vec::new();
        for (id, created_at_secs, status) in rows {
            // parking a file under a temporary name during a swap is not one more file
            let mut cs = conn
                .prepare(
                    "SELECT state, COUNT(*) FROM ops WHERE batch_id = ?1
                     AND COALESCE(dest, '') NOT LIKE '%.bo-swap-%' GROUP BY state",
                )
                .map_err(sqlite_err)?;
            let counts: BTreeMap<String, u64> = cs
                .query_map([id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)? as u64)))
                .map_err(sqlite_err)?
                .collect::<Result<_, _>>()
                .map_err(sqlite_err)?;
            let kind = batch_kind(conn, id).map_err(sqlite_err)?;
            batches.push(BatchDto {
                id,
                created_at_secs,
                status,
                kind,
                total: counts.values().sum(),
                counts,
            });
        }
        Ok(HistoryDto { batches })
    }

    pub fn undo(&self, batch_id: i64) -> Result<UndoResultDto, ErrorDto> {
        self.undo_ctl(batch_id, &ScanControl::new())
    }

    /// [`Service::undo`] that stops between files when `ctl` is cancelled (batch stays partially undone).
    pub fn undo_ctl(&self, batch_id: i64, ctl: &ScanControl) -> Result<UndoResultDto, ErrorDto> {
        let mut store = self.store()?;
        let known: i64 = store
            .conn()
            .query_row("SELECT COUNT(*) FROM batches WHERE id = ?1", [batch_id], |r| r.get(0))
            .map_err(sqlite_err)?;
        if known == 0 {
            return Err(ErrorDto::new("unknown_batch", "Lô cần hoàn tác không tồn tại."));
        }
        if executor::batch_status(&store, batch_id).map_err(store_err)?.as_deref() == Some("nothing_done") {
            return Err(ErrorDto::new(
                "nothing_to_undo",
                "Lô này không làm được gì nên không có gì để hoàn tác.",
            ));
        }
        let u = executor::undo_ctl(&mut store, batch_id, &*self.recycler, ctl).map_err(store_err)?;
        Ok(UndoResultDto {
            batch_id,
            restored: u.restored,
            skipped: u.skipped,
        })
    }

    /// Reconcile operations left `in_progress` by a crash; call once at startup.
    pub fn recover(&self) -> Result<RecoverResultDto, ErrorDto> {
        let mut store = self.store()?;
        let r = executor::recover(&mut store, &*self.recycler).map_err(store_err)?;
        Ok(RecoverResultDto {
            done: r.done,
            failed: r.failed,
        })
    }
}
