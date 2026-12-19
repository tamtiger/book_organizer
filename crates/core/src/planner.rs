//! Pure planner: turns the user's per-group choices into a list of delete operations.
//!
//! No I/O, no clock, no randomness: the same input always gives the same plan. Safety rules:
//! never delete every copy of a group, only members of the chosen group, and block anything
//! that cannot go to the Recycle Bin (network or unknown volume, too large, cloud-only).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::dedupe::Group;
use crate::scanner::{FLAG_CLOUD_ONLY, FLAG_REPARSE};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VolumeCaps {
    pub recycle_ok: bool,
    /// Largest file the Recycle Bin of this volume can take; `None` = unknown/unlimited.
    pub max_bin_bytes: Option<u64>,
}

/// The files to delete in one group, by `Member::file_row_id`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection {
    pub group_hash: Vec<u8>,
    pub delete: Vec<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockReason {
    NoRecycleBin,
    TooLargeForBin,
    CloudOnly,
    /// The folder was unreachable at the last scan (unplugged drive).
    RootOffline,
}

impl BlockReason {
    pub fn code(self) -> &'static str {
        match self {
            BlockReason::NoRecycleBin => "no_recycle_bin",
            BlockReason::TooLargeForBin => "too_large_for_bin",
            BlockReason::CloudOnly => "cloud_only",
            BlockReason::RootOffline => "root_offline",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpStatus {
    Planned,
    Blocked(BlockReason),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedOp {
    pub file_row_id: i64,
    pub path: String,
    pub group_hash: Vec<u8>,
    pub volume_id: Option<String>,
    pub pre_size: i64,
    pub pre_mtime: i64,
    pub status: OpStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Plan {
    pub ops: Vec<PlannedOp>,
}

impl Plan {
    /// Operations the executor may run (never the blocked ones).
    pub fn executable(&self) -> impl Iterator<Item = &PlannedOp> {
        self.ops.iter().filter(|o| o.status == OpStatus::Planned)
    }

    pub fn reclaimable_bytes(&self) -> u64 {
        self.executable().map(|o| o.pre_size as u64).sum()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError {
    UnknownGroup { group_hash: Vec<u8> },
    NotInGroup { group_hash: Vec<u8>, file_row_id: i64 },
    WouldDeleteAllCopies { group_hash: Vec<u8> },
}

impl fmt::Display for PlanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PlanError::UnknownGroup { .. } => write!(f, "nhóm được chọn không tồn tại"),
            PlanError::NotInGroup { file_row_id, .. } => write!(f, "file {file_row_id} không thuộc nhóm đã chọn"),
            PlanError::WouldDeleteAllCopies { .. } => write!(f, "không được xóa mọi bản của một nhóm"),
        }
    }
}

impl std::error::Error for PlanError {}

pub fn plan(
    groups: &[Group],
    selections: &[Selection],
    caps: &BTreeMap<String, VolumeCaps>,
) -> Result<Plan, PlanError> {
    let mut chosen: BTreeMap<&[u8], BTreeSet<i64>> = BTreeMap::new();
    for s in selections {
        let set = chosen.entry(&s.group_hash).or_default();
        set.extend(s.delete.iter().copied());
    }
    for hash in chosen.keys() {
        if !groups.iter().any(|g| g.hash == *hash) {
            return Err(PlanError::UnknownGroup {
                group_hash: hash.to_vec(),
            });
        }
    }
    let mut ops = Vec::new();
    for g in groups {
        let Some(ids) = chosen.get(g.hash.as_slice()) else {
            continue;
        };
        if let Some(&bad) = ids.iter().find(|id| !g.members.iter().any(|m| m.file_row_id == **id)) {
            return Err(PlanError::NotInGroup {
                group_hash: g.hash.clone(),
                file_row_id: bad,
            });
        }
        if g.members.iter().all(|m| ids.contains(&m.file_row_id)) {
            return Err(PlanError::WouldDeleteAllCopies {
                group_hash: g.hash.clone(),
            });
        }
        for m in g.members.iter().filter(|m| ids.contains(&m.file_row_id)) {
            let status = block_reason(m.flags, m.size, m.volume_id.as_deref(), caps)
                .map_or(OpStatus::Planned, OpStatus::Blocked);
            ops.push(PlannedOp {
                file_row_id: m.file_row_id,
                path: m.path.clone(),
                group_hash: g.hash.clone(),
                volume_id: m.volume_id.clone(),
                pre_size: m.size,
                pre_mtime: m.mtime,
                status,
            });
        }
    }
    Ok(Plan { ops })
}

fn block_reason(
    flags: u32,
    size: i64,
    volume: Option<&str>,
    caps: &BTreeMap<String, VolumeCaps>,
) -> Option<BlockReason> {
    if flags & (FLAG_CLOUD_ONLY | FLAG_REPARSE) != 0 {
        return Some(BlockReason::CloudOnly);
    }
    // An unknown volume is never assumed safe.
    let Some(cap) = volume.and_then(|v| caps.get(v)) else {
        return Some(BlockReason::NoRecycleBin);
    };
    if !cap.recycle_ok {
        return Some(BlockReason::NoRecycleBin);
    }
    match cap.max_bin_bytes {
        Some(max) if size as u64 > max => Some(BlockReason::TooLargeForBin),
        _ => None,
    }
}
