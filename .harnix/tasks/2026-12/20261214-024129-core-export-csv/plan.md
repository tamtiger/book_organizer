# Implementation Plan: Xuất CSV danh sách gợi ý và nhóm trùng

## Execution Slices

### Slice 1: Implementation & Verification
- [x] [check-1] Test CSV và xuất (ac-1..ac-3) (Lệnh: `cargo test -p bo_core --test export`)
- [x] [check-2] Test lệnh Tauri (ac-4) (Lệnh: `cargo test -p bo_app --test core`)
- [x] [check-3] rustfmt (ac-5) (Lệnh: `cargo fmt --all --check`)
- [x] [check-4] clippy (ac-5) (Lệnh: `cargo clippy --workspace --all-targets -j 2 -- -D warnings`)
- [x] [check-5] Toàn bộ test workspace (ac-5) (Lệnh: `cargo test`)

## Patterns to Mirror
- `crates/core/tests/semantic.rs`: dựng thư viện thử.

## NOT Building
- Không xuất kế hoạch di chuyển hay đổi tên (đã có xem trước trong giao diện); không nhập CSV.

## Guardrails & Invariants
- Duy trì tính tương thích ngược 100% (Backward Compatibility).
- Tuân thủ các quy ước kiến trúc và giới hạn của dự án (AGENTS.md, .harnix/spec/guides/).

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2, ac-3 | check-1 | `cargo test -p bo_core --test export` | focused |
| ac-4 | check-2 | `cargo test -p bo_app --test core` | focused |
| ac-5 | check-3 | `cargo fmt --all --check` | focused |
| ac-5 | check-4 | `cargo clippy --workspace --all-targets -j 2 -- -D warnings` | focused |
| ac-5 | check-5 | `cargo test` | full |

## Premortem
- Rủi ro lớn nhất: logic sai ở biên không có test; mỗi tiêu chí có test tập trung riêng và có bộ test suite chạy lại toàn bộ.
