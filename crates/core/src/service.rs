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

use crate::bookmeta::extract_pending;
use crate::control::ScanControl;
use crate::dedupe::{Group, exact_groups_with};
use crate::executor::{self, Recycler};
use crate::hasher::hash_pending;
use crate::namehint::NameOrder;
use crate::planner::{self, OpStatus, Plan, PlanError, Selection};
use crate::recycle::caps_for;
use crate::scanner::{Progress, RunStatus, ScanError, ScanOptions, scan as scan_roots};
use crate::settings::Settings;
use crate::similar::{SimilarGroup, similar_groups};
use crate::store::{Store, StoreError};

pub use crate::service_classify::{
    AssignDto, AssignResultDto, LevelCountsDto, ReasonDto, SuggestionDto, SuggestionFilterDto, SuggestionPageDto,
    TopicDto,
};
pub use crate::service_export::ExportResultDto;
pub use crate::service_move::{MoveItemDto, MoveOpDto, MovePlanDto, MoveToDto};
pub use crate::service_rename::{RenamePlanDto, RenameRequestDto, RenameRowDto, RulesetDto};
pub use crate::service_semantic::{ClassificationReportDto, ClusterDto, ClustersDto, LevelAccuracyDto};

// ---------------------------------------------------------------- DTOs

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorDto {
    pub code: String,
    pub message: String,
}

impl ErrorDto {
    pub fn new(code: &str, message: &str) -> Self {
        ErrorDto {
            code: code.to_string(),
            message: message.to_string(),
        }
    }
}

