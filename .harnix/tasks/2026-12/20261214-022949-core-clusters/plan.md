# Implementation Plan: Gom cụm tự động với nhãn c-TF-IDF

## Execution Slices

### Slice 1: Implementation & Verification
- [x] [check-1] Test gom cụm (ac-1..ac-3) (Lệnh: `cargo test -p bo_core --test clusters`)
- [x] [check-2] Test lệnh Tauri (ac-4) (Lệnh: `cargo test -p bo_app --test core`)
- [x] [check-3] rustfmt (ac-5) (Lệnh: `cargo fmt --all --check`)
- [x] [check-4] clippy (ac-5) (Lệnh: `cargo clippy --workspace --all-targets -j 2 -- -D warnings`)
- [x] [check-5] Toàn bộ test workspace (ac-5) (Lệnh: `cargo test`)

## Patterns to Mirror
- `crates/core/src/embed.rs`: vector và centroid; `tests/semantic.rs`: dựng thư viện thử.

## NOT Building
- Chưa gộp hay tách nhóm ở lõi (giao diện làm bằng gán nhiều lần); không lưu nhóm xuống DB.

## Guardrails & Invariants
- Duy trì tính tương thích ngược 100% (Backward Compatibility).
- Tuân thủ các quy ước kiến trúc và giới hạn của dự án (AGENTS.md, .harnix/spec/guides/).

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2, ac-3 | check-1 | `cargo test -p bo_core --test clusters` | focused |
| ac-4 | check-2 | `cargo test -p bo_app --test core` | focused |
| ac-5 | check-3 | `cargo fmt --all --check` | focused |
| ac-5 | check-4 | `cargo clippy --workspace --all-targets -j 2 -- -D warnings` | focused |
| ac-5 | check-5 | `cargo test` | full |

## Premortem
- Rủi ro lớn nhất: logic sai ở biên không có test; mỗi tiêu chí có test tập trung riêng và có bộ test suite chạy lại toàn bộ.
