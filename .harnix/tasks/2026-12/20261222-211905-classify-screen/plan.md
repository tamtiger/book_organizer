# Kế hoạch: Màn Phân loại mới theo hướng A

## Lát thực hiện
- [x] Slice 1: Bổ sung test chọn và gán còn thiếu TRƯỚC khi tách (test hồi quy xanh trên mã cũ).
- [x] Slice 2: Tách `OrganizeScreen` thành `organize/{TopicTree,BookList,ActionBar,DetailPane,useSuggestions}`, test giữ xanh.
- [x] Slice 3: RED cho phân trang, nút "Đúng", bàn phím; làm bố cục hướng A; viết `tools/e2e/ui_organize.mjs`.
- [x] Đóng task: chạy mọi check, chụp ảnh sau sửa, nâng phiên bản pre-release, cập nhật `CHANGELOG.md`, hỏi về commit.

## Check và tiêu chí
- `chk-1` (ac-2, ac-3, ac-4, ac-5): Test UI màn Phân loại; lệnh `npm --prefix ui run test -- tests/organize.test.tsx tests/newbooks.test.tsx tests/clusters.test.tsx tests/review-ui.test.tsx tests/polish.test.tsx`.
- `chk-2` (ac-1, ac-2, ac-3, ac-5): Chạy app thật: bố cục, nhận gợi ý, phân trang, bàn phím; lệnh `node tools/e2e/ui_organize.mjs`.
- `chk-suite` (ac-1, ac-2, ac-3, ac-4, ac-5): Toàn bộ test Rust; lệnh `cargo test`.
- `chk-ui` (ac-1, ac-2, ac-3, ac-4, ac-5): Toàn bộ test UI và kiểm tra kiểu; lệnh `bash -c "npm --prefix ui run test && npm --prefix ui run build"`.
- `chk-lint` (ac-1, ac-2, ac-3, ac-4, ac-5): Clippy và định dạng; lệnh `bash -c "cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check"`.

## Thứ tự làm
Mỗi hành vi mới: viết test đỏ trước, rồi sửa, rồi chạy test liên quan và cả bộ. Không commit khi chưa được duyệt.

## Quay lui
Hoàn nguyên commit của task; thay đổi schema (nếu có) phải kèm migration giữ dữ liệu cũ.
