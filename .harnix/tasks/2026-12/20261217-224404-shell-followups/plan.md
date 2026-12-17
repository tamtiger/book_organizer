# Implementation Plan: Sửa sự kiện quét và lựa chọn giao diện

## Execution Slices

- [x] [chk-tauri] Slice 1 (ac-1): test thứ tự sự kiện fail rồi đóng khe hở giữa xả busy và phát sự kiện kết thúc
- [x] [chk-ui] Slice 2 (ac-2): test fail rồi chỉ merge selection khi quét do watcher
- [x] [chk-ui] Slice 3 (ac-3): test fail rồi thêm nhãn và hoàn tác cho lô cancelled
- [x] [check-suite] Slice 4: toàn bộ test Rust xanh
- [x] [chk-build] Slice 5: tsc và vite build sạch
- [x] [chk-lint] Slice 6: clippy sạch

## Patterns to Mirror
- `src-tauri/tests/core.rs` (test sự kiện quét), `ui/tests/uifixes.test.tsx`, `ui/src/selection.ts`.

## NOT Building
- Đổi DTO, hành vi core, R24, pCloud.

## Guardrails & Invariants
- apply ngay sau `Finished` không bị `scan_running`; tương thích ngược lệnh và DTO.

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1 | chk-tauri | `cargo test -p bo_app` | focused |
| ac-2..3 | chk-ui | `npm run test` (cwd ui) | focused |
| ac-1..3 | check-suite | `cargo test` | full |
| ac-2..3 | chk-build | `npm run build` (cwd ui) | full |
| ac-1 | chk-lint | `cargo clippy --workspace --all-targets -- -D warnings` | full |
