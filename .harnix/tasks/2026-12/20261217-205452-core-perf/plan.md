# Implementation Plan: Tối ưu hiệu năng kho lớn

## Execution Slices

- [x] [chk-perf] Slice 1 (ac-1): đo baseline, test fail rồi gộp ghi hash/metadata vào transaction theo lô; đo lại
- [x] [chk-perf] Slice 2 (ac-2): test fail rồi thêm cache vector embed với vô hiệu hóa đúng
- [x] [chk-perf] Slice 3 (ac-3): parse PDF một lần, kết quả metadata y hệt
- [x] [check-suite] Slice 4: toàn bộ test dự án xanh
- [x] [chk-lint] Slice 5: clippy sạch

## Patterns to Mirror
- `crates/core/tests/perf.rs`: cách đo hiện có; `scanner.rs` (commit theo lô COMMIT_EVERY).

## NOT Building
- Đổi thuật toán, DTO, UI.

## Guardrails & Invariants
- Kết quả hash/phân loại/gom cụm không đổi; không mất nhật ký undo.

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1..3 | chk-perf | `cargo test -p bo_core --test hasher --test metadata_store --test metadata_formats --test suggestions --test semantic --test perf` | focused |
| ac-1..3 | check-suite | `cargo test` | full |
| ac-1..3 | chk-lint | `cargo clippy --workspace --all-targets -- -D warnings` | full |
