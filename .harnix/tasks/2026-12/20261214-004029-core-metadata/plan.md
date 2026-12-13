# Implementation Plan: Trích metadata, phát hiện PDF scan và thumbnail

## Execution Slices

### Slice 1: Implementation & Verification
- [x] [check-1] Nhận diện định dạng, đọc metadata, độ bền, PDF scan/thumbnail, đoán từ tên (ac-1..ac-5) (Lệnh: `cargo test -p bo_core --test metadata_formats --test metadata_names`)
- [x] [check-2] Bảng book_meta, extract_pending, dịch vụ, meta_score trong quy tắc giữ (ac-6, ac-7) (Lệnh: `cargo test -p bo_core --test metadata_store --test dedupe --test service --test contract --test migration`)
- [x] [check-3] rustfmt (ac-8) (Lệnh: `cargo fmt --all --check`)
- [x] [check-4] Test giao diện (ac-8) (Lệnh: `npm test`)
- [x] [check-5] Toàn bộ test workspace (ac-8) (Lệnh: `cargo test`)

## Patterns to Mirror
- `spikes/s1-metadata/src/lib.rs` và `tests/formats.rs` (đã chạy trên file thật): chuyển nguyên logic đọc EPUB/PDF/MOBI và bộ dựng file tổng hợp; `crates/core/src/hasher.rs`: kiểu bước xử lý theo lô có hủy và bộ nhớ đệm theo size/mtime.

## NOT Building
- Không dựng trang PDF có text (pdfium), không OCR, không tra ISBN trực tuyến, không phân loại (task sau), không giao diện (task sau).

## Guardrails & Invariants
- Duy trì tính tương thích ngược 100% (Backward Compatibility).
- Tuân thủ các quy ước kiến trúc và giới hạn của dự án (AGENTS.md, .harnix/spec/guides/).

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2, ac-3, ac-4, ac-5 | check-1 | `cargo test -p bo_core --test metadata_formats --test metadata_names` | focused |
| ac-6, ac-7 | check-2 | `cargo test -p bo_core --test metadata_store --test dedupe --test service --test contract --test migration` | focused |
| ac-8 | check-3 | `cargo fmt --all --check` | focused |
| ac-8 | check-4 | `npm test` | focused |
| ac-8 | check-5 | `cargo test` | full |

## Premortem
- Rủi ro lớn nhất: logic sai ở biên không có test; mỗi tiêu chí có test tập trung riêng và có bộ test suite chạy lại toàn bộ.
