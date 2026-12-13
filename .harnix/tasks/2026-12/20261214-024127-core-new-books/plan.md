# Implementation Plan: Sách mới: đánh dấu lần đầu thấy, nhớ thư mục quét, bộ lọc sách mới

## Execution Slices

### Slice 1: Implementation & Verification
- [x] [check-1] Test sách mới (ac-1..ac-4) (Lệnh: `cargo test -p bo_core --test new_books`)
- [x] [check-2] Test migration (ac-1) (Lệnh: `cargo test -p bo_core --test migration`)
- [x] [check-3] rustfmt (ac-5) (Lệnh: `cargo fmt --all --check`)
- [x] [check-4] clippy (ac-5) (Lệnh: `cargo clippy --workspace --all-targets -j 2 -- -D warnings`)
- [x] [check-5] Toàn bộ test workspace (ac-5) (Lệnh: `cargo test`)

## Patterns to Mirror
- `crates/core/tests/semantic.rs`: dựng thư viện thử bằng epub_full.

## NOT Building
- Chưa theo dõi file bị xóa hay đổi tên ngoài app (hàng cũ bị xóa, hàng mới là sách mới).

## Guardrails & Invariants
- Duy trì tính tương thích ngược 100% (Backward Compatibility).
- Tuân thủ các quy ước kiến trúc và giới hạn của dự án (AGENTS.md, .harnix/spec/guides/).

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2, ac-3, ac-4 | check-1 | `cargo test -p bo_core --test new_books` | focused |
| ac-1 | check-2 | `cargo test -p bo_core --test migration` | focused |
| ac-5 | check-3 | `cargo fmt --all --check` | focused |
| ac-5 | check-4 | `cargo clippy --workspace --all-targets -j 2 -- -D warnings` | focused |
| ac-5 | check-5 | `cargo test` | full |

## Premortem
- Rủi ro lớn nhất: logic sai ở biên không có test; mỗi tiêu chí có test tập trung riêng và có bộ test suite chạy lại toàn bộ.
