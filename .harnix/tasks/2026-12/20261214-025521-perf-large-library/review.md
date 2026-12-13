# Đo hiệu năng kho 50.000 sách và tối ưu điểm nghẽn

- **ID:** 20261214-025521-perf-large-library
- **Mode:** full
- **Epic:** 20261214-025520-v10-release
- **Status:** completed/finishing
- **Created:** 2026-12-14 02:55:21 +07:00
- **Updated:** 2026-12-14 03:02:01 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 5/5 met or waived |
| Required checks | 100% | 5/5 passed |
| Residual risks | 1 | r-residual: low |

## Goal

Đo hiệu năng kho 50.000 sách và tối ưu điểm nghẽn

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `crates/core/src/cluster.rs` | modified | +99 / -48 |
| `crates/core/src/service_semantic.rs` | modified | +1 / -1 |
| `crates/core/tests/perf.rs` | added | - |

## Acceptance criteria

- [x] `ac-1` (met): Có benchmark kho lớn (`tests/perf.rs`, chạy bằng `--ignored` ở chế độ release, số sách chỉnh bằng `BO_BENCH_FILES`) đo gợi ý, gom cụm, báo cáo độ chính xác, nghi trùng và nhóm trùng trên 50.000 sách nạp thẳng vào DB, kèm ca xấu nhất là tiêu đề gần như khác nhau hoàn toàn.
- [x] `ac-2` (met): Gom cụm dùng chỉ mục đảo (không so từng sách với mọi tâm nhóm): 20.000 tiêu đề khác nhau gom dưới 2 giây ở bản release (trước tối ưu 8,7 giây); kết quả gom vẫn đúng ở các test hiện có; giới hạn mỗi lần gom nâng lên 50.000 sách.
- [x] `ac-3` (met): Test bảo vệ trong bộ test thường kiểm tra thời gian phân tích tăng gần tuyến tính (không bậc hai) khi số sách tăng 4 lần.
- [x] `ac-4` (met): Số đo 50.000 sách ở bản release: một trang gợi ý, gom cụm, báo cáo, nghi trùng đều dưới 1 giây (xác minh bằng benchmark và ghi vào tài liệu người dùng).
- [x] `ac-5` (met): Toàn bộ test Rust, rustfmt và clippy đều sạch.

## Required checks

- [x] `check-1` (focused): Test gom cụm và độ tuyến tính (ac-2, ac-3) — pass (2026-12-14 03:00:19 +07:00)
- [x] `check-2` (focused): Benchmark release kho 50.000 sách (ac-1, ac-4) — pass (2026-12-14 03:00:34 +07:00)
- [x] `check-3` (focused): rustfmt (ac-5) — pass (2026-12-14 03:00:37 +07:00)
- [x] `check-4` (focused): clippy (ac-5) — pass (2026-12-14 03:00:48 +07:00)
- [x] `check-5` (full): Toàn bộ test workspace (ac-5) — pass (2026-12-14 03:01:38 +07:00)

## Decisions

- **d-inverted-index** — Gom cụm bằng chỉ mục đảo trên các tâm nhóm
  - _Why:_ Chi phí theo số từ chung thay vì số sách x số nhóm; chính xác như cosine đầy đủ
- **d-bench-direct-db** — Benchmark nạp hàng trực tiếp vào DB thay vì tạo 50.000 file thật
  - _Why:_ Đo phần phân tích nhanh và lặp lại được; quét và băm file đã có đo riêng ở v0.1/v0.2

## Residual risks

- **r-residual** (low) — Chưa đo quét/băm 50.000 file thật trên đĩa và HDD rời (cần máy người dùng); mỗi lần mở trang gợi ý vẫn tính lại vector (~0,4 giây ở 50.000 sách)

## Evidence

- `check-1` — pass (2026-12-14 03:00:19 +07:00): cargo test -p bo_core --test clusters --test perf — exit 0
- `check-2` — pass (2026-12-14 03:00:34 +07:00): cargo test --release -p bo_core --test perf -- --ignored — exit 0
- `check-3` — pass (2026-12-14 03:00:37 +07:00): cargo fmt --all --check — exit 0
- `check-4` — pass (2026-12-14 03:00:48 +07:00): cargo clippy --workspace --all-targets -j 2 -- -D warnings — exit 0
- `check-5` — pass (2026-12-14 03:01:38 +07:00): cargo test — exit 0
