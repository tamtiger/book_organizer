# Gom cụm tự động với nhãn c-TF-IDF

- **ID:** 20261214-022949-core-clusters
- **Mode:** full
- **Epic:** 20261214-022947-v04-semantic
- **Status:** completed/finishing
- **Created:** 2026-12-14 02:29:49 +07:00
- **Updated:** 2026-12-14 02:38:29 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 5/5 met or waived |
| Required checks | 100% | 5/5 passed |
| Residual risks | 1 | r-residual: low |

## Goal

Gom cụm tự động với nhãn c-TF-IDF

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `crates/core/src/cluster.rs` | added | - |
| `crates/core/src/embed.rs` | modified | +1 / -1 |
| `crates/core/src/lib.rs` | modified | +1 / -0 |
| `crates/core/src/service.rs` | modified | +1 / -1 |
| `crates/core/src/service_semantic.rs` | modified | +79 / -0 |
| `crates/core/tests/clusters.rs` | added | - |
| `src-tauri/src/core.rs` | modified | +12 / -3 |
| `src-tauri/src/lib.rs` | modified | +15 / -3 |
| `src-tauri/tests/core.rs` | modified | +9 / -0 |

## Acceptance criteria

- [x] `ac-1` (met): Gom cụm: `cluster` gom các tiêu đề giống nhau thành nhóm bằng vector nội dung, bỏ nhóm dưới 3 cuốn, sách rỗng hoặc lạ, nhóm lớn nhất đứng đầu, kết quả xác định và an toàn với đầu vào rỗng.
- [x] `ac-2` (met): Nhãn nhóm bằng c-TF-IDF: các từ đặc trưng nhất của nhóm (giữ dấu tiếng Việt, bỏ từ vô nghĩa, tối đa 4 từ), không dùng LLM.
- [x] `ac-3` (met): `clusters` của Service chỉ gom sách chưa có chủ đề, trả từ khóa, số lượng, vài tên mẫu và danh sách file; đặt tên nhóm bằng `add_topic` rồi `assign` thì các sách rời khỏi gợi ý gom cụm; giới hạn số sách mỗi lần và báo số bị bỏ qua; DTO camelCase.
- [x] `ac-4` (met): Lệnh Tauri `clusters` và `classification_report` hoạt động.
- [x] `ac-5` (met): Toàn bộ test Rust, rustfmt và clippy đều sạch.

## Required checks

- [x] `check-1` (focused): Test gom cụm (ac-1..ac-3) — pass (2026-12-14 02:37:32 +07:00)
- [x] `check-2` (focused): Test lệnh Tauri (ac-4) — pass (2026-12-14 02:37:35 +07:00)
- [x] `check-3` (focused): rustfmt (ac-5) — pass (2026-12-14 02:37:37 +07:00)
- [x] `check-4` (focused): clippy (ac-5) — pass (2026-12-14 02:37:40 +07:00)
- [x] `check-5` (full): Toàn bộ test workspace (ac-5) — pass (2026-12-14 02:38:11 +07:00)

## Decisions

- **d-leader-cluster** — Gom cụm kiểu leader hai lượt thay vì k-means
  - _Why:_ Không cần biết trước số nhóm, xác định theo thứ tự đầu vào, chi phí tuyến tính theo số sách x số nhóm
- **d-cluster-cap** — Mỗi lần gom tối đa 20.000 sách
  - _Why:_ Giữ thời gian chấp nhận được; phần còn lại báo rõ để gom ở lượt sau khi đã gán bớt

## Residual risks

- **r-residual** (low) — Ngưỡng gom 0.12 chỉnh theo tiêu đề thử, chưa kiểm trên kho thật; gom cụm O(sách x nhóm) giới hạn 20.000 sách mỗi lần; nhóm không lưu DB

## Evidence

- `check-1` — pass (2026-12-14 02:37:32 +07:00): cargo test -p bo_core --test clusters — exit 0
- `check-2` — pass (2026-12-14 02:37:35 +07:00): cargo test -p bo_app --test core — exit 0
- `check-3` — pass (2026-12-14 02:37:37 +07:00): cargo fmt --all --check — exit 0
- `check-4` — pass (2026-12-14 02:37:40 +07:00): cargo clippy --workspace --all-targets -j 2 -- -D warnings — exit 0
- `check-5` — pass (2026-12-14 02:38:11 +07:00): cargo test — exit 0
