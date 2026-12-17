# Implementation Plan: Refactor cấu trúc và cập nhật tài liệu

## Execution Slices

- [x] [check-suite] Slice 1 (ac-1): tách mover.rs, service.rs, service_classify.rs thành module con, chạy test sau mỗi bước
- [x] [check-suite] Slice 2 (ac-2): thu hẹp pub và gộp ánh xạ DTO lặp
- [x] [chk-docs] Slice 3 (ac-3): chuyển spike S1 sang spikes/archive, sửa exclude và liên kết
- [x] [chk-docs] Slice 4 (ac-4, ac-5): script check_docs.py (RED: README hiện tại fail), viết lại README, đối chiếu docs/01..11
- [x] [chk-lint] Slice 5: clippy sạch
- [x] [chk-fmt] Slice 6: rustfmt sạch

## Patterns to Mirror
- Cấu trúc module hiện có trong `crates/core/src` (service_*.rs); giọng văn và định dạng bảng trong `docs/`.

## NOT Building
- Thay đổi hành vi, tài liệu mới ngoài README, ảnh chụp màn hình, sửa hasher O(n²).

## Guardrails & Invariants
- Test hiện có giữ nguyên ý nghĩa; API mà src-tauri dùng không đổi.

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1..5 | check-suite | `cargo test` | full |
| ac-3..5 | chk-docs | `python tools/check_docs.py` | focused |
| ac-1..2 | chk-lint | `cargo clippy --workspace --all-targets -- -D warnings` | full |
| ac-1..2 | chk-fmt | `cargo fmt --check` | full |
