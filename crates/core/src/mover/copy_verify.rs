use super::*;

pub(super) fn wide(p: &Path) -> Vec<u16> {
    long_path(p)
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

/// Atomic rename that fails instead of replacing an existing destination.
pub(super) fn rename_no_replace(from: &Path, to: &Path) -> io::Result<()> {
    let (f, t) = (wide(from), wide(to));
    // SAFETY: both buffers are NUL-terminated UTF-16 that outlive the call.
    if unsafe { MoveFileExW(f.as_ptr(), t.as_ptr(), 0) } == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

pub(super) fn same_file(a: &Path, b: &Path) -> bool {
    match (file_identity(a), file_identity(b)) {
        (Ok(x), Ok(y)) => x.volume == y.volume && x.index == y.index,
        _ => false,
    }
}

/// The temp file of one operation: named after the op id, so recovery removes exactly ours.
pub(super) fn temp_path(to: &str, tag: &str) -> PathBuf {
    PathBuf::from(format!("{to}.bo-{tag}{TEMP_SUFFIX}"))
}

/// Moves `from` to `to`. `Err` carries a short reason code; on any error the source is intact and
/// no partial destination is left behind.
pub(super) fn move_file(
    from: &str,
    to: &str,
    force_copy: bool,
    rec: &dyn Recycler,
    tag: &str,
) -> std::result::Result<(), &'static str> {
    let (src, dst) = (Path::new(from), Path::new(to));
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(long_path(parent)).map_err(|_| "mkdir_failed")?;
    }
    // A pure change of letter case of the very same path; hardlinks/symlinks are not that.
    let case_only = key(from) == key(to) && exists(to) && same_file(src, dst);
    if exists(to) && !case_only {
        return Err("dest_exists");
    }
    let cross = !case_only
        && (force_copy
            || dest_volume(to)
                .zip(file_identity(src).ok())
                .is_none_or(|(v, s)| v != s.volume));
    if !cross {
        let r = if case_only {
            fs::rename(long_path(src), long_path(dst))
        } else {
            rename_no_replace(src, dst)
        };
        return r.map_err(|e| match e.raw_os_error() {
            Some(80) | Some(183) => "dest_exists",
            Some(5) | Some(32) | Some(33) => "in_use",
            _ => "rename_failed",
        });
    }
    copy_verify_recycle(src, dst, to, rec, tag)
}

#[allow(clippy::permissions_set_readonly_false)] // Windows-only: this is the read-only attribute
pub(super) fn copy_verify_recycle(
    src: &Path,
    dst: &Path,
    to: &str,
    rec: &dyn Recycler,
    tag: &str,
) -> std::result::Result<(), &'static str> {
    let tmp = temp_path(to, tag);
    let cleanup = |e: &'static str| {
        let _ = fs::remove_file(long_path(&tmp));
        e
    };
    let _ = fs::remove_file(long_path(&tmp)); // stale temp of this very operation: ours by name
    fs::copy(long_path(src), long_path(&tmp)).map_err(|e| {
        cleanup(if e.raw_os_error() == Some(112) {
            "disk_full"
        } else {
            "copy_failed"
        })
    })?;
    // `copy` keeps the read-only attribute; lift it while we finish the copy, restore it after.
    let readonly = fs::metadata(long_path(&tmp))
        .map(|m| m.permissions().readonly())
        .unwrap_or(false);
    if readonly {
        let mut perm = fs::metadata(long_path(&tmp))
            .map_err(|_| cleanup("copy_failed"))?
            .permissions();
        perm.set_readonly(false);
        fs::set_permissions(long_path(&tmp), perm).map_err(|_| cleanup("copy_failed"))?;
    }
    fs::OpenOptions::new()
        .write(true)
        .open(long_path(&tmp))
        .and_then(|f| f.sync_all())
        .map_err(|_| cleanup("copy_failed"))?;
    let (a, b) = (hasher::full(src), hasher::full(&tmp));
    match (a, b) {
        (Ok(x), Ok(y)) if x == y => {}
        (Ok(_), Ok(_)) => return Err(cleanup("verify_failed")),
        _ => return Err(cleanup("verify_failed")),
    }
    if let Ok(m) = fs::metadata(long_path(src)).and_then(|m| m.modified()) {
        fs::File::options()
            .write(true)
            .open(long_path(&tmp))
            .and_then(|f| f.set_modified(m))
            .map_err(|_| cleanup("copy_failed"))?;
    }
    if readonly {
        let mut perm = fs::metadata(long_path(&tmp))
            .map_err(|_| cleanup("copy_failed"))?
            .permissions();
        perm.set_readonly(true);
        fs::set_permissions(long_path(&tmp), perm).map_err(|_| cleanup("copy_failed"))?;
    }
    rename_no_replace(&tmp, dst).map_err(|e| {
        cleanup(if matches!(e.raw_os_error(), Some(80) | Some(183)) {
            "dest_exists"
        } else {
            "rename_failed"
        })
    })?;
    // The copy is verified and in place; only now does the source go to the Recycle Bin.
    rec.recycle(src).map_err(|_| "source_not_removed")?;
    Ok(())
}

