# UI xem trước lại khi kế hoạch đổi tên đã thay đổi

- **ID:** 20261217-223504-rename-plan-changed-ui
- **Mode:** lite
- **Status:** completed/finishing
- **Created:** 2026-12-17 22:35:04 +07:00
- **Updated:** 2026-12-17 22:35:36 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 1/1 met or waived |
| Required checks | 100% | 2/2 passed |

## Goal

Sau lỗi rename_plan_changed, màn Đổi tên tự xem trước lại để người dùng áp dụng được kế hoạch mới (finding 1 của review epic).

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `ui/src/screens/RenameScreen.tsx` | modified | +8 / -0 |
| `ui/tests/rename.test.tsx` | modified | +21 / -0 |

## Acceptance criteria

- [x] `ac-1` (met): Khi applyRename trả mã rename_plan_changed, RenameScreen gọi lại renamePreview và hiển thị kế hoạch mới, không để người dùng kẹt.

## Required checks

- [x] `check-suite` (full): Toàn bộ test của dự án phải xanh — pass (2026-12-17 22:35:34 +07:00)
- [x] `chk-rename-ui` (focused): Test màn Đổi tên — pass (2026-12-17 22:35:20 +07:00)

## Evidence

- `chk-rename-ui` — pass (2026-12-17 22:35:20 +07:00): npx vitest run tests/rename.test.tsx — exit 0
- `check-suite` — pass (2026-12-17 22:35:34 +07:00): npm test — exit 0
