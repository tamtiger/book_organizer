# Implementation Plan: Cứng hóa áp dụng: kiểm bản giữ bằng băm, đổi tên NFC, chủ đề trùng, trạng thái lô, tên dài

## Execution Slices

### Slice 1: Implementation & Verification
- [x] [check-1] Test cứng hóa áp dụng (ac-1..ac-7, phần lõi) (Lệnh: `cargo test -p bo_core --test apply_hardening`)
- [x] [check-2] Lệnh Tauri và DTO (ac-5, ac-6) (Lệnh: `cargo test -p bo_app`)
- [x] [check-3] Test hợp đồng giao diện và Rust (ac-5, ac-6) (Lệnh: `npm run test -- contract`)
- [x] [check-4] Toàn bộ test giao diện (ac-8) (Lệnh: `npm run test`)
- [x] [check-5] clippy không cảnh báo (ac-8) (Lệnh: `cargo clippy --workspace --all-targets -- -D warnings`)
- [x] [check-6] rustfmt (ac-8) (Lệnh: `cargo fmt --all --check`)
- [x] [check-7] Tài liệu khớp code (ac-8) (Lệnh: `python tools/check_docs.py`)
- [x] [check-8] Toàn bộ test workspace (ac-8) (Lệnh: `cargo test`)

## Patterns to Mirror
- Mirror: `settle_batch_status` và test `cancelled` ở member trước, `check_exact_dests` (chặn có lý do), `has_surviving_copy` (fail-closed), `tests/executor.rs`, `tests/rename_service.rs`.

## NOT Building
- Không làm màn hình Lịch sử hoàn chỉnh (ui-polish-a11y), không sửa L6, không đổi schema DB, không đụng member khác.

## Guardrails & Invariants
- Duy trì tính tương thích ngược 100% (Backward Compatibility).
- Tuân thủ các quy ước kiến trúc và giới hạn của dự án (AGENTS.md, .harnix/spec/guides/).

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2, ac-3, ac-4, ac-5, ac-6, ac-7 | check-1 | `cargo test -p bo_core --test apply_hardening` | focused |
| ac-5, ac-6 | check-2 | `cargo test -p bo_app` | focused |
| ac-5, ac-6 | check-3 | `npm run test -- contract` | focused |
| ac-8 | check-4 | `npm run test` | focused |
| ac-8 | check-5 | `cargo clippy --workspace --all-targets -- -D warnings` | focused |
| ac-8 | check-6 | `cargo fmt --all --check` | focused |
| ac-8 | check-7 | `python tools/check_docs.py` | focused |
| ac-8 | check-8 | `cargo test` | full |

## Premortem
- Rủi ro lớn nhất: logic sai ở biên không có test; mỗi tiêu chí có test tập trung riêng và có bộ test suite chạy lại toàn bộ.
