# Implementation Plan: Thêm nút mở file và mở thư mục trong nhóm trùng

## Execution Slices

- [x] [check-core] Slice 1: Thêm `Core::open_file_with`/`open_file` + `ShellExecuteW` trong `src-tauri` (dependency `windows-sys` feature `Win32_UI_Shell`), lệnh Tauri `open_file`, test Rust trong `src-tauri/tests/core.rs`.
- [x] [check-ui-tests] Slice 2: Thêm `openFile` vào `ui/src/api.ts`, mock/fake; thêm nút Mở file/Mở thư mục vào `GroupsScreen.tsx` + chuỗi + CSS; test UI gọi đúng path/lỗi.
- [x] [check-ui-build] Slice 3: Build TypeScript và Vite.
- [x] [check-capture] Slice 4: Chụp ảnh 1280x800 và 900x600, cả 2 theme, xem lại bố cục nút mới.
- [x] [check-suite] Slice 5: Chạy toàn bộ test Rust workspace.

## Patterns to Mirror
- `src-tauri/src/core.rs` (`reveal_with`/`explorer_select`) và `src-tauri/tests/core.rs`: injectable launcher, kiểm tra path đã quét/tồn tại/an toàn.
- `src-tauri/src/lib.rs`: đăng ký command `reveal` để thêm `open_file`.
- `ui/src/api.ts`, `ui/src/mockApi.ts`, `ui/tests/fakes.ts`: mẫu thêm method API và ghi nhận call trong test.
- `ui/src/screens/GroupsScreen.tsx`, `ui/tests/screens.test.tsx`: nút thao tác từng bản và test bằng `getByRole`.

## NOT Building
- Không thêm chức năng mở file trong các màn khác (Similar đã có Mở thư mục; có thể dùng lại reveal).
- Không thay đổi API nhóm trùng/keep hay thêm cấu hình.

## Guardrails & Invariants
- `open_file_with` phải gọi `reveal_target` trước khi launch; không launch nếu path lạ, thiếu file hoặc chứa dấu `"`.
- Không dùng shell; test xác nhận launch không xảy ra với path không hợp lệ.
- Nút mới nằm trong dòng bản, không làm lệch checkbox/label Giữ bản này; lỗi API phải đi qua `onError`.
- Giữ nguyên toàn bộ accessible name/test hiện có và không tràn ngang ở 900x600.

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-2 | check-core | `cargo test -p bo_app --test core` | focused |
| ac-1, ac-2, ac-3 | check-ui-tests | `npm run test -- groups screens contract` | focused |
| ac-3 | check-ui-build | `npm run build` | focused |
| ac-1, ac-3 | check-capture | `node .harnix/tmp/ui-check/capture.mjs` | focused |
| ac-1, ac-2, ac-3 | check-suite | `cargo test` | full |
