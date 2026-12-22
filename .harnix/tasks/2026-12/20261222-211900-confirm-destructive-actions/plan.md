# Kế hoạch: Hỏi xác nhận trước mọi thao tác xóa

## Lát thực hiện
- [x] Slice 0: sửa 9 lỗi clippy sẵn có (chỉ viết lại cú pháp và thêm type alias, không đổi hành vi), để `chk-lint` đạt được.
- [x] Slice 1: Viết `ui/tests/confirm.test.tsx` (RED): `window.confirm` trả Promise như bản Tauri, Hủy thì API không được gọi; thêm test quét `ui/src` không còn `window.confirm|prompt`.
- [x] Slice 2: Tạo `ui/src/ConfirmDialog.tsx` (xác nhận và nhập tên) trên `Modal`; thay 4 chỗ gọi ở `OrganizeScreen.tsx:243-314` và `RenameScreen.tsx:233`; chữ đặt trong `strings.ts`; sửa mock trong `organize.test.tsx`, `rename.test.tsx` theo hộp thoại mới.
- [x] Slice 3: Tạo `tools/e2e/ui_harness.mjs` (mở `tauri dev` với DB tạm, nối CDP, nạp Playwright global, luôn tắt tiến trình) và `tools/e2e/ui_confirm.mjs`.
- [x] Đóng task: chạy mọi check, chụp ảnh sau sửa, nâng phiên bản pre-release, cập nhật `CHANGELOG.md`, hỏi về commit.

## Check và tiêu chí
- `chk-1` (ac-1, ac-2, ac-3, ac-4): Test UI: hộp thoại chặn thao tác khi Hủy, cấm window.confirm/prompt; lệnh `npm --prefix ui run test -- tests/confirm.test.tsx tests/organize.test.tsx tests/rename.test.tsx`.
- `chk-2` (ac-1, ac-2, ac-3, ac-5): Chạy app thật qua CDP: Hủy không xóa gì; lệnh `node tools/e2e/ui_confirm.mjs`.
- `chk-suite` (ac-1, ac-2, ac-3, ac-4, ac-5): Toàn bộ test Rust; lệnh `cargo test`.
- `chk-ui` (ac-1, ac-2, ac-3, ac-4, ac-5): Toàn bộ test UI và kiểm tra kiểu; lệnh `bash -c "npm --prefix ui run test && npm --prefix ui run build"`.
- `chk-lint` (ac-1, ac-2, ac-3, ac-4, ac-5): Clippy và định dạng; lệnh `bash -c "cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check"`.

## Thứ tự làm
Mỗi hành vi mới: viết test đỏ trước, rồi sửa, rồi chạy test liên quan và cả bộ. Không commit khi chưa được duyệt.

## Quay lui
Hoàn nguyên commit của task; thay đổi schema (nếu có) phải kèm migration giữ dữ liệu cũ.
