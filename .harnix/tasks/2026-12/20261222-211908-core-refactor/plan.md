# Kế hoạch: Tách module core và bớt lặp ở lớp lệnh

## Lát thực hiện
- [x] Slice 1: Tách `topics.rs` thành `topics/{crud,assign,template,migrations}.rs`, chạy test sau mỗi bước di chuyển.
- [x] Slice 2: RED cho test đối chiếu lệnh; sửa chỗ mock lệch.
- [x] Slice 3: Viết `tools/e2e/ui_all.mjs`, chạy lại, cập nhật `CHANGELOG.md`, chốt phiên bản 1.1.0.
- [x] Đóng task: chạy mọi check, chụp ảnh sau sửa, nâng phiên bản pre-release, cập nhật `CHANGELOG.md`, hỏi về commit.

## Check và tiêu chí
- `chk-1` (ac-1): Test core sau khi tách; lệnh `cargo test -p bo_core --test topics --test suggestions --test migration --test classify --test semantic`.
- `chk-2` (ac-2): Test hợp đồng lệnh và mock; lệnh `npm --prefix ui run test -- tests/contract.test.ts tests/mockapi.test.ts`.
- `chk-3` (ac-3): Chạy toàn bộ kịch bản app thật; lệnh `node tools/e2e/ui_all.mjs`.
- `chk-suite` (ac-1, ac-2, ac-3): Toàn bộ test Rust; lệnh `cargo test`.
- `chk-ui` (ac-1, ac-2, ac-3): Toàn bộ test UI và kiểm tra kiểu; lệnh `bash -c "npm --prefix ui run test && npm --prefix ui run build"`.
- `chk-lint` (ac-1, ac-2, ac-3): Clippy và định dạng; lệnh `bash -c "cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check"`.

## Thứ tự làm
Mỗi hành vi mới: viết test đỏ trước, rồi sửa, rồi chạy test liên quan và cả bộ. Không commit khi chưa được duyệt.

## Quay lui
Hoàn nguyên commit của task; thay đổi schema (nếu có) phải kèm migration giữ dữ liệu cũ.
