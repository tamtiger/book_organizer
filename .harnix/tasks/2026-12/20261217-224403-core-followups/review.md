# Sửa các lỗi còn lại trong core

- **ID:** 20261217-224403-core-followups
- **Mode:** full
- **Epic:** 20261217-224402-review-v1-followups
- **Status:** completed/finishing
- **Created:** 2026-12-17 22:44:03 +07:00
- **Updated:** 2026-12-17 23:23:10 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 6/6 met or waived |
| Required checks | 100% | 4/4 passed |

## Goal

Sửa R21 (hasher O(n²)), R22 (both_exist), R23 (digest đổi tên bền), F2, F4, F5, F6 trong crates/core, mỗi mục có test hồi quy.

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `CHANGELOG.md` | modified | +6 / -0 |
| `crates/core/src/executor.rs` | modified | +21 / -2 |
| `crates/core/src/hasher.rs` | modified | +74 / -31 |
| `crates/core/src/mover/apply.rs` | modified | +14 / -1 |
| `crates/core/src/mover/mod.rs` | modified | +1 / -0 |
| `crates/core/src/mover/undo.rs` | modified | +4 / -0 |
| `crates/core/src/scanner.rs` | modified | +59 / -16 |
| `crates/core/src/service/mod.rs` | modified | +0 / -3 |
| `crates/core/src/service_move.rs` | modified | +1 / -1 |
| `crates/core/src/service_rename.rs` | modified | +23 / -14 |
| `crates/core/tests/executor.rs` | modified | +57 / -1 |
| `crates/core/tests/move_service.rs` | modified | +26 / -0 |
| `crates/core/tests/mover.rs` | modified | +84 / -0 |
| `crates/core/tests/rename_apply.rs` | modified | +65 / -0 |
| `crates/core/tests/scanner.rs` | modified | +11 / -3 |
| `docs/08-risks-open-questions.md` | modified | +3 / -3 |
| `src-tauri/tests/core.rs` | modified | +1 / -1 |

## Acceptance criteria

- [x] `ac-1` (met): R21: câu UPDATE ghi hash_head/hash_tail dùng khoá có index (EXPLAIN QUERY PLAN không còn SCAN bảng files) và kết quả hash y hệt trước; đo trước/sau bằng tests/perf.rs, mục tiêu hash_pending 5.000 file dưới 3 giây (trước 9,4 giây).
- [x] `ac-2` (met): R22: sau sập giữa copy và recycle nguồn, recover_moves phân biệt bản sao đã verify (size và mtime khớp) khỏi trạng thái không rõ: trường hợp đầu thành failed/source_not_removed (undo được), trường hợp không chắc giữ nguyên cả hai file và không xóa gì.
- [x] `ac-3` (met): R23: digest xem trước đổi tên được lưu bền (kv trong DB), nên sau khi khởi động lại Service mới vẫn trả rename_plan_changed khi dữ liệu đã đổi; digest bị xóa sau khi áp dụng thành công.
- [x] `ac-4` (met): F2: thư mục con không đọc được chỉ khiến giữ lại các dòng nằm dưới thư mục đó; dòng của file khác đã biến mất trong cùng root vẫn được dọn.
- [x] `ac-5` (met): F4: hủy undo trước khi hoàn tác được file nào để lô ở trạng thái cũ (không partially_undone). F5: lô bị người dùng hủy có trạng thái riêng cancelled, không phải interrupted; dữ liệu cũ vẫn đọc được.
- [x] `ac-6` (met): F6: check_exact_dests kiểm tra và truyền cùng một chuỗi đã trim, mã lỗi nhất quán với đích có khoảng trắng đầu/cuối.

## Required checks

- [x] `check-suite` (full): Toàn bộ test dự án — pass (2026-12-17 23:22:52 +07:00)
- [x] `chk-core` (focused): Test lõi bo_core — pass (2026-12-17 23:22:36 +07:00)
- [x] `chk-lint` (full): Clippy sạch — pass (2026-12-17 23:22:54 +07:00)
- [x] `chk-fmt` (full): rustfmt sạch — pass (2026-12-17 23:22:56 +07:00)

## Evidence

- `chk-core` — pass (2026-12-17 23:22:36 +07:00): cargo test -p bo_core — exit 0
- `check-suite` — pass (2026-12-17 23:22:52 +07:00): cargo test — exit 0
- `chk-lint` — pass (2026-12-17 23:22:54 +07:00): cargo clippy --workspace --all-targets -- -D warnings — exit 0
- `chk-fmt` — pass (2026-12-17 23:22:56 +07:00): cargo fmt --check — exit 0
