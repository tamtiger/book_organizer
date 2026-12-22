//! Error mapping and core-to-DTO conversion helpers.
use super::*;
use crate::normalize::{normalize_name, parts_conflict};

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

pub(super) fn scan_err(e: ScanError) -> ErrorDto {
    match e {
        ScanError::Store(s) => store_err(s),
        ScanError::Sqlite(e) => sqlite_err(e),
        ScanError::BadGlob(_) => ErrorDto::new("bad_exclude", "Mẫu loại trừ không hợp lệ."),
        ScanError::Io(_) => ErrorDto::new("scan_failed", "Quét thất bại do lỗi đọc đĩa."),
    }
}

pub(super) fn plan_err(e: PlanError) -> ErrorDto {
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

pub(super) fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub(super) fn from_hex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) || !s.is_ascii() {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}

pub(super) fn group_dto(g: &Group, rules: &crate::keep::KeepRules) -> GroupDto {
    let contenders: Vec<crate::keep::Contender> = g
        .members
        .iter()
        .map(|m| crate::keep::Contender {
            path: m.path.clone(),
            ext: m.ext.clone(),
            size: m.size,
            mtime: m.mtime,
            ctime: m.ctime,
            meta_score: m.meta_score,
        })
        .collect();
    let details = crate::keep::explain(&contenders, rules);
    let keep_details = g
        .members
        .iter()
        .zip(details)
        .map(|(m, d)| KeepDetailDto {
            member_id: m.file_row_id,
            rank: d.rank,
            factors: d.factors,
            summary: d.summary,
        })
        .collect();
    let parts: Vec<Vec<u32>> = g
        .members
        .iter()
        .map(|m| normalize_name(m.path.rsplit(['\\', '/']).next().unwrap_or(&m.path)).parts)
        .collect();
    let name_warning = parts.iter().any(|a| parts.iter().any(|b| parts_conflict(a, b)));
    GroupDto {
        name_warning,
        id: to_hex(&g.hash),
        size: g.size,
        members: g.members.iter().map(member_dto).collect(),
        keep_index: g.keep,
        keep_reason: g.keep_reason.clone(),
        keep_details,
        reclaimable_by_volume: g.reclaimable_by_volume.clone(),
        reclaimable_bytes: g.reclaimable_by_volume.values().sum(),
    }
}

pub(crate) fn member_dto(m: &crate::dedupe::Member) -> MemberDto {
    MemberDto {
        id: m.file_row_id,
        path: m.path.clone(),
        size: m.size,
        mtime_secs: m.mtime.div_euclid(1_000_000_000),
        volume_id: m.volume_id.clone(),
        ext: m.ext.clone(),
    }
}

pub(super) fn similar_dto(g: &SimilarGroup) -> SimilarGroupDto {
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

/// Executor apply summary as the UI result DTO (shared by every apply path).
pub(crate) fn apply_result_dto(s: &ApplySummary) -> ApplyResultDto {
    ApplyResultDto {
        batch_id: s.batch_id,
        done: s.done,
        skipped: s.skipped,
        failed: s.failed,
        blocked: s.blocked,
        cancelled: s.cancelled,
    }
}

pub(super) fn plan_dto(p: &Plan) -> PlanDto {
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
