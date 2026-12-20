# Implementation Plan: Phân trang và áp dụng từng trang nhóm trùng, danh sách gọn nhiều màu

## Execution Slices

- [x] [check-ui-tests] Slice 1: Viết test UI cho Trang trước/Sau, Áp dụng trang này (preview + modal + apply chỉ selection trang hiện tại, bỏ nhóm đã xử lý, giữ nhóm trang khác), rồi cập nhật `GroupsScreen.tsx`, `App.tsx`, `strings.ts`, `styles.css` và test cũ sang phân trang thật.
- [x] [check-ui-build] Slice 2: Build TypeScript và Vite.
- [x] [check-capture] Slice 3: Chụp ảnh 1280x800 và 900x600, cả 2 theme, xem lại màn Nhóm trùng (gọn, nhiều màu, không tràn ngang).
- [x] [check-suite] Slice 4: Chạy toàn bộ test Rust workspace.

## Patterns to Mirror
- `ui/src/screens/GroupsScreen.tsx`, `ui/src/App.tsx`: luồng groups/selection/needsRescan hiện có.
- `ui/src/screens/RenameScreen.tsx`, `PlanScreen.tsx`: pattern Modal xác nhận, `data-autofocus` cho Hủy, preview rồi apply.
- `ui/src/styles.css`: token màu theme hiện có, badge, group card.
- `ui/tests/screens.test.tsx`: helper `fakeApi`, `toGroups` và kiểm tra selection/apply.

## NOT Building
- Không thêm backend endpoint xóa nhóm/refresh groups; không đổi DTO.
- Không tự động quét lại sau khi áp dụng trang.
- Không làm lại màn Kế hoạch hay thay đổi hành vi nút "Xem kế hoạch".

## Guardrails & Invariants
- Nút Áp dụng trang bị khóa khi đang tải/áp dụng hoặc khi trang hiện tại không có bản nào được tick.
- `preview` phải thành công và người dùng bấm xác nhận trong modal trước khi gọi `apply`.
- Khi kết quả `done < tổng file gửi` hoặc có `skipped/failed/blocked/cancelled`, không bỏ nhóm cục bộ và đặt `needsRescan` để người dùng quét lại.
- Không gọi `apply` cho nhóm ngoài trang hiện tại; selection toàn cục của nhóm trang khác giữ nguyên.
- Mọi text/nút cũ vẫn đủ accessible name; test hiện có về đường dẫn ngắn, badge, tìm kiếm phải tiếp tục pass sau khi cập nhật theo phân trang thật.

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2, ac-3 | check-ui-tests | `npm run test -- groups screens uifixes flow contract` | focused |
| ac-3 | check-ui-build | `npm run build` | focused |
| ac-1, ac-2, ac-3 | check-capture | `node .harnix/tmp/ui-check/capture.mjs` | focused |
| ac-3 | check-suite | `cargo test` | full |
