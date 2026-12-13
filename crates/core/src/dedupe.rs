//! Exact duplicate groups from the funnel hashes. Read-only on the DB.
//!
//! A group needs at least two *physical* files (different volume + file ID) with the same
//! full BLAKE3 hash. Hardlinks of one file, empty files, error, cloud-only and reparse rows
//! never form a group.

use std::collections::BTreeMap;

use crate::bookmeta::META_SCORE_SQL;
use crate::keep::{Contender, KeepRules, rank};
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
    pub ext: String,
    pub ctime: Option<i64>,
    /// Number of fields read from the book itself (see `bookmeta::META_SCORE_SQL`).
    pub meta_score: i64,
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

fn sql() -> String {
    format!(
        "SELECT id, path, size, mtime, volume_id, file_id, flags, hash_full, ext, ctime, COALESCE({META_SCORE_SQL}, 0) FROM files
         WHERE hash_full IS NOT NULL AND status = 'ok' AND (flags & 3) = 0 AND size > 0
         ORDER BY hash_full, path"
    )
}

pub fn exact_groups(store: &Store) -> Result<Vec<Group>> {
    exact_groups_with(store, &KeepRules::default())
}

pub fn exact_groups_with(store: &Store, rules: &KeepRules) -> Result<Vec<Group>> {
    let mut stmt = store.conn().prepare(&sql())?;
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
                ext: r.get(8)?,
                ctime: r.get(9)?,
                meta_score: r.get(10)?,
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
        let keep_reason = order_members(&mut members, rules);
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

/// Sorts `members` best-to-keep first with the keep rules; returns the deciding reason.
pub fn order_members(members: &mut [Member], rules: &KeepRules) -> String {
    let mut contenders: Vec<Contender> = members
        .iter()
        .map(|m| Contender {
            path: m.path.clone(),
            ext: m.ext.clone(),
            size: m.size,
            mtime: m.mtime,
            ctime: m.ctime,
            meta_score: m.meta_score,
        })
        .collect();
    let reason = rank(&mut contenders, rules);
    // rank() sorts Contenders; map back by path (unique per file row)
    let pos = |p: &str| contenders.iter().position(|c| c.path == p).unwrap_or(usize::MAX);
    members.sort_by_key(|m| pos(&m.path));
    reason
}
