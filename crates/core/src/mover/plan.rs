use super::*;
use std::collections::HashMap;

pub(super) struct SourceRow {
    path: String,
    size: i64,
    mtime: i64,
    flags: i64,
    status: String,
    online: bool,
}

/// Builds the plan for `reqs`: validates names, resolves conflicts (numbered suffix, never an
/// existing file, case-insensitive across the batch) and decides rename vs copy.
pub fn plan_moves(store: &Store, reqs: &[MoveRequest], opts: &MoveOptions) -> Result<MovePlan> {
    if !opts.allow_chain {
        return plan_once(store, reqs, opts, &HashSet::new());
    }
    // Renames may target a name that another file in the same batch is about to vacate (chains,
    // swaps). Treat the sources of the ops that really get planned as free, until that is stable.
    let mut free: HashSet<String> = HashSet::new();
    for r in reqs {
        if let Ok(p) =
            store
                .conn()
                .query_row::<String, _, _>("SELECT path FROM files WHERE id = ?1", [r.file_id], |x| x.get(0))
        {
            free.insert(key(&p));
        }
    }
    let mut plan = plan_once(store, reqs, opts, &free)?;
    for _ in 0..6 {
        let next: HashSet<String> = plan.executable().map(|o| key(&o.from)).collect();
        if next == free {
            break;
        }
        free = next;
        plan = plan_once(store, reqs, opts, &free)?;
    }
    Ok(order_chain(plan))
}

