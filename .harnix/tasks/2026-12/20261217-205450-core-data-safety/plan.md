# Implementation Plan: Sửa an toàn dữ liệu trong core

## Execution Slices

- [x] [chk-scanner] Slice 1 (ac-1): test fail rồi sửa `scanner.rs` chỉ purge root khi không có lỗi đọc; đếm lỗi `metadata()`
- [x] [chk-recycle] Slice 2 (ac-2): test fail rồi sửa `locate`/`recover` gắn với thời điểm xóa của op; long-path cho recycler
- [x] [chk-mover] Slice 3 (ac-3): test fail rồi sửa `source_not_removed` để op theo dõi được và undo được
- [x] [chk-rename] Slice 4 (ac-4): test fail rồi gắn apply rename với bản xem trước (so khớp kế hoạch)
- [x] [chk-service] Slice 5 (ac-5): test fail rồi sửa nuốt lỗi SQLite, kiểm tra đích move, dọn file tạm export
- [x] [check-suite] Slice 6: toàn bộ test `bo_core` xanh, clippy và fmt sạch

## Patterns to Mirror
- `crates/core/tests/*.rs` và `crates/core/src/testing.rs` (recycler giả): bám theo cách test hiện có.

## NOT Building
- Hiệu năng, UI, Tauri, tách module.

## Guardrails & Invariants
- Tương thích ngược dữ liệu `bo.db` cũ (migration nếu đổi schema).
- Không ghi đè file, không xóa vĩnh viễn.

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1 | chk-scanner | `cargo test -p bo_core --test scanner` | focused |
| ac-2 | chk-recycle | `cargo test -p bo_core --test executor --test recycle` | focused |
| ac-3 | chk-mover | `cargo test -p bo_core --test mover` | focused |
| ac-4 | chk-rename | `cargo test -p bo_core --test rename_service --test rename_apply` | focused |
| ac-5 | chk-service | `cargo test -p bo_core --test move_service --test service --test export` | focused |
| ac-1..5 | check-suite | `cargo test -p bo_core` | full |
