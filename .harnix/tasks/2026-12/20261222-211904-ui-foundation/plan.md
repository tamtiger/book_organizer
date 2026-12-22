# Kế hoạch: Nền UI mới và bảng xem trước di chuyển

## Lát thực hiện
- [x] Slice 1: Token và thành phần `ui/src/ui/{Button,DataTable,Pager,Badge,Toast,EmptyState,Progress}.tsx`, theo `mockups/`.
- [x] Slice 2: RED rồi sửa `MovePanel` dùng `DataTable` có cột chọn; `mover/undo.rs` ghi và dọn thư mục do lô tạo.
- [x] Slice 3: Chuyển Đổi tên, Kế hoạch sang `DataTable`; viết `tools/e2e/ui_layout.mjs` (kiểm mã màu cứng, cuộn ngang, ảnh).
- [x] Đóng task: chạy mọi check, chụp ảnh sau sửa, nâng phiên bản pre-release, cập nhật `CHANGELOG.md`, hỏi về commit.

## Check và tiêu chí
- `chk-1` (ac-3, ac-4, ac-6): Test UI: bảng dùng chung, bỏ chọn, phân trang; lệnh `npm --prefix ui run test -- tests/uifixes.test.tsx tests/rename.test.tsx tests/screens.test.tsx tests/selection.test.ts tests/theme.test.tsx`.
- `chk-2` (ac-4, ac-5): Test core: dọn thư mục rỗng khi hoàn tác; lệnh `cargo test -p bo_core --test mover --test move_service`.
- `chk-3` (ac-1, ac-2, ac-3): Chạy app thật: đo cuộn ngang, chiều cao dòng, chụp ảnh tối và sáng; lệnh `node tools/e2e/ui_layout.mjs`.
- `chk-suite` (ac-1, ac-2, ac-3, ac-4, ac-5, ac-6): Toàn bộ test Rust; lệnh `cargo test`.
- `chk-ui` (ac-1, ac-2, ac-3, ac-4, ac-5, ac-6): Toàn bộ test UI và kiểm tra kiểu; lệnh `bash -c "npm --prefix ui run test && npm --prefix ui run build"`.
- `chk-lint` (ac-1, ac-2, ac-3, ac-4, ac-5, ac-6): Clippy và định dạng; lệnh `bash -c "cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check"`.

## Thứ tự làm
Mỗi hành vi mới: viết test đỏ trước, rồi sửa, rồi chạy test liên quan và cả bộ. Không commit khi chưa được duyệt.

## Quay lui
Hoàn nguyên commit của task; thay đổi schema (nếu có) phải kèm migration giữ dữ liệu cũ.
