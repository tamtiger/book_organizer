# Implementation Plan: Hiển thị lý do và điểm ưu tiên từng bản trong nhóm trùng

## Execution Slices

- [x] [check-core] Slice 1: Viết test thất bại cho `keep::explain` và DTO; thêm `KeepDetailDto`, trường `keepDetails`, mapping từ `Group.members` + `KeepRules`, cập nhật contract Rust.
- [x] [check-ui-tests] Slice 2: Cập nhật `types.ts`, mock API, fixture `GroupDto`; hiển thị badge giải thích từng bản trong `GroupsScreen` kèm `title`/trợ năng; thêm test giao diện.
- [x] [check-ui-build] Slice 3: Build TypeScript và Vite sau thay đổi DTO/UI.
- [x] [check-capture] Slice 4: Chụp ảnh 1280x800 và 900x600, cả 2 theme, xem lại bố cục badge ở màn Nhóm trùng.
- [x] [check-suite] Slice 5: Chạy toàn bộ test Rust workspace.

## Patterns to Mirror
- `crates/core/src/keep.rs` và `crates/core/tests/keep.rs`: xếp hạng và lý do giữ.
- `crates/core/src/service/dto.rs`, `service/map.rs`, `crates/core/tests/contract.rs`: DTO camelCase và test hợp đồng.
- `ui/src/screens/GroupsScreen.tsx`, `ui/tests/screens.test.tsx`, `ui/tests/flow.test.tsx`: hiển thị nhóm và thao tác từng bản.

## NOT Building
- Không thêm chi tiết giải thích cho màn Nghi trùng hoặc lịch sử.
- Không lưu breakdown vào DB, không đổi API Tauri command hay schema.

## Guardrails & Invariants
- Giữ nguyên thứ tự `members` và `keepIndex` như hiện tại; `keepDetails` phải tương ứng đúng member id.
- Giữ nguyên văn bản/nút hiện có để không phá test trợ năng; badge mới có title/label rõ ràng.
- Không tràn ngang ở 900x600; badge dài được phép xuống dòng hoặc rút gọn.

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2 | check-core | `cargo test -p bo_core --test keep --test dedupe --test service` | focused |
| ac-1, ac-2, ac-3 | check-ui-tests | `npm run test -- groups contract screens` | focused |
| ac-3 | check-ui-build | `npm run build` | focused |
| ac-2, ac-3 | check-capture | `node .harnix/tmp/ui-check/capture.mjs` | focused |
| ac-1, ac-2, ac-3 | check-suite | `cargo test` | full |
