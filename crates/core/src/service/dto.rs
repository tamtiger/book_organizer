//! Serde DTOs exchanged with the UI shell (camelCase JSON).
use super::*;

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
    /// `scanning`, `hashing`, `comparing`, `reading`, `done` or `cancelled`.
    pub phase: String,
    pub files_seen: u64,
    pub files_hashed: u64,
    pub errors: u64,
    /// Progress of the current phase (`hashing`, `comparing`, `reading`); `total` 0 when unknown.
    pub done: u64,
    pub total: u64,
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
    /// Requested folders that could not be reached and were skipped (their rows are kept).
    pub offline_roots: Vec<String>,
    /// Project folders automatically skipped during the scan walk.
    pub skipped_project_dirs: u64,
}

/// A file the scanner could not open.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanErrorDto {
    pub path: String,
    /// `locked`, `access_denied`, `unreadable` or `vanished`.
    pub reason: String,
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
pub struct KeepDetailDto {
    pub member_id: i64,
    pub rank: usize,
    /// Positive criteria that apply to this copy, e.g. "Thư mục ưu tiên".
    pub factors: Vec<String>,
    /// Short Vietnamese explanation: "Được đề xuất giữ" or why it loses to the kept copy.
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupDto {
    pub id: String,
    pub size: i64,
    pub members: Vec<MemberDto>,
    pub keep_index: usize,
    pub keep_reason: String,
    pub keep_details: Vec<KeepDetailDto>,
    pub reclaimable_by_volume: BTreeMap<String, u64>,
    pub reclaimable_bytes: u64,
    /// The copies are named as different volumes or parts: one may be a wrong download.
    pub name_warning: bool,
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
    /// `delete`, `move` or `rename`.
    pub kind: String,
    pub total: u64,
    pub counts: BTreeMap<String, u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryDto {
    pub batches: Vec<BatchDto>,
}

/// One file of a batch. `to` is empty for a file sent to the Recycle Bin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchFileDto {
    pub from: String,
    pub to: Option<String>,
    pub state: String,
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
    /// Groups the user marked "not a duplicate"; they can be restored.
    pub dismissed: Vec<SimilarGroupDto>,
    pub comparisons: u64,
    pub skipped_blocks: u64,
    pub skipped_files: u64,
}

pub type SettingsDto = Settings;
