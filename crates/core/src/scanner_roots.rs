//! Scan roots: canonical spelling, merging of overlapping folders, the `roots` table (rows,
//! online flag) and the clean-up of roots an older version stored twice.

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};

use rusqlite::Connection;

/// The one letter-case rule for paths in this module: Unicode lower-casing, applied in Rust to both
/// sides of every comparison (SQLite's `COLLATE NOCASE` only folds ASCII, so it is never used).
pub fn fold_case(s: &str) -> String {
    s.to_lowercase()
}

/// True when `path` is one of `prefixes` or lies below one (directory boundary, ignoring letter
/// case as Windows does).
pub(crate) fn under_any(path: &str, prefixes: &[String]) -> bool {
    let path = fold_case(path);
    prefixes.iter().any(|p| {
        let p = fold_case(p);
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
            let same = fold_case(&strs[i]) == fold_case(other);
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
#[doc(hidden)]
pub fn upsert_root(conn: &Connection, root: &Path, volume: Option<&str>) -> rusqlite::Result<(i64, PathBuf)> {
    let text = root.to_string_lossy();
    let known = find_root(conn, &text)?;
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

/// The first stored root with the same path as `path` under [`fold_case`].
fn find_root(conn: &Connection, path: &str) -> rusqlite::Result<Option<(i64, String)>> {
    let key = fold_case(path);
    let mut st = conn.prepare("SELECT id, path FROM roots ORDER BY id")?;
    let rows = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
    for row in rows {
        let (id, p) = row?;
        if fold_case(&p) == key {
            return Ok(Some((id, p)));
        }
    }
    Ok(None)
}

/// Records that these (already known) roots could not be reached; their rows stay as they are.
pub fn mark_offline(conn: &Connection, roots: &[PathBuf]) -> rusqlite::Result<()> {
    for r in roots {
        if let Some((id, _)) = find_root(conn, &r.to_string_lossy())? {
            conn.execute("UPDATE roots SET online = 0 WHERE id = ?1", [id])?;
        }
    }
    Ok(())
}

/// True when the row has something the user made or wrote: a topic or non-empty notes.
fn has_user_data(conn: &Connection, id: i64) -> rusqlite::Result<bool> {
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM assignments WHERE file_id = ?1)
             OR EXISTS(SELECT 1 FROM book_meta WHERE file_id = ?1 AND notes <> '')",
        [id],
        |r| r.get(0),
    )
}

/// A row the scan did not see, outside the extension filter, with user data and a file still on
/// disk: it is hidden (`filtered`) instead of deleted, so the topic and notes survive and come
/// back when the extension is enabled again.
fn keep_filtered(conn: &Connection, id: i64, path: &str, ext: &str, extensions: &[String]) -> rusqlite::Result<bool> {
    Ok(!extensions.is_empty()
        && !extensions.iter().any(|e| e == ext)
        && has_user_data(conn, id)?
        // only a file that is really gone (NotFound) may be dropped; a flaky read keeps the row
        && !matches!(
            std::fs::symlink_metadata(crate::scanner::long_path(Path::new(path))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound
        ))
}

/// After a completed scan of `root_id`: rows it did not see are gone from disk or outside the
/// extension filter. They are deleted, except rows under a `protected` (unreadable) path and rows
/// outside the filter that carry user data (those become `filtered`).
pub(crate) fn purge_unseen(
    conn: &Connection,
    run_id: i64,
    root_id: i64,
    protected: &[String],
    extensions: &[String],
) -> rusqlite::Result<()> {
    if protected.is_empty() && extensions.is_empty() {
        conn.execute(
            "DELETE FROM files WHERE last_seen_run != ?1 AND root_id = ?2",
            rusqlite::params![run_id, root_id],
        )?;
        return Ok(());
    }
    let stale: Vec<(i64, String, String)> = {
        let mut st = conn.prepare("SELECT id, path, ext FROM files WHERE last_seen_run != ?1 AND root_id = ?2")?;
        st.query_map(rusqlite::params![run_id, root_id], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?))
        })?
        .collect::<rusqlite::Result<_>>()?
    };
    for (id, path, ext) in stale {
        if under_any(&path, protected) {
            continue;
        }
        if keep_filtered(conn, id, &path, &ext, extensions)? {
            conn.execute(
                "UPDATE files SET status = 'filtered', error_reason = NULL WHERE id = ?1",
                [id],
            )?;
        } else {
            conn.execute("DELETE FROM files WHERE id = ?1", [id])?;
        }
    }
    Ok(())
}

