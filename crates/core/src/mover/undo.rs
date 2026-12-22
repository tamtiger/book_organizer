use super::*;

/// A cross-volume move whose verified copy is in place but whose source could not be recycled is
/// `failed/source_not_removed`: both files exist and the destination copy is untracked. Undoing it
/// sends that copy to the Recycle Bin, and only while the source is still there, unchanged, so the
/// user never loses the last copy. Anything else leaves the op as it was (retryable).
pub(super) fn undo_orphan_copies(
    store: &Store,
    batch_id: i64,
    rec: &dyn Recycler,
    sum: &mut UndoSummary,
) -> Result<()> {
    for op in ops_in_state(store, Some(batch_id), "move", &["failed"])? {
        let tracked: i64 = store.conn().query_row(
            "SELECT COUNT(*) FROM ops WHERE id = ?1 AND reason = 'source_not_removed'",
            [op.id],
            |r| r.get(0),
        )?;
        if tracked == 0 {
            continue;
        }
        let to = op.dest.clone().unwrap_or_default();
        let unchanged = |p: &str| {
            fs::metadata(long_path(Path::new(p)))
                .map(|m| m.is_file() && m.len() as i64 == op.pre_size && mtime_nanos(&m) == op.pre_mtime)
                .unwrap_or(false)
        };
        if !unchanged(&op.path) || !unchanged(&to) || same_file(Path::new(&op.path), Path::new(&to)) {
            sum.skipped += 1;
            continue;
        }
        if rec.recycle(Path::new(&to)).is_ok() && !exists(&to) {
            set_state(store, op.id, "undone", Some("copy_removed"))?;
            sum.restored += 1;
        } else {
            sum.skipped += 1;
        }
    }
    Ok(())
}

/// The name a file really has in its folder (its letter case), if the folder can be listed.
pub(super) fn actual_name(path: &str) -> Option<String> {
    let p = Path::new(path);
    let want = p.file_name()?.to_string_lossy().to_lowercase();
    fs::read_dir(long_path(p.parent()?))
        .ok()?
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .find(|n| n.to_lowercase() == want)
}

/// Moves a batch's files back. Skips (with a reason, retryable) anything whose destination was
/// changed or removed, or whose original path is occupied again.
/// Removes the folders the batch created that are empty now, deepest first. `remove_dir` refuses a
/// folder with anything in it, and a link put in its place is left alone.
fn remove_created_dirs(store: &Store, batch_id: i64) -> Result<()> {
    let mut dirs: Vec<String> = {
        let mut st = store
            .conn()
            .prepare("SELECT path FROM batch_dirs WHERE batch_id = ?1")?;
        let rows = st.query_map([batch_id], |r| r.get(0))?;
        rows.collect::<std::result::Result<_, _>>()?
    };
    dirs.sort_by_key(|d| std::cmp::Reverse(d.len()));
    for dir in dirs {
        let path = long_path(Path::new(&dir));
        let real = fs::symlink_metadata(&path).is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink());
        if real && fs::remove_dir(&path).is_ok() {
            store.conn().execute(
                "DELETE FROM batch_dirs WHERE batch_id = ?1 AND path = ?2",
                rusqlite::params![batch_id, dir],
            )?;
        }
    }
    Ok(())
}

pub fn undo_moves(store: &mut Store, batch_id: i64, rec: &dyn Recycler, opts: &MoveOptions) -> Result<UndoSummary> {
    undo_moves_ctl(store, batch_id, rec, opts, &ScanControl::new())
}

/// Like [`undo_moves`], but stops between files when `ctl` is cancelled (the batch then stays
/// `partially_undone` and can be undone again).
pub fn undo_moves_ctl(
    store: &mut Store,
    batch_id: i64,
    rec: &dyn Recycler,
    opts: &MoveOptions,
    ctl: &ScanControl,
) -> Result<UndoSummary> {
    let before = crate::executor::batch_status(store, batch_id)?;
    let mut sum = UndoSummary::default();
    let mut ops = ops_in_state(store, Some(batch_id), "move", &["done", "undo_skipped"])?;
    ops.reverse(); // last move first, so chains and swaps unwind in the right order
    let mut cancelled = false;
    for op in ops {
        if !ctl.checkpoint() {
            cancelled = true;
            break;
        }
        let to = op.dest.clone().unwrap_or_default();
        let skip = |reason: &str| set_state(store, op.id, "undo_skipped", Some(reason));
        let Ok(m) = fs::metadata(long_path(Path::new(&to))) else {
            skip("missing")?;
            sum.skipped += 1;
            continue;
        };
        if m.len() as i64 != op.pre_size || mtime_nanos(&m) != op.pre_mtime {
            skip("changed")?;
            sum.skipped += 1;
            continue;
        }
        if exists(&op.path) && !same_file(Path::new(&op.path), Path::new(&to)) {
            skip("occupied")?;
            sum.skipped += 1;
            continue;
        }
        // parking a file under a temporary name during a swap is bookkeeping, not an extra file
        let parked = u64::from(!to.contains(".bo-swap-"));
        match move_file(&to, &op.path, opts.force_copy, rec, &format!("u{}", op.id)) {
            Ok(()) => {
                finish_op(store, op.id, "undone", None, &to, &op.path, None)?;
                sum.restored += parked;
            }
            Err("source_not_removed") => {
                // The verified copy is back at the original path; the moved copy could not be
                // recycled and stays beside it (a duplicate the user can resolve).
                finish_op(store, op.id, "undone", Some("copy_left"), &to, &op.path, None)?;
                sum.restored += parked;
            }
            Err(_) => {
                skip("restore_failed")?;
                sum.skipped += 1;
            }
        }
    }
    if cancelled && sum.restored == 0 {
        // Stopped before any file came back: the batch is exactly as it was.
        return Ok(sum);
    }
    if !cancelled {
        undo_orphan_copies(store, batch_id, rec, &mut sum)?;
    }
    remove_created_dirs(store, batch_id)?;
    crate::executor::skip_unrun_ops(store, batch_id, before.as_deref())?;
    let count = |states: &str| -> Result<i64> {
        Ok(store.conn().query_row(
            &format!("SELECT COUNT(*) FROM ops WHERE batch_id = ?1 AND state IN ({states})"),
            [batch_id],
            |r| r.get(0),
        )?)
    };
    // `undone` only when something was really moved back and nothing is left to move back.
    let status = if count("'done','undo_skipped'")? > 0 {
        Some("partially_undone")
    } else if count("'undone'")? > 0 {
        Some("undone")
    } else if matches!(before.as_deref(), Some("interrupted" | "cancelled")) && count("'failed'")? == 0 {
        // Every op was skipped as not run and nothing came back: nothing was ever done.
        Some("nothing_done")
    } else {
        None
    };
    if let Some(st) = status {
        store.conn().execute(
            "UPDATE batches SET status = ?1 WHERE id = ?2",
            rusqlite::params![st, batch_id],
        )?;
    }
    Ok(sum)
}
