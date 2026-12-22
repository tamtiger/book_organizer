# Kế hoạch: Lịch sử, tiến độ quét và Cài đặt dễ hiểu

## Lát thực hiện
- [x] Slice 1: RED cho loại lô (hiện `MIN(kind)` ở `service/mod.rs:388-426` không phân biệt đổi tên), chi tiết lô.
- [x] Slice 2: Thêm tổng số vào sự kiện quét; kiểm đường dẫn khi thêm; ô nhập thư mục ưu tiên.
- [x] Slice 3: Viết `tools/e2e/ui_history.mjs`.
- [x] Đóng task: chạy mọi check, chụp ảnh sau sửa, nâng phiên bản pre-release, cập nhật `CHANGELOG.md`, hỏi về commit.

## Check và tiêu chí
- `chk-1` (ac-1, ac-2, ac-3): Test core: loại lô, chi tiết lô, tiến độ; lệnh `cargo test -p bo_core --test service --test store --test scanner`.
- `chk-2` (ac-1, ac-2, ac-4, ac-5): Test UI Lịch sử, Quét, Cài đặt; lệnh `npm --prefix ui run test -- tests/screens.test.tsx tests/settings.test.tsx tests/roots.test.tsx tests/contract.test.ts`.
- `chk-3` (ac-1, ac-2, ac-3, ac-4, ac-5): Chạy app thật: lịch sử, tiến độ, đường dẫn sai, thư mục ưu tiên; lệnh `node tools/e2e/ui_history.mjs`.
- `chk-suite` (ac-1, ac-2, ac-3, ac-4, ac-5): Toàn bộ test Rust; lệnh `cargo test`.
- `chk-ui` (ac-1, ac-2, ac-3, ac-4, ac-5): Toàn bộ test UI và kiểm tra kiểu; lệnh `bash -c "npm --prefix ui run test && npm --prefix ui run build"`.
- `chk-lint` (ac-1, ac-2, ac-3, ac-4, ac-5): Clippy và định dạng; lệnh `bash -c "cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check"`.

## Thứ tự làm
Mỗi hành vi mới: viết test đỏ trước, rồi sửa, rồi chạy test liên quan và cả bộ. Không commit khi chưa được duyệt.

## Quay lui
Hoàn nguyên commit của task; thay đổi schema (nếu có) phải kèm migration giữ dữ liệu cũ.
