# Implementation Plan: Di chuyển file: planner, copy-verify, journal và hoàn tác

## Execution Slices

### Slice 1: Implementation & Verification
- [x] [check-1] Mover: rename, xung đột, kiểm tra đầu vào, cross-volume, nhật ký, recover, undo (ac-1..ac-6) (Lệnh: `cargo test -p bo_core --test mover`)
- [x] [check-2] Service di chuyển, history kind, settings, hợp đồng, migration, executor cũ (ac-7) (Lệnh: `cargo test -p bo_core --test move_service --test contract --test migration --test executor`)
- [x] [check-3] rustfmt (ac-8) (Lệnh: `cargo fmt --all --check`)
- [x] [check-4] Test giao diện (ac-8) (Lệnh: `npm test`)
- [x] [check-5] Toàn bộ test workspace (ac-8) (Lệnh: `cargo test`)

## Patterns to Mirror
- `crates/core/src/executor.rs`: nhật ký ghi trước, `set_state`, `recover`, `undo` và Recycler; `crates/core/src/scanner.rs`: `long_path`, `file_identity`; `crates/core/tests/executor.rs`: cách giả lập crash và Recycler.

## NOT Building
- Không có giao diện (task sau), không đổi tên hàng loạt theo quy tắc (epic sau), không xóa thư mục rỗng ở nguồn sau khi chuyển, không tự đồng bộ pCloud.

## Guardrails & Invariants
- Duy trì tính tương thích ngược 100% (Backward Compatibility).
- Tuân thủ các quy ước kiến trúc và giới hạn của dự án (AGENTS.md, .harnix/spec/guides/).

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2, ac-3, ac-4, ac-5, ac-6 | check-1 | `cargo test -p bo_core --test mover` | focused |
| ac-7 | check-2 | `cargo test -p bo_core --test move_service --test contract --test migration --test executor` | focused |
| ac-8 | check-3 | `cargo fmt --all --check` | focused |
| ac-8 | check-4 | `npm test` | focused |
| ac-8 | check-5 | `cargo test` | full |

## Premortem
- Rủi ro lớn nhất: logic sai ở biên không có test; mỗi tiêu chí có test tập trung riêng và có bộ test suite chạy lại toàn bộ.
