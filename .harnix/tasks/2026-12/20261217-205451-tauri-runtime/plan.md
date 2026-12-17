# Implementation Plan: Sửa runtime Tauri và tiến trình quét

## Execution Slices

- [x] [chk-tauri] Slice 1 (ac-1, ac-2, ac-3, ac-4): test fail rồi sửa `core.rs`/`lib.rs`: thứ tự busy và sự kiện, panic, scan_start không chặn, hủy lô, throttle tiến trình, gộp code lặp
- [x] [check-suite] Slice 2: toàn bộ test dự án xanh
- [x] [chk-lint] Slice 3: clippy sạch

## Patterns to Mirror
- `src-tauri/tests/core.rs`: cách test `Core` hiện có.

## NOT Building
- Nút hủy trong UI, thay đổi DTO hiện có.

## Guardrails & Invariants
- Tương thích ngược lệnh Tauri và DTO.

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1..4 | chk-tauri | `cargo test -p bo_app` | focused |
| ac-1..4 | check-suite | `cargo test` | full |
| ac-1..4 | chk-lint | `cargo clippy --workspace --all-targets -- -D warnings` | full |
