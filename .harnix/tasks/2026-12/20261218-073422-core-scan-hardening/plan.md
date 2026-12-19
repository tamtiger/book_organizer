# Implementation Plan: Cứng hóa quét: lọc đuôi file, gộp thư mục gốc chồng nhau, thư mục offline, tốc độ quét

## Execution Slices

### Slice 1: Implementation & Verification
- [x] [check-1] Test cứng hóa quét: lọc đuôi, gộp gốc, chỉ mục, gốc offline, lỗi quét (ac-1..ac-5) (Lệnh: `cargo test -p bo_core --test scan_hardening`)
- [x] [check-2] Lệnh Tauri scan_errors và DTO (ac-6) (Lệnh: `cargo test -p bo_app`)
- [x] [check-3] Test hợp đồng giao diện và Rust khớp nhau (ac-6) (Lệnh: `npm run test -- contract`)
- [x] [check-4] Toàn bộ test giao diện (ac-7) (Lệnh: `npm run test`)
- [x] [check-5] clippy không cảnh báo (ac-7) (Lệnh: `cargo clippy --workspace --all-targets -- -D warnings`)
- [x] [check-6] rustfmt (ac-7) (Lệnh: `cargo fmt --all --check`)
- [x] [check-7] Tài liệu khớp code (ac-7) (Lệnh: `python tools/check_docs.py`)
- [x] [check-8] Toàn bộ test workspace (ac-7) (Lệnh: `cargo test`)

## Patterns to Mirror
- Mirror: `ScanOptions`/`Settings` (serde default + validate), `check_exact_dests` (chặn có lý do), `tests/scanner.rs` và `tests/perf.rs` cho test quét và đo thời gian.

## NOT Building
- Không làm màn hình hiển thị (ui-polish-a11y), không đổi schema DB ngoài dữ liệu hiện có, không thêm lệnh `bo-cli groups/export`, không đụng member core-apply-hardening.

## Guardrails & Invariants
- Duy trì tính tương thích ngược 100% (Backward Compatibility).
- Tuân thủ các quy ước kiến trúc và giới hạn của dự án (AGENTS.md, .harnix/spec/guides/).

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2, ac-3, ac-4, ac-5 | check-1 | `cargo test -p bo_core --test scan_hardening` | focused |
| ac-6 | check-2 | `cargo test -p bo_app` | focused |
| ac-6 | check-3 | `npm run test -- contract` | focused |
| ac-7 | check-4 | `npm run test` | focused |
| ac-7 | check-5 | `cargo clippy --workspace --all-targets -- -D warnings` | focused |
| ac-7 | check-6 | `cargo fmt --all --check` | focused |
| ac-7 | check-7 | `python tools/check_docs.py` | focused |
| ac-7 | check-8 | `cargo test` | full |

## Premortem
- Rủi ro lớn nhất: logic sai ở biên không có test; mỗi tiêu chí có test tập trung riêng và có bộ test suite chạy lại toàn bộ.
