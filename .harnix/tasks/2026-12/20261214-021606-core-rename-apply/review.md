# Đổi tên an toàn: hoán đổi, chuỗi phụ thuộc, áp dụng qua journal

- **ID:** 20261214-021606-core-rename-apply
- **Mode:** full
- **Epic:** 20261214-021604-v03b-rename
- **Status:** completed/finishing
- **Created:** 2026-12-14 02:16:06 +07:00
- **Updated:** 2026-12-14 02:24:53 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 6/6 met or waived |
| Required checks | 100% | 4/4 passed |
| Residual risks | 1 | r-residual: low |

## Goal

Đổi tên an toàn: hoán đổi, chuỗi phụ thuộc, áp dụng qua journal

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `crates/core/src/mover.rs` | modified | +105 / -1 |
| `crates/core/src/service_rename.rs` | modified | +40 / -4 |
| `crates/core/tests/rename_apply.rs` | added | - |

## Acceptance criteria

- [x] `ac-1` (met): Với `allow_chain`, đích là tên mà file khác trong cùng lô sắp rời đi không bị coi là bị chiếm: các thao tác được sắp xếp theo thứ tự phụ thuộc (chuỗi a→b, b→c, c→d chạy c trước), và vòng (hoán đổi a↔b, xoay 3 file) được giải bằng một tên tạm `.bo-swap-*.tmp` rồi hoàn tất; kết quả cuối đúng và không còn file tạm.
- [x] `ac-2` (met): Tên đích mà file không di chuyển (bị chặn hoặc không nằm trong lô) đang giữ vẫn bị coi là bị chiếm và được thêm hậu tố ` (2)`; không bật `allow_chain` thì hoán đổi vẫn là xung đột và không bao giờ ghi đè.
- [x] `ac-3` (met): Lỗi giữa chừng không làm mất file: đích bị chiếm sau khi lập kế hoạch khiến thao tác bị bỏ qua và mọi thao tác phụ thuộc cũng bị bỏ qua; mọi file còn nguyên.
- [x] `ac-4` (met): Hoàn tác lô có chuỗi hoặc hoán đổi chạy theo thứ tự ngược và trả đúng tên cũ cho mọi file, kể cả khi dùng tên tạm; dòng `files` đi theo file ở mọi bước.
- [x] `ac-5` (met): Service: `apply_rename` lập lại kế hoạch từ cùng đầu vào rồi áp dụng qua nhật ký di chuyển (lô `kind=move`, hoàn tác được), `done` đếm số file chứ không đếm bước đỗ tạm; xem trước dùng tên cuối cùng của file hoán đổi; quy tắc rỗng hoặc sai bị từ chối `bad_rule` trước khi đụng file.
- [x] `ac-6` (met): Toàn bộ test Rust và giao diện, rustfmt và clippy đều sạch.

## Required checks

- [x] `check-1` (focused): Chuỗi, hoán đổi, lỗi giữa chừng, hoàn tác, apply_rename (ac-1..ac-5) — pass (2026-12-14 02:23:41 +07:00)
- [x] `check-2` (focused): rustfmt (ac-6) — pass (2026-12-14 02:23:44 +07:00)
- [x] `check-3` (focused): Test giao diện (ac-6) — pass (2026-12-14 02:23:55 +07:00)
- [x] `check-4` (full): Toàn bộ test workspace (ac-6) — pass (2026-12-14 02:24:34 +07:00)

## Decisions

- **d-park-temp** — Vòng đổi tên được giải bằng cách đỗ một file dưới tên tạm trong cùng thư mục, hai thao tác trong cùng lô nhật ký
  - _Why:_ Dùng lại toàn bộ cơ chế journal, recover và undo của di chuyển; undo chỉ cần chạy ngược thứ tự
- **d-undo-reverse** — undo_moves chạy các thao tác theo thứ tự ngược
  - _Why:_ Chuỗi và hoán đổi chỉ hoàn tác đúng khi gỡ từ thao tác cuối về đầu

## Residual risks

- **r-residual** (low) — Sự cố giữa hai bước đỗ tạm để file ở tên .bo-swap tới khi người dùng hoàn tác lô; tên tạm có thể bị pCloud đồng bộ thoáng qua

## Evidence

- `check-1` — pass (2026-12-14 02:23:41 +07:00): cargo test -p bo_core --test rename_apply --test mover --test rename_service — exit 0
- `check-2` — pass (2026-12-14 02:23:44 +07:00): cargo fmt --all --check — exit 0
- `check-3` — pass (2026-12-14 02:23:55 +07:00): npm test — exit 0
- `check-4` — pass (2026-12-14 02:24:34 +07:00): cargo test — exit 0
