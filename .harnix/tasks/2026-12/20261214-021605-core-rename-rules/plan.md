# Implementation Plan: Bộ quy tắc đổi tên thuần và bộ quy tắc đã lưu

## Execution Slices

### Slice 1: Implementation & Verification
- [x] [check-1] Bộ quy tắc thuần (ac-1..ac-4) (Lệnh: `cargo test -p bo_core --test rename`)
- [x] [check-2] Bộ quy tắc đã lưu, xem trước, hợp đồng, migration (ac-5, ac-6) (Lệnh: `cargo test -p bo_core --test rename_service --test migration --test contract`)
- [x] [check-3] rustfmt (ac-7) (Lệnh: `cargo fmt --all --check`)
- [x] [check-4] Test giao diện (ac-7) (Lệnh: `npm test`)
- [x] [check-5] Toàn bộ test workspace (ac-7) (Lệnh: `cargo test`)

## Patterns to Mirror
- `crates/core/src/normalize.rs` và `namehint.rs`: hàm thuần có test xác định; `crates/core/src/service_classify.rs`: cách thêm DTO camelCase và lỗi tiếng Việt; `crates/core/src/mover.rs`: `plan_moves`, `sanitize_component`.

## NOT Building
- Chưa áp dụng đổi tên thật, hoán đổi tên và chuỗi phụ thuộc (task sau), chưa giao diện (task sau), không gợi ý quy tắc tự động.

## Guardrails & Invariants
- Duy trì tính tương thích ngược 100% (Backward Compatibility).
- Tuân thủ các quy ước kiến trúc và giới hạn của dự án (AGENTS.md, .harnix/spec/guides/).

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2, ac-3, ac-4 | check-1 | `cargo test -p bo_core --test rename` | focused |
| ac-5, ac-6 | check-2 | `cargo test -p bo_core --test rename_service --test migration --test contract` | focused |
| ac-7 | check-3 | `cargo fmt --all --check` | focused |
| ac-7 | check-4 | `npm test` | focused |
| ac-7 | check-5 | `cargo test` | full |

## Premortem
- Rủi ro lớn nhất: logic sai ở biên không có test; mỗi tiêu chí có test tập trung riêng và có bộ test suite chạy lại toàn bộ.

## Premortem
- Rủi ro lớn nhất: logic sai ở biên không có test; mỗi tiêu chí có test tập trung riêng và có bộ test suite chạy lại toàn bộ.
