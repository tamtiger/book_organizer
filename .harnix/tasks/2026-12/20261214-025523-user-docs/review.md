# Tài liệu người dùng và cập nhật lộ trình

- **ID:** 20261214-025523-user-docs
- **Mode:** full
- **Epic:** 20261214-025520-v10-release
- **Status:** completed/finishing
- **Created:** 2026-12-14 02:55:23 +07:00
- **Updated:** 2026-12-14 03:12:28 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 4/4 met or waived |
| Required checks | 100% | 3/3 passed |
| Residual risks | 1 | r-residual: low |

## Goal

Tài liệu người dùng và cập nhật lộ trình

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `docs/07-roadmap.md` | modified | +6 / -0 |
| `docs/11-user-guide.md` | added | - |

## Acceptance criteria

- [x] `ac-1` (met): Có `docs/11-user-guide.md` tiếng Việt hướng dẫn cài đặt, quét, nhóm trùng, nghi trùng, phân loại (gợi ý, nhóm tự động, độ chính xác, di chuyển), đổi tên, sách mới và theo dõi, xuất CSV, lịch sử và hoàn tác, hiệu năng đo được và giới hạn đã biết (chưa ký số, không tự cập nhật, chưa OCR).
- [x] `ac-2` (met): `docs/07-roadmap.md` có mục trạng thái ghi các điểm khác kế hoạch (vector băm thay ONNX, theo dõi bằng quét định kỳ, cài đặt chưa ký số) và trỏ tới tài liệu 11.
- [x] `ac-3` (met): Số đo hiệu năng trong hướng dẫn khớp kết quả benchmark đã chạy và nêu cách chạy lại.
- [x] `ac-4` (met): Giao diện và test vẫn sạch (không đổi mã).

## Required checks

- [x] `check-1` (focused): Tài liệu hướng dẫn và lộ trình tồn tại, có các mục chính (ac-1..ac-3) — pass (2026-12-14 03:11:33 +07:00)
- [x] `check-2` (focused): Toàn bộ test giao diện (ac-4) — pass (2026-12-14 03:11:48 +07:00)
- [x] `check-3` (full): Toàn bộ test workspace (ac-4) — pass (2026-12-14 03:12:03 +07:00)

## Decisions

- **d-guide-honest-limits** — Hướng dẫn nêu rõ giới hạn đã biết
  - _Why:_ Người dùng cần biết chưa ký số, chưa OCR, chưa thử nhiều ổ vật lý thật

## Residual risks

- **r-residual** (low) — Hướng dẫn chưa có ảnh chụp màn hình; số đo hiệu năng lấy từ máy phát triển

## Evidence

- `check-1` — pass (2026-12-14 03:11:33 +07:00): grep -c ## docs/11-user-guide.md docs/07-roadmap.md — exit 0
- `check-2` — pass (2026-12-14 03:11:48 +07:00): npm test — exit 0
- `check-3` — pass (2026-12-14 03:12:03 +07:00): cargo test — exit 0
