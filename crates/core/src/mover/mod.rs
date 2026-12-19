//! Moving files with a write-ahead journal (docs/05, docs/06).
//!
//! Safety rules, in order of importance:
//! 1. Never overwrite: a destination that exists is never replaced (a numbered suffix is chosen
//!    at planning time and the destination is checked again right before the move).
//! 2. Same volume: one atomic rename (`MoveFileExW` without `REPLACE_EXISTING`).
//! 3. Different volumes: copy to `<dest>.bo-<op>.part`, flush, compare the full BLAKE3 hash with the
//!    source, rename into place, and only then send the source to the Recycle Bin.
//! 4. The journal is committed before the first file is touched; each op is `in_progress`
//!    (committed) before its file is touched, so [`recover_moves`] can settle it from the disk.
//! 5. Undo moves files back under the same rules and never overwrites either.

use std::collections::HashSet;
use std::fs;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf};

use rusqlite::OptionalExtension;
use unicode_normalization::UnicodeNormalization;
use windows_sys::Win32::Storage::FileSystem::MoveFileExW;

use crate::control::ScanControl;
use crate::executor::{
    ApplySummary, Recycler, UndoSummary, exists, now_secs, ops_in_state, refresh_batch_status, set_state,
    settle_batch_status,
};
use crate::hasher;
use crate::scanner::{ctime_nanos, file_identity, hex_id, long_path, mtime_nanos, plain_path};
use crate::store::{Result, Store};

/// Longest full path we create. Explorer and many tools still fail beyond this.
pub const MAX_PATH_CHARS: usize = 259;
const MAX_COMPONENT_CHARS: usize = 255;
const TEMP_SUFFIX: &str = ".part";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveRequest {
    pub file_id: i64,
    /// Absolute destination path, including the file name.
    pub to: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveBlock {
    UnknownFile,
    SourceMissing,
    NotRegular,
    BadPath,
    BadName,
    PathTooLong,
    SameLocation,
    Conflict,
    /// The file's folder was unreachable at the last scan.
    RootOffline,
}

impl MoveBlock {
    pub fn code(self) -> &'static str {
        match self {
            MoveBlock::UnknownFile => "unknown_file",
            MoveBlock::SourceMissing => "source_missing",
            MoveBlock::NotRegular => "not_regular",
            MoveBlock::BadPath => "bad_path",
            MoveBlock::BadName => "bad_name",
            MoveBlock::PathTooLong => "path_too_long",
            MoveBlock::SameLocation => "same_location",
            MoveBlock::Conflict => "conflict",
            MoveBlock::RootOffline => "root_offline",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MoveStatus {
    Planned,
    Blocked(MoveBlock),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveOp {
    pub file_id: i64,
    pub from: String,
    /// Final destination (after conflict suffixes); equals the request when untouched.
    pub to: String,
    pub pre_size: i64,
    pub pre_mtime: i64,
    pub status: MoveStatus,
    /// A numbered suffix was added because the name was taken.
    pub renamed: bool,
    pub cross_volume: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MovePlan {
    pub ops: Vec<MoveOp>,
}

impl MovePlan {
    pub fn executable(&self) -> impl Iterator<Item = &MoveOp> {
        self.ops.iter().filter(|o| o.status == MoveStatus::Planned)
    }
}

#[derive(Debug, Clone, Default)]
pub struct MoveOptions {
    /// Always copy + verify instead of renaming (tests exercise the cross-volume path with it).
    pub force_copy: bool,
    /// Let a destination be the source of another op in the batch (renames): ops are ordered and
    /// swaps go through a temporary name.
    pub allow_chain: bool,
    /// Registers files that land outside every known root under this folder.
    pub dest_root: Option<PathBuf>,
}

mod apply;
mod copy_verify;
mod names;
mod plan;
mod undo;

pub use apply::*;
use copy_verify::*;
pub use names::*;
pub use plan::*;
pub use undo::*;
