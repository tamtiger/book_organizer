# Implementation Plan: Lõi nghi trùng, blocking và quy tắc giữ bản

## Execution Slices

### Slice 1: Implementation & Verification
- [x] [check-1] Chuẩn hóa tên, nhóm nghi trùng và blocking (ac-1, ac-2, ac-3) (Lệnh: `cargo test -p bo_core --test normalize --test similar`)
- [x] [check-2] Quy tắc giữ bản, migration v3, dịch vụ và hợp đồng JSON (ac-4, ac-5, ac-6) (Lệnh: `cargo test -p bo_core --test keep --test migration --test service --test contract --test dedupe`)
- [x] [check-3] Toàn bộ test workspace (ac-7) (Lệnh: `cargo test --workspace`)

## Patterns to Mirror
- `crates/core/src/dedupe.rs` và `service.rs`: cách truy vấn SQLite, DTO camelCase, kiểu lỗi `ErrorDto`; `tests/dedupe.rs`, `tests/service.rs`: kiểu test với DB tạm.

## NOT Building
- Không xóa từ nhóm nghi trùng; không đọc metadata (v0.3); không thay đổi giao diện (task sau); không thay đổi executor.

## Guardrails & Invariants
- Duy trì tính tương thích ngược 100% (Backward Compatibility).
- Tuân thủ các quy ước kiến trúc và giới hạn của dự án (AGENTS.md, .harnix/spec/guides/).

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2, ac-3 | check-1 | `cargo test -p bo_core --test normalize --test similar` | focused |
| ac-4, ac-5, ac-6 | check-2 | `cargo test -p bo_core --test keep --test migration --test service --test contract --test dedupe` | focused |
| ac-7 | check-3 | `cargo test --workspace` | full |

## Premortem
- Rủi ro lớn nhất: logic sai ở biên không có test; mỗi tiêu chí có test tập trung riêng và có bộ test suite chạy lại toàn bộ.
