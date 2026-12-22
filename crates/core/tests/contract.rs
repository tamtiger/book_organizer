//! The JSON shape the UI depends on. If a sample here changes, `ui/src/types.ts` and its test
//! fixtures must change with it.

use std::collections::BTreeMap;

use bo_core::service::{
    ApplyResultDto, BatchDto, ErrorDto, GroupDto, HistoryDto, KeepDetailDto, MemberDto, PlanDto, PlanOpDto,
    ProgressDto, ScanResultDto, SelectionDto, UndoResultDto,
};
use serde_json::json;

fn to_value<T: serde::Serialize>(v: &T) -> serde_json::Value {
    serde_json::to_value(v).unwrap()
}

#[test]
fn group_dto_uses_camel_case_and_hex_id() {
    let g = GroupDto {
        name_warning: false,
        id: "ab".repeat(32),
        size: 70000,
        members: vec![MemberDto {
            id: 7,
            path: "C:\\books\\a.pdf".into(),
            size: 70000,
            mtime_secs: 1600000000,
            volume_id: Some("1A2B3C4D".into()),
            ext: "pdf".into(),
        }],
        keep_index: 0,
        keep_reason: "giữ bản có ngày sửa cũ nhất".into(),
        keep_details: vec![KeepDetailDto {
            member_id: 7,
            rank: 0,
            factors: vec!["Tên file đầy đủ thông tin".into()],
            summary: "Được đề xuất giữ".into(),
        }],
        reclaimable_by_volume: BTreeMap::from([("1A2B3C4D".to_string(), 140000u64)]),
        reclaimable_bytes: 140000,
    };
    assert_eq!(
        to_value(&g),
        json!({
            "id": "ab".repeat(32),
            "size": 70000,
            "members": [{"id": 7, "path": "C:\\books\\a.pdf", "size": 70000, "mtimeSecs": 1600000000i64, "volumeId": "1A2B3C4D", "ext": "pdf"}],
            "keepIndex": 0,
            "nameWarning": false,
            "keepReason": "giữ bản có ngày sửa cũ nhất",
            "nameWarning": false,
            "keepDetails": [{"memberId": 7, "rank": 0, "factors": ["Tên file đầy đủ thông tin"], "summary": "Được đề xuất giữ"}],
            "reclaimableByVolume": {"1A2B3C4D": 140000},
            "reclaimableBytes": 140000
        })
    );
}

#[test]
fn plan_and_result_dtos_have_stable_fields() {
    let plan = PlanDto {
        ops: vec![
            PlanOpDto {
                id: 7,
                path: "C:\\a".into(),
                size: 5,
                group_id: "g".into(),
                status: "planned".into(),
                block_reason: None,
            },
            PlanOpDto {
                id: 8,
                path: "N:\\b".into(),
                size: 6,
                group_id: "g".into(),
                status: "blocked".into(),
                block_reason: Some("no_recycle_bin".into()),
            },
        ],
        planned_count: 1,
        blocked_count: 1,
        reclaimable_bytes: 5,
    };
    assert_eq!(
        to_value(&plan),
        json!({
            "ops": [
                {"id": 7, "path": "C:\\a", "size": 5, "groupId": "g", "status": "planned", "blockReason": null},
                {"id": 8, "path": "N:\\b", "size": 6, "groupId": "g", "status": "blocked", "blockReason": "no_recycle_bin"}
            ],
            "plannedCount": 1, "blockedCount": 1, "reclaimableBytes": 5
        })
    );
    assert_eq!(
        to_value(&ApplyResultDto {
            batch_id: 3,
            done: 2,
            skipped: 1,
            failed: 0,
            blocked: 1,
            cancelled: false
        }),
        json!({"batchId": 3, "done": 2, "skipped": 1, "failed": 0, "blocked": 1, "cancelled": false})
    );
    assert_eq!(
        to_value(&UndoResultDto {
            batch_id: 3,
            restored: 2,
            skipped: 1
        }),
        json!({"batchId": 3, "restored": 2, "skipped": 1})
    );
}

