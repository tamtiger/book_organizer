//! Exact duplicate groups from the funnel hashes. Read-only on the DB.
//!
//! A group needs at least two *physical* files (different volume + file ID) with the same
//! full BLAKE3 hash. Hardlinks of one file, empty files, error, cloud-only and reparse rows
//! never form a group.

use std::collections::BTreeMap;

use crate::store::{Result, Store};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    pub file_row_id: i64,
    pub path: String,
    pub size: i64,
    pub mtime: i64,
    pub volume_id: Option<String>,
    pub file_id: Option<String>,
    pub flags: u32,
}

impl Member {
    /// One key per physical file: hardlinks share it.
    pub fn identity(&self) -> String {
        match (&self.volume_id, &self.file_id) {
            (Some(v), Some(f)) => format!("{v}:{f}"),
            _ => format!("row{}", self.file_row_id),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub hash: Vec<u8>,
    pub size: i64,
    /// Ordered by keep preference: `members[keep]` (always 0) is the suggested copy to keep.
    pub members: Vec<Member>,
    pub keep: usize,
    pub keep_reason: String,
    /// Bytes freed per volume if everything but the kept physical file is removed.
    pub reclaimable_by_volume: BTreeMap<String, u64>,
}

const SQL: &str = "SELECT id, path, size, mtime, volume_id, file_id, flags, hash_full FROM files
    WHERE hash_full IS NOT NULL AND status = 'ok' AND (flags & 3) = 0 AND size > 0
    ORDER BY hash_full, path";

pub fn exact_groups(store: &Store) -> Result<Vec<Group>> {
    let mut stmt = store.conn().prepare(SQL)?;
    let rows = stmt.query_map([], |r| {
        Ok((
            Member {
                file_row_id: r.get(0)?,
                path: r.get(1)?,
                size: r.get(2)?,
                mtime: r.get(3)?,
                volume_id: r.get(4)?,
                file_id: r.get(5)?,
                flags: r.get(6)?,
            },
            r.get::<_, Vec<u8>>(7)?,
        ))
    })?;
    let mut by_hash: BTreeMap<Vec<u8>, Vec<Member>> = BTreeMap::new();
    for row in rows {
        let (m, h) = row?;
        by_hash.entry(h).or_default().push(m);
    }
    let mut groups = Vec::new();
    for (hash, mut members) in by_hash {
        let mut idents: Vec<String> = members.iter().map(Member::identity).collect();
        idents.sort();
        idents.dedup();
        if idents.len() < 2 {
            continue;
        }
        members.sort_by(|a, b| (a.mtime, a.path.len(), &a.path).cmp(&(b.mtime, b.path.len(), &b.path)));
        let keep_reason = keep_reason(&members);
        let keeper = members[0].identity();
        let mut seen = vec![keeper];
        let mut reclaimable_by_volume = BTreeMap::new();
        for m in &members {
            let id = m.identity();
            if seen.contains(&id) {
                continue;
            }
            seen.push(id);
            let vol = m.volume_id.clone().unwrap_or_else(|| "?".to_string());
            *reclaimable_by_volume.entry(vol).or_insert(0u64) += m.size as u64;
        }
        groups.push(Group {
            hash,
            size: members[0].size,
            members,
            keep: 0,
            keep_reason,
            reclaimable_by_volume,
        });
    }
    Ok(groups)
}

fn keep_reason(sorted: &[Member]) -> String {
    let (a, b) = (&sorted[0], &sorted[1]);
    if a.mtime != b.mtime {
        "giữ bản có ngày sửa cũ nhất".to_string()
    } else if a.path.len() != b.path.len() {
        "cùng ngày sửa: giữ bản có đường dẫn ngắn nhất".to_string()
    } else {
        "cùng ngày sửa và độ dài đường dẫn: giữ bản đứng đầu theo thứ tự chữ cái".to_string()
    }
}
