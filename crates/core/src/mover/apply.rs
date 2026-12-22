use super::*;

pub fn apply_moves(
    store: &mut Store,
    plan: &MovePlan,
    rec: &dyn Recycler,
    ctl: &ScanControl,
    opts: &MoveOptions,
) -> Result<ApplySummary> {
    let mut sum = ApplySummary::default();
    let batch_id = {
        let tx = store.conn().unchecked_transaction()?;
        tx.execute(
            "INSERT INTO batches (created_at, status) VALUES (?1, 'applying')",
            [now_secs()],
        )?;
        let batch_id = tx.last_insert_rowid();
        for (seq, op) in plan.ops.iter().enumerate() {
            let (state, reason) = match &op.status {
                MoveStatus::Planned => ("pending", None),
                MoveStatus::Blocked(b) => ("blocked", Some(b.code())),
            };
            tx.execute(
                "INSERT INTO ops (batch_id, seq, kind, path, dest, pre_size, pre_mtime, state, reason)
                 VALUES (?1, ?2, 'move', ?3, ?4, ?5, ?6, ?7, ?8)",
                rusqlite::params![
                    batch_id,
                    seq as i64,
                    op.from,
                    op.to,
                    op.pre_size,
                    op.pre_mtime,
                    state,
                    reason
                ],
            )?;
            if state == "blocked" {
                sum.blocked += 1;
            }
        }
        tx.commit()?;
        batch_id
    };
    sum.batch_id = batch_id;
    for op in ops_in_state(store, Some(batch_id), "move", &["pending"])? {
        if !ctl.checkpoint() {
            sum.cancelled = true;
            break;
        }
        let to = op.dest.clone().unwrap_or_default();
        match fs::metadata(long_path(Path::new(&op.path))) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                set_state(store, op.id, "skipped", Some("missing"))?;
                sum.skipped += 1;
                continue;
            }
            Err(_) => {
                set_state(store, op.id, "failed", Some("unreadable"))?;
                sum.failed += 1;
                continue;
            }
            Ok(m) if m.len() as i64 != op.pre_size || mtime_nanos(&m) != op.pre_mtime => {
                set_state(store, op.id, "skipped", Some("changed"))?;
                sum.skipped += 1;
                continue;
            }
            Ok(_) => {}
        }
        if exists(&to) && !same_file(Path::new(&op.path), Path::new(&to)) {
            set_state(store, op.id, "skipped", Some("dest_exists"))?;
            sum.skipped += 1;
            continue;
        }
        set_state(store, op.id, "in_progress", None)?;
        record_new_dirs(store, batch_id, &to)?; // before the move creates them: a crash keeps the note
        match move_file(&op.path, &to, opts.force_copy, rec, &op.id.to_string()) {
            Ok(()) => {
                finish_op(store, op.id, "done", None, &op.path, &to, opts.dest_root.as_deref())?;
                sum.done += 1;
            }
            Err("source_not_removed") => {
                // Copy verified and in place but the source could not be recycled: both exist.
                set_state(store, op.id, "failed", Some("source_not_removed"))?;
                sum.failed += 1;
            }
            Err(reason) => {
                set_state(store, op.id, "failed", Some(reason))?;
                sum.failed += 1;
            }
        }
    }
    settle_batch_status(store, batch_id, sum.cancelled)?;
    Ok(sum)
}

/// Notes the parent folders of `to` that do not exist yet as made by this batch.
fn record_new_dirs(store: &Store, batch_id: i64, to: &str) -> Result<()> {
    let missing = Path::new(to)
        .ancestors()
        .skip(1)
        .take_while(|d| !d.as_os_str().is_empty() && !long_path(d).exists());
    for dir in missing {
        store.conn().execute(
            "INSERT OR IGNORE INTO batch_dirs (batch_id, path) VALUES (?1, ?2)",
            rusqlite::params![batch_id, dir.to_string_lossy()],
        )?;
    }
    Ok(())
}

/// True when the file at `path` still has the size and mtime recorded for the op.
fn matches_recorded(path: &str, op: &crate::executor::OpRow) -> bool {
    fs::metadata(long_path(Path::new(path)))
        .map(|m| m.is_file() && m.len() as i64 == op.pre_size && mtime_nanos(&m) == op.pre_mtime)
        .unwrap_or(false)
}

/// Settles moves left `in_progress` by a crash from what is on disk. Never deletes user data;
/// only removes our own `.bo-part` temp file. Returns how many ops became `(done, failed)`.
pub fn recover_moves(store: &mut Store) -> Result<(u64, u64)> {
    let (mut done, mut failed) = (0u64, 0u64);
    for op in ops_in_state(store, None, "move", &["in_progress"])? {
        let to = op.dest.clone().unwrap_or_default();
        let _ = fs::remove_file(long_path(&temp_path(&to, &op.id.to_string())));
        let (src, dst) = (exists(&op.path), exists(&to));
        let size_ok = fs::metadata(long_path(Path::new(&to)))
            .map(|m| m.len() as i64 == op.pre_size)
            .unwrap_or(false);
        let case_only = key(&op.path) == key(&to) && op.path != to;
        match (src, dst) {
            (false, true) if size_ok => finish_op(store, op.id, "done", None, &op.path, &to, None)?,
            // Both spellings resolve to one file: look at the name actually stored on disk.
            (true, true) if case_only && same_file(Path::new(&op.path), Path::new(&to)) => {
                if actual_name(&to).as_deref()
                    == Path::new(&to)
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .as_deref()
                {
                    finish_op(store, op.id, "done", None, &op.path, &to, None)?;
                } else {
                    set_state(store, op.id, "failed", Some("interrupted"))?;
                }
            }
            (true, false) => set_state(store, op.id, "failed", Some("interrupted"))?,
            (true, true) if same_file(Path::new(&op.path), Path::new(&to)) => {
                set_state(store, op.id, "failed", Some("interrupted"))?
            }
            // Two distinct files, both still exactly as recorded: the copy was verified and only the
            // source recycle was lost. Same state as a live `source_not_removed`, which undo handles.
            (true, true) if matches_recorded(&op.path, &op) && matches_recorded(&to, &op) => {
                set_state(store, op.id, "failed", Some("source_not_removed"))?
            }
            // Not sure: keep both and delete nothing.
            (true, true) => set_state(store, op.id, "failed", Some("both_exist"))?,
            _ => set_state(store, op.id, "failed", Some("unverified"))?,
        }
        let state: String = store
            .conn()
            .query_row("SELECT state FROM ops WHERE id = ?1", [op.id], |r| r.get(0))?;
        match state.as_str() {
            "done" => done += 1,
            "failed" => failed += 1,
            _ => {}
        }
    }
    let batches: Vec<i64> = {
        let mut st = store
            .conn()
            .prepare("SELECT id FROM batches WHERE status IN ('applying','interrupted')")?;
        let rows = st.query_map([], |r| r.get(0))?;
        rows.collect::<std::result::Result<_, _>>()?
    };
    for b in batches {
        refresh_batch_status(store, b)?;
    }
    Ok((done, failed))
}
