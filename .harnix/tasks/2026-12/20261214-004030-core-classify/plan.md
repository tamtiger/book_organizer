# Implementation Plan: Cây chủ đề, đề xuất phân loại và quy tắc học

## Execution Slices

### Slice 1: Implementation & Verification
- [x] [check-1] Chủ đề, tín hiệu, mức tin cậy, quy tắc học, gán tay (ac-1..ac-5) (Lệnh: `cargo test -p bo_core --test classify --test topics`)
- [x] [check-2] Danh sách đề xuất, thumbnail, hợp đồng, migration (ac-6, ac-7) (Lệnh: `cargo test -p bo_core --test suggestions --test contract --test migration`)
- [x] [check-3] rustfmt (ac-8) (Lệnh: `cargo fmt --all --check`)
- [x] [check-4] Test giao diện (ac-8) (Lệnh: `npm test`)
- [x] [check-5] Toàn bộ test workspace (ac-8) (Lệnh: `cargo test`)

## Patterns to Mirror
- `crates/core/src/similar.rs` và `normalize.rs`: hàm thuần có test xác định, chuẩn hóa tên bỏ dấu; `crates/core/src/settings.rs`: lưu/validate cài đặt; `service.rs`: DTO camelCase và mã lỗi tiếng Việt không chứa đường dẫn.

## NOT Building
- Không dùng embeddings hay gom cụm (v0.4), không di chuyển file (task sau), không giao diện (task sau), không tra ISBN trực tuyến.

## Guardrails & Invariants
- Duy trì tính tương thích ngược 100% (Backward Compatibility).
- Tuân thủ các quy ước kiến trúc và giới hạn của dự án (AGENTS.md, .harnix/spec/guides/).

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2, ac-3, ac-4, ac-5 | check-1 | `cargo test -p bo_core --test classify --test topics` | focused |
| ac-6, ac-7 | check-2 | `cargo test -p bo_core --test suggestions --test contract --test migration` | focused |
| ac-8 | check-3 | `cargo fmt --all --check` | focused |
| ac-8 | check-4 | `npm test` | focused |
| ac-8 | check-5 | `cargo test` | full |

## Premortem
- Rủi ro lớn nhất: logic sai ở biên không có test; mỗi tiêu chí có test tập trung riêng và có bộ test suite chạy lại toàn bộ.
