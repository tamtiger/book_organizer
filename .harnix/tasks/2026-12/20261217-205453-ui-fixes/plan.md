# Implementation Plan: Sửa giao diện và test UI

## Execution Slices

- [x] [chk-ui] Slice 1 (ac-1): test fail rồi sửa B2 (watcher không reset selection)
- [x] [chk-ui] Slice 2 (ac-2): test fail rồi sửa MovePanel và RenameScreen (M6, M8)
- [x] [chk-ui] Slice 3 (ac-3): test fail rồi sửa m8 (Settings, thứ tự phản hồi, Accept high, Undo bấm đúp, rejection, ClusterPanel)
- [x] [chk-ui] Slice 4 (ac-4): nút Hủy lô + api.ts + mockApi
- [x] [chk-ui] Slice 5 (ac-5): mockApi khớp backend, focus trap/Escape/accessible name, chuỗi vào strings.ts
- [x] [chk-tools] Slice 6 (ac-6): test hợp đồng types.ts, smoke_app.py, fake timers, test_generate.py
- [x] [check-suite] Slice 7: toàn bộ test UI xanh
- [x] [chk-build] Slice 8: tsc và vite build sạch

## Patterns to Mirror
- `ui/tests/*.test.tsx` và `ui/src/mockApi.ts`: cách test và mock hiện có.

## NOT Building
- Màn hình mới, đổi DTO/backend.

## Guardrails & Invariants
- Chuỗi tiếng Việt trong `strings.ts`; không đổi chữ ký lệnh hiện có.

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1..6 | chk-ui | `npm run test` (cwd ui) | focused |
| ac-6 | chk-tools | `python -m pytest tools/fixtures/tests -q` | focused |
| ac-1..6 | check-suite | `npm run test` (cwd ui) | full |
| ac-1..6 | chk-build | `npm run build` (cwd ui) | full |
