use std::collections::BTreeMap;

use bo_core::dedupe::{Group, Member};
use bo_core::planner::{BlockReason, OpStatus, PlanError, Selection, VolumeCaps, plan};

fn m(id: i64, path: &str, size: i64, mtime: i64, vol: &str, flags: u32) -> Member {
    Member {
        file_row_id: id,
        path: path.to_string(),
        size,
        mtime,
        volume_id: Some(vol.to_string()),
        file_id: Some(format!("{id:016X}")),
        flags,
        ext: String::new(),
        ctime: None,
        meta_score: 0,
    }
}

fn group(hash: u8, members: Vec<Member>) -> Group {
    Group {
        hash: vec![hash; 32],
        size: members[0].size,
        members,
        keep: 0,
        keep_reason: "test".into(),
        reclaimable_by_volume: BTreeMap::new(),
    }
}

fn caps_ok() -> BTreeMap<String, VolumeCaps> {
    BTreeMap::from([(
        "C".to_string(),
        VolumeCaps {
            recycle_ok: true,
            max_bin_bytes: None,
        },
    )])
}

fn sel(hash: u8, ids: &[i64]) -> Selection {
    Selection {
        group_hash: vec![hash; 32],
        delete: ids.to_vec(),
    }
}

#[test]
fn records_pre_size_and_mtime_and_is_deterministic() {
    let g = vec![group(
        1,
        vec![
            m(1, "C:\\a.pdf", 100, 10, "C", 0),
            m(2, "C:\\b.pdf", 100, 20, "C", 0),
            m(3, "C:\\c.pdf", 100, 30, "C", 0),
        ],
    )];
    let p1 = plan(&g, &[sel(1, &[3, 2])], &caps_ok()).unwrap();
    let p2 = plan(&g, &[sel(1, &[2, 3])], &caps_ok()).unwrap();
    assert_eq!(p1, p2, "thứ tự chọn không ảnh hưởng kế hoạch");
    assert_eq!(p1.ops.len(), 2);
    let o = &p1.ops[0];
    assert_eq!(
        (o.file_row_id, o.pre_size, o.pre_mtime, o.status.clone()),
        (2, 100, 20, OpStatus::Planned)
    );
    assert_eq!(p1.executable().count(), 2);
    assert_eq!(p1.reclaimable_bytes(), 200);
}

#[test]
fn refuses_to_delete_every_copy_of_a_group() {
    let g = vec![group(1, vec![m(1, "C:\\a", 5, 1, "C", 0), m(2, "C:\\b", 5, 2, "C", 0)])];
    let err = plan(&g, &[sel(1, &[1, 2])], &caps_ok()).unwrap_err();
    assert!(matches!(err, PlanError::WouldDeleteAllCopies { .. }), "{err:?}");
    // duplicates in the selection do not count as extra copies
    assert!(plan(&g, &[sel(1, &[2, 2])], &caps_ok()).is_ok());
}

#[test]
fn only_members_of_the_chosen_group_can_be_deleted() {
    let g = vec![
        group(1, vec![m(1, "C:\\a", 5, 1, "C", 0), m(2, "C:\\b", 5, 2, "C", 0)]),
        group(2, vec![m(3, "C:\\c", 7, 1, "C", 0), m(4, "C:\\d", 7, 2, "C", 0)]),
    ];
    assert!(matches!(
        plan(&g, &[sel(1, &[3])], &caps_ok()),
        Err(PlanError::NotInGroup { file_row_id: 3, .. })
    ));
    assert!(matches!(
        plan(&g, &[sel(9, &[1])], &caps_ok()),
        Err(PlanError::UnknownGroup { .. })
    ));
}

#[test]
fn unsafe_targets_are_blocked_with_a_reason_and_never_executable() {
    let g = vec![group(
        1,
        vec![
            m(1, "C:\\keep.bin", 50, 1, "C", 0),
            m(2, "N:\\net.bin", 50, 2, "NET", 0),
            m(3, "C:\\cloud.bin", 50, 3, "C", 2),
            m(4, "C:\\huge.bin", 50, 4, "BIG", 0),
            m(5, "C:\\unknown.bin", 50, 5, "GHOST", 0),
            m(6, "C:\\ok.bin", 50, 6, "C", 0),
        ],
    )];
    let mut caps = caps_ok();
    caps.insert(
        "NET".into(),
        VolumeCaps {
            recycle_ok: false,
            max_bin_bytes: None,
        },
    );
    caps.insert(
        "BIG".into(),
        VolumeCaps {
            recycle_ok: true,
            max_bin_bytes: Some(10),
        },
    );
    let p = plan(&g, &[sel(1, &[2, 3, 4, 5, 6])], &caps).unwrap();
    let status = |id: i64| p.ops.iter().find(|o| o.file_row_id == id).unwrap().status.clone();
    assert_eq!(status(2), OpStatus::Blocked(BlockReason::NoRecycleBin));
    assert_eq!(status(3), OpStatus::Blocked(BlockReason::CloudOnly));
    assert_eq!(status(4), OpStatus::Blocked(BlockReason::TooLargeForBin));
    assert_eq!(
        status(5),
        OpStatus::Blocked(BlockReason::NoRecycleBin),
        "ổ không rõ coi như không có Thùng rác"
    );
    assert_eq!(status(6), OpStatus::Planned);
    assert_eq!(p.executable().map(|o| o.file_row_id).collect::<Vec<_>>(), vec![6]);
    assert_eq!(BlockReason::CloudOnly.code(), "cloud_only");
}

#[test]
fn blocked_copies_still_count_toward_the_keep_rule() {
    // deleting a, b where b is blocked: a is planned; b stays, so a copy always remains.
    let g = vec![group(
        1,
        vec![m(1, "C:\\a", 5, 1, "C", 0), m(2, "N:\\b", 5, 2, "NET", 0)],
    )];
    let mut caps = caps_ok();
    caps.insert(
        "NET".into(),
        VolumeCaps {
            recycle_ok: false,
            max_bin_bytes: None,
        },
    );
    let err = plan(&g, &[sel(1, &[1, 2])], &caps).unwrap_err();
    assert!(matches!(err, PlanError::WouldDeleteAllCopies { .. }));
}
