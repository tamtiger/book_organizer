# Kế hoạch: Đổi tên không chọn sẵn tên đáng ngờ

## Lát thực hiện
- [x] Slice 1: RED trong `crates/core/tests/rename_service.rs` với bộ tên lỗi thật đã ẩn danh.
- [x] Slice 2: Thêm cờ độ tin cậy vào `RenameRowDto` (cạnh `render_template`, `rename.rs:239`); UI bỏ chọn và lọc.
- [x] Slice 3: Sửa số đếm hoàn tác và thông báo gỡ gán; viết `tools/e2e/ui_rename.mjs`.
- [x] Đóng task: chạy mọi check, chụp ảnh sau sửa, nâng phiên bản pre-release, cập nhật `CHANGELOG.md`, hỏi về commit.

## Check và tiêu chí
- `chk-1` (ac-1, ac-3): Test core: chấm độ tin cậy tên mới và đếm khi hoàn tác; lệnh `cargo test -p bo_core --test rename --test rename_service --test rename_apply`.
- `chk-2` (ac-2, ac-3): Test UI: chọn sẵn, lọc dòng cần xem, thông báo; lệnh `npm --prefix ui run test -- tests/rename.test.tsx tests/organize.test.tsx tests/contract.test.ts`.
- `chk-3` (ac-1, ac-2): Chạy app thật: xem trước mẫu chuẩn trên tên rác; lệnh `node tools/e2e/ui_rename.mjs`.
- `chk-suite` (ac-1, ac-2, ac-3): Toàn bộ test Rust; lệnh `cargo test`.
- `chk-ui` (ac-1, ac-2, ac-3): Toàn bộ test UI và kiểm tra kiểu; lệnh `bash -c "npm --prefix ui run test && npm --prefix ui run build"`.
- `chk-lint` (ac-1, ac-2, ac-3): Clippy và định dạng; lệnh `bash -c "cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check"`.

## Thứ tự làm
Mỗi hành vi mới: viết test đỏ trước, rồi sửa, rồi chạy test liên quan và cả bộ. Không commit khi chưa được duyệt.

## Quay lui
Hoàn nguyên commit của task; thay đổi schema (nếu có) phải kèm migration giữ dữ liệu cũ.
