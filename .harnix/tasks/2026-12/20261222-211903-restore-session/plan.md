# Kế hoạch: Mở lại app vẫn còn thư mục và nhóm trùng

## Lát thực hiện
- [x] Slice 1: RED trong `ui/tests/roots.test.tsx`: khởi động với DB đã có dữ liệu.
- [x] Slice 2: `ScanScreen` nạp thư mục đã quét (`Service::last_scan_roots`), `App` gọi `groups` khi khởi động.
- [x] Slice 3: Viết `tools/e2e/ui_restore.mjs`.
- [x] Đóng task: chạy mọi check, chụp ảnh sau sửa, nâng phiên bản pre-release, cập nhật `CHANGELOG.md`, hỏi về commit.

## Check và tiêu chí
- `chk-1` (ac-1, ac-2, ac-3): Test UI: nạp thư mục và nhóm khi khởi động; lệnh `npm --prefix ui run test -- tests/roots.test.tsx tests/screens.test.tsx tests/flow.test.tsx`.
- `chk-2` (ac-1, ac-3): Test core: thư mục của lần quét gần nhất; lệnh `cargo test -p bo_core --test new_books --test service`.
- `chk-3` (ac-1, ac-2): Chạy app thật: quét, đóng, mở lại; lệnh `node tools/e2e/ui_restore.mjs`.
- `chk-suite` (ac-1, ac-2, ac-3): Toàn bộ test Rust; lệnh `cargo test`.
- `chk-ui` (ac-1, ac-2, ac-3): Toàn bộ test UI và kiểm tra kiểu; lệnh `bash -c "npm --prefix ui run test && npm --prefix ui run build"`.
- `chk-lint` (ac-1, ac-2, ac-3): Clippy và định dạng; lệnh `bash -c "cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check"`.

## Thứ tự làm
Mỗi hành vi mới: viết test đỏ trước, rồi sửa, rồi chạy test liên quan và cả bộ. Không commit khi chưa được duyệt.

## Quay lui
Hoàn nguyên commit của task; thay đổi schema (nếu có) phải kèm migration giữ dữ liệu cũ.
