# Giao diện nhóm gợi ý và độ chính xác

- **ID:** 20261214-022950-semantic-ui
- **Mode:** full
- **Epic:** 20261214-022947-v04-semantic
- **Status:** completed/finishing
- **Created:** 2026-12-14 02:29:50 +07:00
- **Updated:** 2026-12-14 02:40:38 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 4/4 met or waived |
| Required checks | 100% | 5/5 passed |
| Residual risks | 1 | r-residual: low |

## Goal

Giao diện nhóm gợi ý và độ chính xác

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `ui/src/api.ts` | modified | +6 / -0 |
| `ui/src/mockApi.ts` | modified | +6 / -0 |
| `ui/src/screens/ClusterPanel.tsx` | added | - |
| `ui/src/screens/OrganizeScreen.tsx` | modified | +15 / -0 |
| `ui/src/strings.ts` | modified | +18 / -0 |
| `ui/src/types.ts` | modified | +29 / -0 |
| `ui/tests/clusters.test.tsx` | added | - |
| `ui/tests/fakes.ts` | modified | +10 / -0 |
| `ui/tests/screens.test.tsx` | modified | +2 / -0 |

## Acceptance criteria

- [x] `ac-1` (met): Màn Phân loại có nút “Nhóm tự động” mở/ẩn bảng nhóm: mỗi nhóm hiện từ khóa, số sách, vài tên mẫu; ghi chú số sách đã xét và số bị bỏ qua.
- [x] `ac-2` (met): Đặt tên cho nhóm (gợi ý sẵn từ khóa đầu) rồi “Tạo chủ đề và gán” tạo chủ đề, gán cả nhóm, báo kết quả, tải lại nhóm và danh sách chủ đề; tên trống bị từ chối bằng tiếng Việt không gọi backend.
- [x] `ac-3` (met): Hiện độ chính xác và độ phủ đo được (hoặc giải thích chưa đủ dữ liệu); trạng thái chưa có nhóm có thông báo rõ.
- [x] `ac-4` (met): Toàn bộ test giao diện, tsc, build UI, test Rust, rustfmt và clippy đều sạch.

## Required checks

- [x] `check-1` (focused): Test giao diện nhóm tự động (ac-1..ac-3) — pass (2026-12-14 02:39:49 +07:00)
- [x] `check-2` (focused): Build giao diện (ac-4) — pass (2026-12-14 02:39:53 +07:00)
- [x] `check-3` (focused): Toàn bộ test giao diện (ac-4) — pass (2026-12-14 02:40:06 +07:00)
- [x] `check-4` (focused): rustfmt (ac-4) — pass (2026-12-14 02:40:09 +07:00)
- [x] `check-5` (full): Toàn bộ test workspace (ac-4) — pass (2026-12-14 02:40:18 +07:00)

## Decisions

- **d-cluster-in-organize** — Nhóm tự động là bảng mở/ẩn trong màn Phân loại
  - _Why:_ Cùng luồng gán chủ đề, không thêm màn mới

## Residual risks

- **r-residual** (low) — UI chưa xem bằng mắt trong Tauri; gợi ý tên nhóm từ hai từ khóa có thể thô

## Evidence

- `check-1` — pass (2026-12-14 02:39:49 +07:00): npx vitest run tests/clusters.test.tsx — exit 0
- `check-2` — pass (2026-12-14 02:39:53 +07:00): npm build — exit 0
- `check-3` — pass (2026-12-14 02:40:06 +07:00): npm test — exit 0
- `check-4` — pass (2026-12-14 02:40:09 +07:00): cargo fmt --all --check — exit 0
- `check-5` — pass (2026-12-14 02:40:18 +07:00): cargo test — exit 0
