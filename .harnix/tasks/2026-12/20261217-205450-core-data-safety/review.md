# Sửa an toàn dữ liệu trong core

- **ID:** 20261217-205450-core-data-safety
- **Mode:** full
- **Epic:** 20261217-205449-review-v1-fixes
- **Status:** completed/finishing
- **Created:** 2026-12-17 20:54:50 +07:00
- **Updated:** 2026-12-17 21:25:13 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 5/5 met or waived |
| Required checks | 100% | 7/7 passed |

## Goal

Sửa B1, M1, M2, M7, m1, m2, m7, m13 trong crates/core, mỗi lỗi có test hồi quy; không mất dữ liệu phân loại khi quét lỗi một phần.

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `crates/core/src/executor.rs` | modified | +65 / -9 |
| `crates/core/src/mover.rs` | modified | +39 / -2 |
| `crates/core/src/recycle.rs` | modified | +31 / -4 |
| `crates/core/src/scanner.rs` | modified | +22 / -4 |
| `crates/core/src/service.rs` | modified | +7 / -1 |
| `crates/core/src/service_export.rs` | modified | +35 / -1 |
| `crates/core/src/service_move.rs` | modified | +25 / -15 |
| `crates/core/src/service_rename.rs` | modified | +89 / -51 |
| `crates/core/src/store.rs` | modified | +9 / -1 |
| `crates/core/src/testing.rs` | modified | +22 / -7 |
| `crates/core/tests/executor.rs` | modified | +85 / -0 |
| `crates/core/tests/migration.rs` | modified | +35 / -0 |
| `crates/core/tests/move_service.rs` | modified | +51 / -0 |
| `crates/core/tests/mover.rs` | modified | +56 / -0 |
| `crates/core/tests/recycle.rs` | modified | +65 / -0 |
| `crates/core/tests/rename_apply.rs` | modified | +42 / -0 |
| `crates/core/tests/scanner.rs` | modified | +67 / -0 |

## Acceptance criteria

- [x] `ac-1` (met): Quét có thư mục con không đọc được hoặc metadata lỗi thì không xóa dòng files/book_meta/assignments của root đó (B1); quét sạch lỗi vẫn dọn dòng đã biến mất.
- [x] `ac-2` (met): Undo/recover xóa khôi phục đúng mục Thùng rác do chính thao tác đó tạo, không nhầm file cùng tên/size bị xóa ngoài app (M1); m1: đường dẫn dài dùng tiền tố long-path cho recycler.
- [x] `ac-3` (met): Move liên ổ đĩa có bản sao ở đích nhưng không recycle được nguồn thì op được theo dõi và undo được, không để bản sao mồ côi (M2).
- [x] `ac-4` (met): Áp dụng đổi tên gắn với bản xem trước: nếu metadata/chủ đề đổi sau khi xem thì từ chối hoặc báo lệch, không áp dụng kế hoạch khác (M7).
- [x] `ac-5` (met): m2: lỗi SQLite không bị nuốt thành UnknownFile/tên rỗng; m7: apply_move_to/preview_move_to kiểm tra đích; m13: export dọn file tạm khi ghi lỗi.

## Required checks

- [x] `check-suite` (full): Toàn bộ test dự án — pass (2026-12-17 21:24:41 +07:00)
- [x] `chk-scanner` (focused): Test quét lỗi một phần — pass (2026-12-17 21:23:58 +07:00)
- [x] `chk-recycle` (focused): Test Thùng rác/undo — pass (2026-12-17 21:24:03 +07:00)
- [x] `chk-mover` (focused): Test move liên ổ — pass (2026-12-17 21:24:07 +07:00)
- [x] `chk-rename` (focused): Test rename gắn preview — pass (2026-12-17 21:24:12 +07:00)
- [x] `chk-service` (focused): Test service move/export — pass (2026-12-17 21:24:21 +07:00)
- [x] `chk-lint` (full): Clippy sạch — pass (2026-12-17 21:24:46 +07:00)

## Evidence

- `chk-scanner` — pass (2026-12-17 21:23:58 +07:00): cargo test -p bo_core --test scanner — exit 0
- `chk-recycle` — pass (2026-12-17 21:24:03 +07:00): cargo test -p bo_core --test executor --test recycle — exit 0
- `chk-mover` — pass (2026-12-17 21:24:07 +07:00): cargo test -p bo_core --test mover — exit 0
- `chk-rename` — pass (2026-12-17 21:24:12 +07:00): cargo test -p bo_core --test rename_service --test rename_apply — exit 0
- `chk-service` — pass (2026-12-17 21:24:21 +07:00): cargo test -p bo_core --test move_service --test service --test export — exit 0
- `check-suite` — pass (2026-12-17 21:24:41 +07:00): cargo test — exit 0
- `chk-lint` — pass (2026-12-17 21:24:46 +07:00): cargo clippy --workspace --all-targets -- -D warnings — exit 0