/// Orders ops so that a file moves only after the one occupying its destination has moved away;
/// a cycle (A and B swapping names) is broken by parking one file under a temporary name.
pub(super) fn order_chain(plan: MovePlan) -> MovePlan {
    let (planned, rest): (Vec<MoveOp>, Vec<MoveOp>) =
        plan.ops.into_iter().partition(|o| o.status == MoveStatus::Planned);
    let by_source: std::collections::HashMap<String, usize> =
        planned.iter().enumerate().map(|(i, o)| (key(&o.from), i)).collect();
    let dep: Vec<Option<usize>> = planned
        .iter()
        .enumerate()
        .map(|(i, o)| by_source.get(&key(&o.to)).copied().filter(|j| *j != i))
        .collect();
    let mut state = vec![0u8; planned.len()];
    let mut out: Vec<MoveOp> = Vec::with_capacity(planned.len() + 2);
    let mut counter = 0;
    fn visit(
        i: usize,
        planned: &[MoveOp],
        dep: &[Option<usize>],
        state: &mut [u8],
        out: &mut Vec<MoveOp>,
        deferred: &mut Vec<MoveOp>,
        counter: &mut u32,
    ) {
        state[i] = 1;
        let mut broken = false;
        if let Some(j) = dep[i] {
            if state[j] == 1 {
                // Cycle: park this file under a temporary name now, finish it afterwards.
                *counter += 1;
                let o = &planned[i];
                let dir = Path::new(&o.from)
                    .parent()
                    .map(|d| d.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let mut tmp = format!("{dir}\\.bo-swap-{}-{}.tmp", o.file_id, counter);
                while exists(&tmp) {
                    *counter += 1;
                    tmp = format!("{dir}\\.bo-swap-{}-{}.tmp", o.file_id, counter);
                }
                out.push(MoveOp {
                    to: tmp.clone(),
                    renamed: false,
                    ..o.clone()
                });
                deferred.push(MoveOp { from: tmp, ..o.clone() });
                broken = true;
            } else if state[j] == 0 {
                visit(j, planned, dep, state, out, deferred, counter);
            }
        }
        if !broken {
            out.push(planned[i].clone());
        }
        state[i] = 2;
    }
    for i in 0..planned.len() {
        if state[i] == 0 {
            let mut deferred = Vec::new();
            visit(i, &planned, &dep, &mut state, &mut out, &mut deferred, &mut counter);
            out.extend(deferred);
        }
    }
    out.extend(rest);
    MovePlan { ops: out }
}

pub(super) fn plan_once(
    store: &Store,
    reqs: &[MoveRequest],
    opts: &MoveOptions,
    free: &HashSet<String>,
) -> Result<MovePlan> {
    let mut plan = MovePlan::default();
    let mut taken: HashSet<String> = HashSet::new();
    let mut seen_files: HashSet<i64> = HashSet::new();
    // folder key -> (name key -> names) in it, read once per planning pass
    let listings: std::cell::RefCell<HashMap<String, HashMap<String, Vec<String>>>> = Default::default();
    let mut source = store.conn().prepare(
        "SELECT f.path, f.size, f.mtime, f.flags, f.status, r.online FROM files f JOIN roots r ON r.id = f.root_id WHERE f.id = ?1",
    )?;
    for r in reqs {
        // `\\?\` long paths do not accept `/`, so normalize once, here.
        let r = &MoveRequest {
            file_id: r.file_id,
            to: r.to.replace('/', "\\"),
        };
        let row: Option<SourceRow> = source
            .query_row([r.file_id], |x| {
                Ok(SourceRow {
                    path: x.get(0)?,
                    size: x.get(1)?,
                    mtime: x.get(2)?,
                    flags: x.get(3)?,
                    status: x.get(4)?,
                    online: x.get::<_, i64>(5)? != 0,
                })
            })
            .optional()?;
        let blocked = |from: &str, size, mtime, b| MoveOp {
            file_id: r.file_id,
            from: from.to_string(),
            to: r.to.clone(),
            pre_size: size,
            pre_mtime: mtime,
            status: MoveStatus::Blocked(b),
            renamed: false,
            cross_volume: false,
        };
        let Some(src) = row else {
            plan.ops.push(blocked("", 0, 0, MoveBlock::UnknownFile));
            continue;
        };
        let b = |bl| blocked(&src.path, src.size, src.mtime, bl);
        if !seen_files.insert(r.file_id) {
            plan.ops.push(b(MoveBlock::Conflict));
            continue;
        }
        if !src.online {
            plan.ops.push(b(MoveBlock::RootOffline));
            continue;
        }
        if src.status != "ok" || !exists(&src.path) {
            plan.ops.push(b(MoveBlock::SourceMissing));
            continue;
        }
        if src.flags & 3 != 0 {
            plan.ops.push(b(MoveBlock::NotRegular));
            continue;
        }
        // A path that is already longer than the limit may be renamed to one no longer than itself.
        let max_chars = MAX_PATH_CHARS.max(src.path.chars().count());
        let r = &match check_destination_max(&r.to, max_chars) {
            Ok(norm) => MoveRequest {
                file_id: r.file_id,
                to: norm,
            },
            Err(e) => {
                plan.ops.push(b(e));
                continue;
            }
        };
        if r.to == src.path {
            plan.ops.push(b(MoveBlock::SameLocation));
            continue;
        }
        // opening the file is slow over thousands of them: only when an answer needs it
        let identity = std::cell::OnceCell::new();
        let src_id = || {
            identity
                .get_or_init(|| file_identity(Path::new(&src.path)).ok())
                .as_ref()
        };
        let occupied = |cand: &str| -> bool {
            if taken.contains(&key(cand)) {
                return true;
            }
            // Another file of this batch is moving away from that name (rename chains and swaps).
            if free.contains(&key(cand)) && key(cand) != key(&src.path) {
                return false;
            }
            // NTFS folds case but not Unicode forms: look the folder up for a look-alike name.
            // `(another entry answers to the name, the only entry that does is the source itself)`
            let listed = || {
                let parent = Path::new(cand).parent().map(|d| d.to_string_lossy().into_owned());
                let Some(parent) = parent else {
                    return (false, false);
                };
                let mut cache = listings.borrow_mut();
                let by_key = cache.entry(key(&parent)).or_insert_with(|| {
                    let mut m: HashMap<String, Vec<String>> = HashMap::new();
                    if let Ok(rd) = fs::read_dir(long_path(Path::new(&parent))) {
                        for e in rd.flatten() {
                            let n = e.file_name().to_string_lossy().into_owned();
                            m.entry(key(&child_path(&parent, &n))).or_default().push(n);
                        }
                    }
                    m
                });
                let own = Path::new(&src.path)
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned());
                by_key.get(&key(cand)).map_or((false, false), |v| {
                    let other = v.iter().any(|n| own.as_deref() != Some(n.as_str()));
                    (other, !other && v.len() == 1)
                })
            };
            let (twin, only_self) = listed();
            // a case-only rename: the folder holds nothing but the source under that name
            if only_self && key(cand) == key(&src.path) {
                return false;
            }
            if !twin && !exists(cand) {
                return false;
            }
            // Only the source itself under another spelling (case-only rename) is not "taken";
            // a hardlink or symlink to it at the destination is a different directory entry.
            let same = key(cand) == key(&src.path)
                && match (src_id(), file_identity(Path::new(cand)).ok()) {
                    (Some(a), Some(c)) => a.volume == c.volume && a.index == c.index,
                    _ => false,
                };
            !same
        };
        let mut to = r.to.clone();
        let mut renamed = false;
        let mut n = 1;
        let mut busy = occupied(&to);
        while busy {
            n += 1;
            to = with_suffix(&r.to, n);
            renamed = true;
            if n > 999 || check_destination_max(&to, max_chars).is_err() {
                break;
            }
            busy = occupied(&to);
        }
        if busy || check_destination_max(&to, max_chars).is_err() {
            plan.ops.push(b(if to.chars().count() > max_chars {
                MoveBlock::PathTooLong
            } else {
                MoveBlock::Conflict
            }));
            continue;
        }
        taken.insert(key(&to));
        // a name in the same folder is on the same volume, no need to ask the disk
        let cross = opts.force_copy
            || (Path::new(&to).parent() != Path::new(&src.path).parent()
                && match (src_id(), dest_volume(&to)) {
                    (Some(a), Some(v)) => a.volume != v,
                    _ => true,
                });
        plan.ops.push(MoveOp {
            file_id: r.file_id,
            from: src.path.clone(),
            to,
            pre_size: src.size,
            pre_mtime: src.mtime,
            status: MoveStatus::Planned,
            renamed,
            cross_volume: cross,
        });
    }
    Ok(plan)
}
