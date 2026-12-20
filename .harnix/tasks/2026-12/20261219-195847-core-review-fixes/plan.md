# Implementation Plan: Sửa lõi: giữ dữ liệu khi lọc đuôi, gộp gốc, so khớp Unicode, gốc offline

## Execution Slices

### Slice 1: Implementation & Verification
- [x] [check-1] Test sửa lõi: giữ dữ liệu khi lọc, gộp gốc, hoa thường Unicode, gốc offline, forget_root, lỗi quét, twin (ac-1,2,3,4,10,11) (Lệnh: `cargo test -p bo_core --test review_fixes`)
- [x] [check-2] Test áp dụng: thư mục hệ thống, trạng thái lô, hủy khi băm (ac-5,6,7) (Lệnh: `cargo test -p bo_core --test review_apply_fixes`)
- [x] [check-3] Test scan_hardening cập nhật không phụ thuộc đồng hồ và bo-cli (ac-9) (Lệnh: `cargo test -p bo_core --test scan_hardening`)
- [x] [check-4] Lệnh Tauri forget_root và watcher (ac-4) (Lệnh: `cargo test -p bo_app`)
- [x] [check-5] Hợp đồng giao diện và Rust khớp nhau (ac-4) (Lệnh: `npm run test -- contract`)
- [x] [check-6] Toàn bộ test giao diện (ac-11) (Lệnh: `npm run test`)
- [x] [check-7] clippy không cảnh báo (ac-11) (Lệnh: `cargo clippy --workspace --all-targets -- -D warnings`)
- [x] [check-8] rustfmt (ac-11) (Lệnh: `cargo fmt --all --check`)
- [x] [check-9] Tài liệu khớp code (ac-11) (Lệnh: `python tools/check_docs.py`)
- [x] [check-10] Toàn bộ test workspace (ac-11) (Lệnh: `cargo test`)

## Patterns to Mirror
- Mirror: `scanner_roots.rs`, `tests/scan_hardening.rs` và `tests/apply_hardening.rs` cho test quét và áp dụng; `Service::scan` cho dịch vụ.

## NOT Building
- Không làm nút giao diện (ui-review-fixes), không đụng L6, không băm lại bản bị xóa, không đổi schema ngoài giá trị status mới.

## Guardrails & Invariants
- Duy trì tính tương thích ngược 100% (Backward Compatibility).
- Tuân thủ các quy ước kiến trúc và giới hạn của dự án (AGENTS.md, .harnix/spec/guides/).

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-10, ac-2, ac-3, ac-4, ac-8 | check-1 | `cargo test -p bo_core --test review_fixes` | focused |
| ac-5, ac-6, ac-7 | check-2 | `cargo test -p bo_core --test review_apply_fixes` | focused |
| ac-9 | check-3 | `cargo test -p bo_core --test scan_hardening` | focused |
| ac-4 | check-4 | `cargo test -p bo_app` | focused |
| ac-4 | check-5 | `npm run test -- contract` | focused |
| ac-11 | check-6 | `npm run test` | focused |
| ac-11 | check-7 | `cargo clippy --workspace --all-targets -- -D warnings` | focused |
| ac-11 | check-8 | `cargo fmt --all --check` | focused |
| ac-11 | check-9 | `python tools/check_docs.py` | focused |
| ac-11 | check-10 | `cargo test` | full |

## Premortem
- Rủi ro lớn nhất: logic sai ở biên không có test; mỗi tiêu chí có test tập trung riêng và có bộ test suite chạy lại toàn bộ.
