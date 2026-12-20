# Implementation Plan: Tối ưu hiển thị danh sách nhóm trùng

## Execution Slices

- [x] [check-ui-tests] Slice 1: Thêm test UI cho tìm kiếm/lọc, phân trang/tải theo lô, thu gọn/mở rộng nhóm, rút gọn đường dẫn dài và tổng quan; cập nhật `GroupsScreen.tsx`, `strings.ts`, `styles.css` để pass.
- [x] [check-ui-build] Slice 2: Build TypeScript và Vite.
- [x] [check-capture] Slice 3: Chụp ảnh 1280x800 và 900x600, cả 2 theme, xem lại màn Nhóm trùng.
- [x] [check-suite] Slice 4: Chạy toàn bộ test Rust workspace.

## Patterns to Mirror
- `ui/src/screens/GroupsScreen.tsx` và `ui/tests/screens.test.tsx`: cấu trúc nhóm, checkbox và test UI.
- `ui/src/screens/RenameScreen.tsx`: mẫu phân trang "Hiện thêm dòng" bằng state giới hạn.
- `ui/src/styles.css`: token spacing/badge/group card hiện có.

## NOT Building
- Không thêm virtual scrolling hay thư viện UI mới.
- Không đổi DTO/backend, không thêm bộ lọc theo tiêu chí backend.

## Guardrails & Invariants
- `selection` và `markedCount`/`estimateReclaim` tiếp tục tính trên toàn bộ groups.
- Các test hiện có dùng đường dẫn ngắn phải tiếp tục thấy nguyên text đường dẫn cũ.
- Không làm hỏng accessible name của checkbox/nút hiện có; nút thu gọn có aria-expanded và nhãn rõ ràng.

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2, ac-3 | check-ui-tests | `npm run test -- groups screens uifixes flow contract` | focused |
| ac-3 | check-ui-build | `npm run build` | focused |
| ac-1, ac-2, ac-3 | check-capture | `node .harnix/tmp/ui-check/capture.mjs` | focused |
| ac-3 | check-suite | `cargo test` | full |
