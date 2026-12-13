# Implementation Plan: Vector nội dung cục bộ, tín hiệu ngữ nghĩa và báo cáo độ chính xác

## Execution Slices

### Slice 1: Implementation & Verification
- [x] [check-1] Test vector nội dung (ac-1) (Lệnh: `cargo test -p bo_core --test embed`)
- [x] [check-2] Test tín hiệu, gợi ý và báo cáo (ac-2..ac-4) (Lệnh: `cargo test -p bo_core --test semantic`)
- [x] [check-3] rustfmt (ac-5) (Lệnh: `cargo fmt --all --check`)
- [x] [check-4] clippy (ac-5) (Lệnh: `cargo clippy --workspace --all-targets -j 2 -- -D warnings`)
- [x] [check-5] Toàn bộ test workspace (ac-5) (Lệnh: `cargo test`)

## Patterns to Mirror
- `crates/core/src/classify.rs`: noisy-or; `tests/suggestions.rs`: dựng thư viện thử.

## NOT Building
- Không tải mô hình, không lưu vector xuống DB (tính theo yêu cầu); chưa tối ưu cho hàng chục nghìn sách (làm ở v1.0).

## Guardrails & Invariants
- Duy trì tính tương thích ngược 100% (Backward Compatibility).
- Tuân thủ các quy ước kiến trúc và giới hạn của dự án (AGENTS.md, .harnix/spec/guides/).

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1 | check-1 | `cargo test -p bo_core --test embed` | focused |
| ac-2, ac-3, ac-4 | check-2 | `cargo test -p bo_core --test semantic` | focused |
| ac-5 | check-3 | `cargo fmt --all --check` | focused |
| ac-5 | check-4 | `cargo clippy --workspace --all-targets -j 2 -- -D warnings` | focused |
| ac-5 | check-5 | `cargo test` | full |

## Premortem
- Rủi ro lớn nhất: logic sai ở biên không có test; mỗi tiêu chí có test tập trung riêng và có bộ test suite chạy lại toàn bộ.