/// After a completed scan: roots stored by an older version that are the same as, or inside, a
/// root just scanned are folded into it. Their rows (and cascading data) would be second copies
/// of files the scan has just recorded under the surviving root; user data (topic assignment,
/// book metadata) moves to the surviving row of the same path first. Decided row by row: a row
/// under a `protected` (unreadable) path stays where it is, and an old root is dropped only when
/// no row is left on it.
#[doc(hidden)]
pub fn absorb_old_roots(
    conn: &Connection,
    scanned: &[(i64, String)],
    protected: &[String],
    extensions: &[String],
) -> rusqlite::Result<()> {
    let ids: Vec<i64> = scanned.iter().map(|(id, _)| *id).collect();
    let prefixes: Vec<String> = scanned.iter().map(|(_, p)| p.clone()).collect();
    let old: Vec<(i64, String)> = {
        let mut st = conn.prepare("SELECT id, path FROM roots")?;
        st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?
    };
    let id_list = ids.iter().map(i64::to_string).collect::<Vec<_>>().join(",");
    let mut surviving: Option<HashMap<String, i64>> = None;
    for (old_id, path) in old {
        let old_inside = under_any(&path, &prefixes);
        // Also clean an older parent root when only a child root is scanned now: rows of the
        // parent under the scanned child would otherwise be second copies of the same files.
        let has_scanned_child = prefixes.iter().any(|p| under_any(p, std::slice::from_ref(&path)));
        if ids.contains(&old_id) || (!old_inside && !has_scanned_child) {
            continue;
        }
        let by_path = match &mut surviving {
            Some(m) => m,
            None => {
                let mut st = conn.prepare(&format!("SELECT id, path FROM files WHERE root_id IN ({id_list})"))?;
                let m = st
                    .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?
                    .map(|r| r.map(|(id, p)| (fold_case(&p), id)))
                    .collect::<rusqlite::Result<HashMap<_, _>>>()?;
                surviving.insert(m)
            }
        };
        let rows: Vec<(i64, String, String)> = {
            let mut st = conn.prepare("SELECT id, path, ext FROM files WHERE root_id = ?1")?;
            st.query_map([old_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
                .collect::<rusqlite::Result<_>>()?
        };
        for (from, row_path, ext) in rows {
            if (!old_inside && !under_any(&row_path, &prefixes)) || under_any(&row_path, protected) {
                continue;
            }
            if let Some(&to) = by_path.get(&fold_case(&row_path)) {
                for table in ["assignments", "book_meta"] {
                    conn.execute(
                        &format!("UPDATE OR IGNORE {table} SET file_id = ?2 WHERE file_id = ?1"),
                        [from, to],
                    )?;
                }
                conn.execute("DELETE FROM files WHERE id = ?1", [from])?;
            } else if keep_filtered(conn, from, &row_path, &ext, extensions)? {
                // outside the filter with user data: hide it under the surviving root
                let home = scanned
                    .iter()
                    .find(|(_, p)| under_any(&row_path, std::slice::from_ref(p)));
                if let Some((home_id, _)) = home {
                    conn.execute(
                        "UPDATE files SET root_id = ?2, status = 'filtered', error_reason = NULL WHERE id = ?1",
                        [from, *home_id],
                    )?;
                }
            } else {
                conn.execute("DELETE FROM files WHERE id = ?1", [from])?;
            }
        }
        let left: i64 = conn.query_row("SELECT COUNT(*) FROM files WHERE root_id = ?1", [old_id], |r| r.get(0))?;
        if left == 0 {
            conn.execute("DELETE FROM roots WHERE id = ?1", [old_id])?;
        }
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
