# Kế hoạch: Gộp màn Trùng lặp và giảm báo sai

## Lát thực hiện
- [x] Slice 1: RED trong `crates/core/tests/similar.rs` với 50 ca; sửa `cluster` và `kind_of` (`similar.rs:138-241`).
- [x] Slice 2: Lệnh liệt kê và khôi phục nhóm đã bỏ qua; cảnh báo tên khác số tập ở nhóm giống hệt.
- [x] Slice 3: Gộp ba màn theo `mockups/duplicates`; sửa `setSelection({})` ở `App.tsx:155`; viết `tools/e2e/ui_duplicates.mjs`.
- [x] Đóng task: chạy mọi check, chụp ảnh sau sửa, nâng phiên bản pre-release, cập nhật `CHANGELOG.md`, hỏi về commit.

## Check và tiêu chí
- `chk-1` (ac-1, ac-3, ac-4): Test core: gom nhóm, bỏ qua và khôi phục, cảnh báo tên khác phần; lệnh `cargo test -p bo_core --test similar --test dedupe --test keep --test service`.
- `chk-2` (ac-2, ac-3, ac-4, ac-5, ac-6): Test UI màn Trùng lặp; lệnh `npm --prefix ui run test -- tests/similar.test.tsx tests/screens.test.tsx tests/flow.test.tsx`.
- `chk-3` (ac-2, ac-3, ac-6): Chạy app thật: phân trang, bỏ qua rồi khôi phục, áp dụng rồi hoàn tác; lệnh `node tools/e2e/ui_duplicates.mjs`.
- `chk-suite` (ac-1, ac-2, ac-3, ac-4, ac-5, ac-6): Toàn bộ test Rust; lệnh `cargo test`.
- `chk-ui` (ac-1, ac-2, ac-3, ac-4, ac-5, ac-6): Toàn bộ test UI và kiểm tra kiểu; lệnh `bash -c "npm --prefix ui run test && npm --prefix ui run build"`.
- `chk-lint` (ac-1, ac-2, ac-3, ac-4, ac-5, ac-6): Clippy và định dạng; lệnh `bash -c "cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check"`.

## Thứ tự làm
Mỗi hành vi mới: viết test đỏ trước, rồi sửa, rồi chạy test liên quan và cả bộ. Không commit khi chưa được duyệt.

## Quay lui
Hoàn nguyên commit của task; thay đổi schema (nếu có) phải kèm migration giữ dữ liệu cũ.