impl std::fmt::Display for ErrorDto {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for ErrorDto {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressDto {
    /// `scanning`, `hashing`, `reading`, `done` or `cancelled`.
    pub phase: String,
    pub files_seen: u64,
    pub files_hashed: u64,
    pub errors: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResultDto {
    pub status: String,
    pub files_seen: u64,
    pub errors: u64,
    pub reparse: u64,
    pub cloud_only: u64,
    pub head_tail_hashed: u64,
    pub full_hashed: u64,
    /// Files whose metadata was read or guessed in this scan.
    pub metadata_read: u64,
    /// PDFs whose first page is an image only.
    pub scan_pdfs: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberDto {
    pub id: i64,
    pub path: String,
    pub size: i64,
    pub mtime_secs: i64,
    pub volume_id: Option<String>,
    /// Lower-case extension without the dot.
    pub ext: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupDto {
    pub id: String,
    pub size: i64,
    pub members: Vec<MemberDto>,
    pub keep_index: usize,
    pub keep_reason: String,
    pub reclaimable_by_volume: BTreeMap<String, u64>,
    pub reclaimable_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectionDto {
    pub group_id: String,
    pub delete_ids: Vec<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanOpDto {
    pub id: i64,
    pub path: String,
    pub size: i64,
    pub group_id: String,
    /// `planned` or `blocked`.
    pub status: String,
    pub block_reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanDto {
    pub ops: Vec<PlanOpDto>,
    pub planned_count: u64,
    pub blocked_count: u64,
    pub reclaimable_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyResultDto {
    pub batch_id: i64,
    pub done: u64,
    pub skipped: u64,
    pub failed: u64,
    pub blocked: u64,
    pub cancelled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UndoResultDto {
    pub batch_id: i64,
    pub restored: u64,
    pub skipped: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecoverResultDto {
    pub done: u64,
    pub failed: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchDto {
    pub id: i64,
    pub created_at_secs: i64,
    pub status: String,
    /// `delete` or `move`.
    pub kind: String,
    pub total: u64,
    pub counts: BTreeMap<String, u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryDto {
    pub batches: Vec<BatchDto>,
}

/// Suspected-duplicate group: for review only, never deletable.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SimilarGroupDto {
    pub id: String,
    /// `version`, `format`, `size` or `name`.
    pub kind: String,
    pub score: f64,
    pub reason: String,
    pub members: Vec<MemberDto>,
    pub keep_index: usize,
    pub keep_reason: String,
    /// True for `version` and `format`: the default is to keep every member.
    pub keep_all: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SimilarReportDto {
    pub groups: Vec<SimilarGroupDto>,
    pub comparisons: u64,
    pub skipped_blocks: u64,
    pub skipped_files: u64,
}

pub type SettingsDto = Settings;

// ---------------------------------------------------------------- errors

pub(crate) fn store_err(e: StoreError) -> ErrorDto {
    match e {
        StoreError::NewerSchema { .. } => ErrorDto::new(
            "newer_schema",
            "Cơ sở dữ liệu được tạo bởi phiên bản mới hơn của ứng dụng.",
        ),
        StoreError::Sqlite(_) => ErrorDto::new("store_error", "Không đọc hoặc ghi được cơ sở dữ liệu."),
    }
}

pub(crate) fn sqlite_err(_: rusqlite::Error) -> ErrorDto {
    ErrorDto::new("store_error", "Không đọc hoặc ghi được cơ sở dữ liệu.")
}

fn scan_err(e: ScanError) -> ErrorDto {
    match e {
        ScanError::Store(s) => store_err(s),
        ScanError::Sqlite(e) => sqlite_err(e),
        ScanError::BadGlob(_) => ErrorDto::new("bad_exclude", "Mẫu loại trừ không hợp lệ."),
        ScanError::Io(_) => ErrorDto::new("scan_failed", "Quét thất bại do lỗi đọc đĩa."),
    }
}

fn plan_err(e: PlanError) -> ErrorDto {
    match e {
        PlanError::UnknownGroup { .. } => {
            ErrorDto::new("unknown_group", "Nhóm được chọn không còn tồn tại, hãy quét lại.")
        }
        PlanError::NotInGroup { .. } => ErrorDto::new("not_in_group", "Có file được chọn không thuộc nhóm tương ứng."),
        PlanError::WouldDeleteAllCopies { .. } => ErrorDto::new(
            "would_delete_all_copies",
            "Không được xóa mọi bản của một nhóm: phải giữ lại ít nhất một bản.",
        ),
    }
}

// ---------------------------------------------------------------- helpers

fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn from_hex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) || !s.is_ascii() {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}

fn group_dto(g: &Group) -> GroupDto {
    GroupDto {
        id: to_hex(&g.hash),
        size: g.size,
        members: g
            .members
            .iter()
            .map(|m| MemberDto {
                id: m.file_row_id,
                path: m.path.clone(),
                size: m.size,
                mtime_secs: m.mtime.div_euclid(1_000_000_000),
                volume_id: m.volume_id.clone(),
                ext: m.ext.clone(),
            })
            .collect(),
        keep_index: g.keep,
        keep_reason: g.keep_reason.clone(),
        reclaimable_by_volume: g.reclaimable_by_volume.clone(),
        reclaimable_bytes: g.reclaimable_by_volume.values().sum(),
    }
}

fn member_dto(m: &crate::dedupe::Member) -> MemberDto {
    MemberDto {
        id: m.file_row_id,
        path: m.path.clone(),
        size: m.size,
        mtime_secs: m.mtime.div_euclid(1_000_000_000),
        volume_id: m.volume_id.clone(),
        ext: m.ext.clone(),
    }
}

fn similar_dto(g: &SimilarGroup) -> SimilarGroupDto {
    SimilarGroupDto {
        id: g.id.clone(),
        kind: g.kind.as_str().to_string(),
        score: g.score,
        reason: g.reason.clone(),
        members: g.members.iter().map(member_dto).collect(),
        keep_index: 0,
        keep_reason: g.keep_reason.clone(),
        keep_all: g.keep_all,
    }
}

fn plan_dto(p: &Plan) -> PlanDto {
    let ops: Vec<PlanOpDto> = p
        .ops
        .iter()
        .map(|o| PlanOpDto {
            id: o.file_row_id,
            path: o.path.clone(),
            size: o.pre_size,
            group_id: to_hex(&o.group_hash),
            status: match o.status {
                OpStatus::Planned => "planned".into(),
                OpStatus::Blocked(_) => "blocked".into(),
            },
            block_reason: match &o.status {
                OpStatus::Blocked(r) => Some(r.code().to_string()),
                OpStatus::Planned => None,
            },
        })
        .collect();
    let planned = ops.iter().filter(|o| o.status == "planned").count() as u64;
    PlanDto {
        planned_count: planned,
        blocked_count: ops.len() as u64 - planned,
        reclaimable_bytes: p.reclaimable_bytes(),
        ops,
    }
}

// ---------------------------------------------------------------- service

pub struct Service {
    pub(crate) db: PathBuf,
    pub(crate) recycler: Arc<dyn Recycler + Send + Sync>,
    /// The last rename preview (request key, plan digest), so apply can refuse a changed plan.
    pub(crate) rename_preview: std::sync::Mutex<Option<(String, String)>>,
    /// Content vectors reused between suggestion pages, reports and clusters.
    pub(crate) embed_cache: crate::service_classify::EmbedCache,
}

impl Service {
    pub fn new(db: PathBuf, recycler: Arc<dyn Recycler + Send + Sync>) -> Self {
        Service {
            db,
            recycler,
            rename_preview: std::sync::Mutex::new(None),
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
        if roots.iter().any(|r| !r.is_dir()) {
            return Err(ErrorDto::new(
                "root_not_found",
                "Một thư mục cần quét không tồn tại hoặc không truy cập được.",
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
        let opts = ScanOptions {
            excludes: excludes.to_vec(),
        };
        let mut last = Progress::default();
        let s = scan_roots(&mut store, roots, &opts, ctl, &mut |p| {
            last = *p;
            progress(&ProgressDto {
                phase: "scanning".into(),
                files_seen: p.files_seen,
                files_hashed: 0,
                errors: p.errors,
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
        };
        if s.status == RunStatus::Cancelled {
            progress(&ProgressDto {
                phase: "cancelled".into(),
                files_seen: last.files_seen,
                files_hashed: 0,
                errors: last.errors,
            });
            return Ok(res);
        }
        progress(&ProgressDto {
            phase: "hashing".into(),
            files_seen: s.files_seen,
            files_hashed: 0,
            errors: s.errors,
        });
        let h = hash_pending(&mut store, ctl, &mut |p| {
            progress(&ProgressDto {
                phase: "hashing".into(),
                files_seen: s.files_seen,
                files_hashed: p.files_hashed,
                errors: s.errors + p.errors,
            });
        })
        .map_err(scan_err)?;
        res.head_tail_hashed = h.head_tail_hashed;
        res.full_hashed = h.full_hashed;
        res.errors += h.errors;
        if !ctl.is_cancelled() {
            let hashed = h.head_tail_hashed + h.full_hashed;
            let m = extract_pending(&mut store, ctl, NameOrder::default(), &mut |n| {
                progress(&ProgressDto {
                    phase: "reading".into(),
                    files_seen: s.files_seen,
                    files_hashed: hashed.max(n),
                    errors: res.errors,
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
        });
        Ok(res)
    }

    /// Duplicate groups, most reclaimable space first (ties by id for a stable order).
    pub fn groups(&self) -> Result<Vec<GroupDto>, ErrorDto> {
        let store = self.store()?;
        let rules = Settings::load(&store).map_err(store_err)?.keep_rules();
        let mut gs: Vec<GroupDto> = exact_groups_with(&store, &rules)
            .map_err(store_err)?
            .iter()
            .map(group_dto)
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
        let r = similar_groups(&store, &settings.params(), &settings.keep_rules(), &dismissed).map_err(store_err)?;
        let mut groups: Vec<SimilarGroupDto> = r.groups.iter().map(similar_dto).collect();
        groups.sort_by(|a, b| b.members.len().cmp(&a.members.len()).then_with(|| a.id.cmp(&b.id)));
        Ok(SimilarReportDto {
            groups,
            comparisons: r.stats.comparisons,
            skipped_blocks: r.stats.skipped_blocks,
            skipped_files: r.stats.skipped_files,
        })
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

    pub fn settings(&self) -> Result<SettingsDto, ErrorDto> {
        Settings::load(&self.store()?).map_err(store_err)
    }

    pub fn save_settings(&self, s: &SettingsDto) -> Result<SettingsDto, ErrorDto> {
        s.validate().map_err(|m| ErrorDto::new("bad_settings", &m))?;
        let mut clean = s.clone();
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
        planner::plan(&groups, &selections, &caps).map_err(plan_err)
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
        Ok(ApplyResultDto {
            batch_id: s.batch_id,
            done: s.done,
            skipped: s.skipped,
            failed: s.failed,
            blocked: s.blocked,
            cancelled: s.cancelled,
        })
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
            let mut cs = conn
                .prepare("SELECT state, COUNT(*) FROM ops WHERE batch_id = ?1 GROUP BY state")
                .map_err(sqlite_err)?;
            let counts: BTreeMap<String, u64> = cs
                .query_map([id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)? as u64)))
                .map_err(sqlite_err)?
                .collect::<Result<_, _>>()
                .map_err(sqlite_err)?;
            let kind: String = conn
                .query_row(
                    "SELECT COALESCE(MIN(kind), 'delete') FROM ops WHERE batch_id = ?1",
                    [id],
                    |r| r.get(0),
                )
                .map_err(sqlite_err)?;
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
