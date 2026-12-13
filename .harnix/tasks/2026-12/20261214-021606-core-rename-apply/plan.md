# Implementation Plan: Đổi tên an toàn: hoán đổi, chuỗi phụ thuộc, áp dụng qua journal

## Execution Slices

### Slice 1: Implementation & Verification
- [x] [check-1] Chuỗi, hoán đổi, lỗi giữa chừng, hoàn tác, apply_rename (ac-1..ac-5) (Lệnh: `cargo test -p bo_core --test rename_apply --test mover --test rename_service`)
- [x] [check-2] rustfmt (ac-6) (Lệnh: `cargo fmt --all --check`)
- [x] [check-3] Test giao diện (ac-6) (Lệnh: `npm test`)
- [x] [check-4] Toàn bộ test workspace (ac-6) (Lệnh: `cargo test`)

## Patterns to Mirror
- `crates/core/src/mover.rs`: `plan_moves`, `apply_moves`, `undo_moves`; `crates/core/tests/mover.rs`: dựng môi trường quét và Recycler giả.

## NOT Building
- Chưa có giao diện (task sau); không phục hồi tự động file đang nằm ở tên tạm sau sự cố giữa hai bước đỗ (nó nằm yên ở tên tạm, hoàn tác lô đưa về tên cũ).

## Guardrails & Invariants
- Duy trì tính tương thích ngược 100% (Backward Compatibility).
- Tuân thủ các quy ước kiến trúc và giới hạn của dự án (AGENTS.md, .harnix/spec/guides/).

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2, ac-3, ac-4, ac-5 | check-1 | `cargo test -p bo_core --test rename_apply --test mover --test rename_service` | focused |
| ac-6 | check-2 | `cargo fmt --all --check` | focused |
| ac-6 | check-3 | `npm test` | focused |
| ac-6 | check-4 | `cargo test` | full |

## Premortem
- Rủi ro lớn nhất: logic sai ở biên không có test; mỗi tiêu chí có test tập trung riêng và có bộ test suite chạy lại toàn bộ.
