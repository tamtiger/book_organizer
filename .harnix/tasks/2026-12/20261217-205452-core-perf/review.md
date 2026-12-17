# Tối ưu hiệu năng kho lớn

- **ID:** 20261217-205452-core-perf
- **Mode:** full
- **Epic:** 20261217-205449-review-v1-fixes
- **Status:** completed/finishing
- **Created:** 2026-12-17 20:54:52 +07:00
- **Updated:** 2026-12-17 21:49:55 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 3/3 met or waived |
| Required checks | 100% | 3/3 passed |

## Goal

Sửa M4, M5, m6 với số đo trước/sau bằng tests/perf.rs, không đổi kết quả phân loại.

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `crates/core/Cargo.toml` | modified | +2 / -0 |
| `crates/core/src/bookmeta.rs` | modified | +9 / -1 |
| `crates/core/src/control.rs` | modified | +4 / -0 |
| `crates/core/src/hasher.rs` | modified | +22 / -1 |
| `crates/core/src/metadata.rs` | modified | +17 / -4 |
| `crates/core/src/service.rs` | modified | +9 / -0 |
| `crates/core/src/service_classify.rs` | modified | +36 / -4 |
| `crates/core/src/service_semantic.rs` | modified | +2 / -2 |
| `crates/core/src/store.rs` | modified | +62 / -0 |
| `crates/core/tests/batch_commits.rs` | added | - |
| `crates/core/tests/embed_cache.rs` | added | - |
| `crates/core/tests/perf.rs` | modified | +44 / -0 |

## Acceptance criteria

- [x] `ac-1` (met): Ghi hash và metadata theo lô trong transaction với tối đa 1 commit mỗi 500 file (không còn 1 commit mỗi file), kết quả hash/metadata y hệt trước (M4).
- [x] `ac-2` (met): Các trang gợi ý liên tiếp và báo cáo/cụm dùng chung vector embed đã tính: lần gọi thứ hai không embed lại khi dữ liệu không đổi, và cache bị vô hiệu sau khi quét, gán chủ đề hoặc sửa metadata; kết quả phân loại y hệt (M5).
- [x] `ac-3` (met): Đọc metadata PDF chỉ đọc file từ đĩa một lần (không còn load_metadata rồi load riêng trên đường dẫn), kết quả metadata y hệt trước (m6).

## Required checks

- [x] `check-suite` (full): Toàn bộ test dự án — pass (2026-12-17 21:49:41 +07:00)
- [x] `chk-perf` (focused): Test hiệu năng và hồi quy kết quả — pass (2026-12-17 21:49:21 +07:00)
- [x] `chk-lint` (full): Clippy sạch — pass (2026-12-17 21:49:43 +07:00)

## Evidence

- skipped (2026-12-17 21:49:15 +07:00): Task contract revised at persisted replan: lopdf load_metadata và load là hai reader khác nhau, gộp thành một lần parse sẽ đổi kết quả với PDF mã hóa/hỏng; chỉ giảm I/O
- `chk-perf` — pass (2026-12-17 21:49:21 +07:00): cargo test -p bo_core --test hasher --test metadata_store --test metadata_formats --test suggestions --test semantic --test perf — exit 0
- `check-suite` — pass (2026-12-17 21:49:41 +07:00): cargo test — exit 0
- `chk-lint` — pass (2026-12-17 21:49:43 +07:00): cargo clippy --workspace --all-targets -- -D warnings — exit 0
