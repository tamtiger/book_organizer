//! Scan roots: canonical spelling, merging of overlapping folders, the `roots` table (rows,
//! online flag) and the clean-up of roots an older version stored twice.

use std::io;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension};

/// True when `path` is one of `prefixes` or lies below one (directory boundary, ignoring letter
/// case as Windows does).
pub(crate) fn under_any(path: &str, prefixes: &[String]) -> bool {
    let path = path.to_lowercase();
    prefixes.iter().any(|p| {
        let p = p.to_lowercase();
        path == p
            || path
                .strip_prefix(&p)
                .is_some_and(|rest| p.ends_with(['\\', '/']) || rest.starts_with(['\\', '/']))
    })
}

/// Absolute form without a trailing separator (a drive root keeps its `\`).
fn canonical(root: &Path) -> io::Result<PathBuf> {
    let abs = std::path::absolute(root)?;
    let s = abs.to_string_lossy();
    let t = s.trim_end_matches(['\\', '/']);
    Ok(if t.ends_with(':') {
        PathBuf::from(format!("{t}\\"))
    } else if t.is_empty() {
        abs
    } else {
        PathBuf::from(t)
    })
}

/// Canonical roots in the caller's order, with duplicates (any spelling or letter case) and roots
/// that lie inside another root removed: one physical file is then reached through one root only.
pub fn normalize_roots(roots: &[PathBuf]) -> io::Result<Vec<PathBuf>> {
    let canon: Vec<PathBuf> = roots.iter().map(|r| canonical(r)).collect::<io::Result<_>>()?;
    let strs: Vec<String> = canon.iter().map(|p| p.to_string_lossy().into_owned()).collect();
    let mut out = Vec::new();
    for (i, p) in canon.iter().enumerate() {
        let covered = strs.iter().enumerate().any(|(j, other)| {
            let same = strs[i].to_lowercase() == other.to_lowercase();
            j != i && under_any(&strs[i], std::slice::from_ref(other)) && (!same || j < i)
        });
        if !covered {
            out.push(p.clone());
        }
    }
    Ok(out)
}

/// Finds the row for `root` (letter case ignored, so a root is never stored twice), or creates it,
/// and marks it online. Returns its id and the spelling kept in the DB: file paths must keep
/// using it, because `(root_id, path)` is compared byte for byte.
pub(crate) fn upsert_root(conn: &Connection, root: &Path, volume: Option<&str>) -> rusqlite::Result<(i64, PathBuf)> {
    let text = root.to_string_lossy();
    let known: Option<(i64, String)> = conn
        .query_row(
            "SELECT id, path FROM roots WHERE path = ?1 COLLATE NOCASE ORDER BY id LIMIT 1",
            [text.as_ref()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    if let Some((id, path)) = known {
        conn.execute(
            "UPDATE roots SET volume_id = ?2, online = 1 WHERE id = ?1",
            rusqlite::params![id, volume],
        )?;
        return Ok((id, PathBuf::from(path)));
    }
    conn.execute(
        "INSERT INTO roots (path, volume_id, online) VALUES (?1, ?2, 1)",
        rusqlite::params![text.as_ref(), volume],
    )?;
    Ok((conn.last_insert_rowid(), root.to_path_buf()))
}

/// Records that these (already known) roots could not be reached; their rows stay as they are.
pub fn mark_offline(conn: &Connection, roots: &[PathBuf]) -> rusqlite::Result<()> {
    for r in roots {
        conn.execute(
            "UPDATE roots SET online = 0 WHERE path = ?1 COLLATE NOCASE",
            [r.to_string_lossy().as_ref()],
        )?;
    }
    Ok(())
}

/// After a completed scan: roots stored by an older version that are the same as, or inside, a
/// root just scanned are folded into it. Their rows (and cascading data) would be second copies
/// of files the scan has just recorded under the surviving root; user data (topic assignment,
/// book metadata) moves to the surviving row of the same path first.
pub(crate) fn absorb_old_roots(
    conn: &Connection,
    scanned: &[(i64, String)],
    protected: &[String],
) -> rusqlite::Result<()> {
    let ids: Vec<i64> = scanned.iter().map(|(id, _)| *id).collect();
    let prefixes: Vec<String> = scanned.iter().map(|(_, p)| p.clone()).collect();
    let old: Vec<(i64, String)> = {
        let mut st = conn.prepare("SELECT id, path FROM roots")?;
        st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?
    };
    let id_list = ids.iter().map(i64::to_string).collect::<Vec<_>>().join(",");
    for (old_id, path) in old {
        if ids.contains(&old_id) || !under_any(&path, &prefixes) || under_any(&path, protected) {
            continue;
        }
        let pairs: Vec<(i64, i64)> = {
            let mut st = conn.prepare(&format!(
                "SELECT o.id, n.id FROM files o JOIN files n
                   ON n.root_id IN ({id_list}) AND n.path = o.path COLLATE NOCASE
                 WHERE o.root_id = ?1"
            ))?;
            st.query_map([old_id], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<rusqlite::Result<_>>()?
        };
        for (from, to) in pairs {
            for table in ["assignments", "book_meta"] {
                conn.execute(
                    &format!("UPDATE OR IGNORE {table} SET file_id = ?2 WHERE file_id = ?1"),
                    [from, to],
                )?;
            }
        }
        conn.execute("DELETE FROM files WHERE root_id = ?1", [old_id])?;
        conn.execute("DELETE FROM roots WHERE id = ?1", [old_id])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefix_match_respects_directory_boundaries_and_case() {
        let p = vec![r"D:\Lib\Sub".to_string()];
        assert!(under_any(r"D:\lib\sub", &p));
        assert!(under_any(r"d:\LIB\SUB\x\a.pdf", &p));
        assert!(!under_any(r"D:\Lib\Subway\a.pdf", &p));
        assert!(!under_any(r"D:\Lib\a.pdf", &p));
        let root = vec![r"D:\".to_string()];
        assert!(under_any(r"D:\x\a.pdf", &root));
    }

    fn norm(v: &[&str]) -> Vec<String> {
        let roots: Vec<PathBuf> = v.iter().map(PathBuf::from).collect();
        normalize_roots(&roots)
            .unwrap()
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn spellings_collapse_and_nested_roots_merge() {
        assert_eq!(
            norm(&[r"D:\Lib\x", r"D:\Lib\x\", r"D:\LIB\X", r"D:/Lib/x/"]),
            [r"D:\Lib\x"]
        );
        assert_eq!(
            norm(&[r"D:\Lib\x\sub", r"D:\Lib\x", r"D:\Lib\xy"]),
            [r"D:\Lib\x", r"D:\Lib\xy"]
        );
        assert_eq!(norm(&[r"D:\", r"D:\Lib"]), [r"D:\"]);
        assert_eq!(norm(&[r"D:\Lib\.\a\..\x"]), [r"D:\Lib\x"]);
    }
}
