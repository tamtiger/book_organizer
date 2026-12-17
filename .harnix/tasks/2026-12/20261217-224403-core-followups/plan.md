# Implementation Plan: Sửa các lỗi còn lại trong core

## Execution Slices

- [x] [chk-core] Slice 1 (ac-1): đo baseline, test fail (EXPLAIN QUERY PLAN còn SCAN) rồi đổi khoá UPDATE của hasher sang cột có index
- [x] [chk-core] Slice 2 (ac-2): test fail rồi sửa recover_moves phân biệt bản sao đã verify
- [x] [chk-core] Slice 3 (ac-3): test fail rồi lưu bền digest xem trước đổi tên
- [x] [chk-core] Slice 4 (ac-4): test fail rồi chỉ giữ dòng dưới thư mục lỗi khi dọn
- [x] [chk-core] Slice 5 (ac-5): test fail rồi sửa trạng thái lô khi hủy undo và khi lô bị hủy
- [x] [chk-core] Slice 6 (ac-6): test fail rồi thống nhất trim ở check_exact_dests
- [x] [check-suite] Slice 7: toàn bộ test dự án xanh
- [x] [chk-lint] Slice 8: clippy sạch
- [x] [chk-fmt] Slice 9: rustfmt sạch

## Patterns to Mirror
- `crates/core/tests/*.rs` và `src/testing.rs`; `WriteBatch` trong `store.rs`; migration V9.

## NOT Building
- UI, src-tauri, R24, pCloud.

## Guardrails & Invariants
- Tương thích dữ liệu cũ trong `bo.db`; không xóa file khi không chắc.

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1..6 | chk-core | `cargo test -p bo_core` | focused |
| ac-1..6 | check-suite | `cargo test` | full |
| ac-1..6 | chk-lint | `cargo clippy --workspace --all-targets -- -D warnings` | full |
| ac-1..6 | chk-fmt | `cargo fmt --check` | full |