#[test]
fn progress_scan_result_and_history_dtos() {
    assert_eq!(
        to_value(&ProgressDto {
            phase: "scanning".into(),
            files_seen: 10,
            files_hashed: 4,
            errors: 1,
            done: 2,
            total: 8
        }),
        json!({"phase": "scanning", "filesSeen": 10, "filesHashed": 4, "errors": 1, "done": 2, "total": 8})
    );
    assert_eq!(
        to_value(&ScanResultDto {
            status: "completed".into(),
            files_seen: 10,
            errors: 0,
            reparse: 1,
            cloud_only: 2,
            head_tail_hashed: 3,
            full_hashed: 4,
            metadata_read: 5,
            scan_pdfs: 6,
            offline_roots: vec!["E:\\Sach".into()],
            skipped_project_dirs: 7,
        }),
        json!({"status": "completed", "filesSeen": 10, "errors": 0, "reparse": 1, "cloudOnly": 2, "headTailHashed": 3, "fullHashed": 4, "metadataRead": 5, "scanPdfs": 6, "offlineRoots": ["E:\\Sach"], "skippedProjectDirs": 7})
    );
    let h = HistoryDto {
        batches: vec![BatchDto {
            kind: "move".into(),
            id: 1,
            created_at_secs: 1700000000,
            status: "interrupted".into(),
            total: 3,
            counts: BTreeMap::from([("done".to_string(), 2u64), ("pending".to_string(), 1)]),
        }],
    };
    assert_eq!(
        to_value(&h),
        json!({"batches": [{"id": 1, "createdAtSecs": 1700000000i64, "status": "interrupted", "kind": "move", "total": 3, "counts": {"done": 2, "pending": 1}}]})
    );
}

#[test]
fn selection_is_read_from_camel_case_json() {
    let s: SelectionDto = serde_json::from_value(json!({"groupId": "ff", "deleteIds": [2, 3]})).unwrap();
    assert_eq!((s.group_id.as_str(), s.delete_ids.clone()), ("ff", vec![2, 3]));
}

#[test]
fn error_dto_is_code_and_message_without_absolute_paths() {
    let e = ErrorDto::new("root_not_found", "Thư mục cần quét không tồn tại.");
    assert_eq!(
        to_value(&e),
        json!({"code": "root_not_found", "message": "Thư mục cần quét không tồn tại."})
    );
}

#[test]
fn similar_and_settings_dtos_have_stable_fields() {
    use bo_core::service::{SimilarGroupDto, SimilarReportDto};
    let r = SimilarReportDto {
        dismissed: vec![],
        groups: vec![SimilarGroupDto {
            id: "s:abc".into(),
            kind: "format".into(),
            score: 1.0,
            reason: "Cùng tên".into(),
            members: vec![MemberDto {
                id: 1,
                path: "C:\\a.epub".into(),
                size: 5,
                mtime_secs: 9,
                volume_id: None,
                ext: "epub".into(),
            }],
            keep_index: 0,
            keep_reason: "giữ bản có định dạng ưu tiên (EPUB)".into(),
            keep_all: true,
        }],
        comparisons: 12,
        skipped_blocks: 1,
        skipped_files: 400,
    };
    assert_eq!(
        to_value(&r),
        json!({
            "groups": [{
                "id": "s:abc", "kind": "format", "score": 1.0, "reason": "Cùng tên",
                "members": [{"id": 1, "path": "C:\\a.epub", "size": 5, "mtimeSecs": 9, "volumeId": null, "ext": "epub"}],
                "keepIndex": 0, "keepReason": "giữ bản có định dạng ưu tiên (EPUB)", "keepAll": true
            }],
            "comparisons": 12, "skippedBlocks": 1, "skippedFiles": 400, "dismissed": []
        })
    );
    let s = bo_core::settings::Settings::default();
    assert_eq!(
        to_value(&s),
        json!({
            "preferredRoots": [], "formatOrder": ["epub", "pdf", "mobi"],
            "nameThreshold": 0.85, "sizePct": 2.0, "maxBlock": 300,
            "thresholdHigh": 0.8, "thresholdLow": 0.5, "destRoot": "", "watchMinutes": 0,
            "scanExtensions": ["pdf", "epub", "mobi", "azw3", "djvu", "chm"],
            "uncategorizedFolders": [
                "other", "others", "khac", "khác", "chua phan loai", "chưa phân loại",
                "unsorted", "unclassified", "inbox", "download", "downloads", "tai ve", "tải về",
                "new", "moi", "mới", "mix", "tong hop", "tổng hợp", "temp", "tmp", "incoming"
            ],
            "preferScanNames": true,
            "skipProjectFolders": true,
            "projectFolders": []
        })
    );
}
