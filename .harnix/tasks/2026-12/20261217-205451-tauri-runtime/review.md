# Sửa runtime Tauri và tiến trình quét

- **ID:** 20261217-205451-tauri-runtime
- **Mode:** full
- **Epic:** 20261217-205449-review-v1-fixes
- **Status:** completed/finishing
- **Created:** 2026-12-17 20:54:51 +07:00
- **Updated:** 2026-12-17 21:33:04 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 4/4 met or waived |
| Required checks | 100% | 3/3 passed |

## Goal

Sửa M3, m3, m4, m5 và gộp code lặp ở src-tauri: sự kiện quét đúng thứ tự, không treo UI, có thể hủy, tiến trình có throttle.

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `crates/core/src/executor.rs` | modified | +10 / -1 |
| `crates/core/src/mover.rs` | modified | +20 / -1 |
| `crates/core/src/service.rs` | modified | +6 / -1 |
| `src-tauri/src/core.rs` | modified | +119 / -57 |
| `src-tauri/src/lib.rs` | modified | +31 / -19 |
| `src-tauri/tests/core.rs` | modified | +269 / -3 |

## Acceptance criteria

- [x] `ac-1` (met): Sự kiện scan-finished/scan-failed chỉ phát sau khi cờ busy đã xóa; thread quét panic vẫn phát scan-failed và không kẹt UI (M3).
- [x] `ac-2` (met): scan_start không chạy I/O đồng bộ (is_dir) trên luồng lệnh (m3); apply/move/rename/undo có thể hủy giữa lô qua Core mà không để lại trạng thái nửa vời (m4).
- [x] `ac-3` (met): Sự kiện tiến trình quét bị giới hạn tần suất (tối đa 20 sự kiện mỗi giây, luôn phát sự kiện cuối) thay vì mỗi file một sự kiện (m5).
- [x] `ac-4` (met): Gộp 4 preamble writer-lock/is_scanning trong core.rs và 2 closure emit trong lib.rs thành hàm dùng chung, hành vi không đổi, test hiện có vẫn xanh.

## Required checks

- [x] `check-suite` (full): Toàn bộ test dự án — pass (2026-12-17 21:32:43 +07:00)
- [x] `chk-tauri` (focused): Test lớp Tauri — pass (2026-12-17 21:32:25 +07:00)
- [x] `chk-lint` (full): Clippy sạch — pass (2026-12-17 21:32:48 +07:00)

## Evidence

- `chk-tauri` — pass (2026-12-17 21:32:25 +07:00): cargo test -p bo_app — exit 0
- `check-suite` — pass (2026-12-17 21:32:43 +07:00): cargo test — exit 0
- `chk-lint` — pass (2026-12-17 21:32:48 +07:00): cargo clippy --workspace --all-targets -- -D warnings — exit 0