// ------------------------------------------------------------------ database bookkeeping

/// Points every `files` row of the moved file (one per overlapping root) at its new location;
/// keeps hashes, metadata and assignments, which hang off the row id. Idempotent.
pub(super) fn relocate(store: &Store, from: &str, to: &str, dest_root: Option<&Path>) -> Result<()> {
    let conn = store.conn();
    let ids: Vec<(i64, i64)> = {
        let mut st = conn.prepare("SELECT id, root_id FROM files WHERE path = ?1")?;
        let rows = st.query_map([from], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect::<std::result::Result<_, _>>()?
    };
    if ids.is_empty() {
        return Ok(());
    }
    let Ok(meta) = fs::metadata(long_path(Path::new(to))) else {
        return Ok(());
    };
    let ident = file_identity(Path::new(to)).ok();
    let (vol, fid) = ident.as_ref().map(|i| hex_id(i.volume, i.index)).unzip();
    let tl = to.to_lowercase();
    let covering: Vec<(i64, usize)> = {
        let mut st = conn.prepare("SELECT id, path FROM roots")?;
        let rows = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
        rows.collect::<std::result::Result<Vec<_>, _>>()?
            .into_iter()
            .filter(|(_, p)| {
                let pl = normalize_dir(p).to_lowercase();
                tl.starts_with(&pl) && tl[pl.len()..].starts_with('\\')
            })
            .map(|(i, p)| (i, p.len()))
            .collect()
    };
    let registered = match (covering.is_empty(), dest_root) {
        (true, Some(d)) => Some(conn.query_row(
            "INSERT INTO roots (path, volume_id) VALUES (?1, ?2)
             ON CONFLICT(path) DO UPDATE SET volume_id = excluded.volume_id RETURNING id",
            rusqlite::params![normalize_dir(&plain_path(&d.to_string_lossy())), vol],
            |r| r.get::<_, i64>(0),
        )?),
        _ => None,
    };
    let name = Path::new(to)
        .file_name()
        .map(|n| n.to_string_lossy().nfc().collect::<String>())
        .unwrap_or_default();
    let ext = Path::new(to)
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    for (id, own_root) in ids {
        // Keep the row's own root when it still covers the new place; otherwise the closest one.
        let root_id = if covering.iter().any(|(r, _)| *r == own_root) {
            own_root
        } else if let Some((r, _)) = covering.iter().max_by_key(|(_, l)| *l) {
            *r
        } else {
            registered.unwrap_or(own_root)
        };
        // A leftover row for the destination path (a file that used to be there) must not collide:
        // the destination did not exist before this move, so such a row is stale.
        conn.execute(
            "DELETE FROM files WHERE path = ?1 AND id != ?2 AND root_id = ?3",
            rusqlite::params![to, id, root_id],
        )?;
        conn.execute(
            "UPDATE files SET path = ?1, name_nfc = ?2, ext = ?3, root_id = ?4, size = ?5, mtime = ?6,
                    ctime = ?7, volume_id = COALESCE(?8, volume_id), file_id = COALESCE(?9, file_id) WHERE id = ?10",
            rusqlite::params![
                to,
                name,
                ext,
                root_id,
                meta.len() as i64,
                mtime_nanos(&meta),
                ctime_nanos(&meta),
                vol,
                fid,
                id
            ],
        )?;
    }
    Ok(())
}

/// Marks an op `done` and moves its database row in one transaction, so a crash in between leaves
/// the op `in_progress` (which `recover_moves` settles) instead of `done` with a stale row.
pub(super) fn finish_op(
    store: &Store,
    op_id: i64,
    state: &str,
    reason: Option<&str>,
    from: &str,
    to: &str,
    root: Option<&Path>,
) -> Result<()> {
    let tx = store.conn().unchecked_transaction()?;
    set_state(store, op_id, state, reason)?;
    relocate(store, from, to, root)?;
    tx.commit()?;
    Ok(())
}
