# Kế hoạch: Phân loại trung thực: gợi ý thay vì tự gán

## Lát thực hiện
- [x] Slice 1: RED trong `crates/core/tests/topics.rs`, `suggestions.rs`, `migration.rs`: hành vi mới của `apply_template`, trường `source` trong DTO, báo cáo chỉ đếm `manual`.
- [x] Slice 2: Sửa `topics.rs:apply_template`, thêm thao tác gán gợi ý theo lô và hoàn tác lô; `suggest.rs:68` trả lý do theo `source`; `service_semantic.rs:117` lọc `manual`; cập nhật `types.ts`, `mockApi.ts`.
- [x] Slice 3: Dựng fixture ca sai trong `classify.rs` test; lần ra nguyên nhân từng ca (giả thuyết: khớp bỏ dấu và tiêu đề metadata rác) rồi chỉnh.
- [x] Slice 4: Cập nhật `docs/05-classification.md`, `docs/11-user-guide.md`; viết `tools/e2e/ui_classify.mjs`.
- [x] Đóng task: chạy mọi check, chụp ảnh sau sửa, nâng phiên bản pre-release, cập nhật `CHANGELOG.md`, hỏi về commit.

## Check và tiêu chí
- `chk-1` (ac-1, ac-2, ac-3, ac-4, ac-5): Test core: bộ mẫu không tự gán, hoàn tác, nguồn gán, độ chính xác, migration; lệnh `cargo test -p bo_core --test topics --test suggestions --test migration --test semantic`.
- `chk-2` (ac-6): Test core: ca gợi ý sai; lệnh `cargo test -p bo_core --test classify`.
- `chk-3` (ac-1, ac-2, ac-3, ac-4): Test UI và hợp đồng DTO cho nguồn gán; lệnh `npm --prefix ui run test -- tests/organize.test.tsx tests/clusters.test.tsx tests/contract.test.ts`.
- `chk-4` (ac-1, ac-2, ac-3, ac-4): Chạy app thật: bộ mẫu rồi gán gợi ý rồi hoàn tác; lệnh `node tools/e2e/ui_classify.mjs`.
- `chk-suite` (ac-1, ac-2, ac-3, ac-4, ac-5, ac-6): Toàn bộ test Rust; lệnh `cargo test`.
- `chk-ui` (ac-1, ac-2, ac-3, ac-4, ac-5, ac-6): Toàn bộ test UI và kiểm tra kiểu; lệnh `bash -c "npm --prefix ui run test && npm --prefix ui run build"`.
- `chk-lint` (ac-1, ac-2, ac-3, ac-4, ac-5, ac-6): Clippy và định dạng; lệnh `bash -c "cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check"`.

## Thứ tự làm
Mỗi hành vi mới: viết test đỏ trước, rồi sửa, rồi chạy test liên quan và cả bộ. Không commit khi chưa được duyệt.

## Quay lui
Hoàn nguyên commit của task; thay đổi schema (nếu có) phải kèm migration giữ dữ liệu cũ.
