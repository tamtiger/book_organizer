# Giao diện sách mới, theo dõi, xuất CSV và cài đặt

- **ID:** 20261214-024130-watch-ui
- **Mode:** full
- **Epic:** 20261214-024126-v05-watch
- **Status:** completed/finishing
- **Created:** 2026-12-14 02:41:30 +07:00
- **Updated:** 2026-12-14 02:55:01 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 5/5 met or waived |
| Required checks | 100% | 5/5 passed |
| Residual risks | 1 | r-residual: low |

## Goal

Giao diện sách mới, theo dõi, xuất CSV và cài đặt

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `ui/src/App.tsx` | modified | +2 / -0 |
| `ui/src/api.ts` | modified | +12 / -1 |
| `ui/src/mockApi.ts` | modified | +10 / -1 |
| `ui/src/screens/ExportButton.tsx` | added | - |
| `ui/src/screens/OrganizeScreen.tsx` | modified | +22 / -1 |
| `ui/src/screens/SettingsScreen.tsx` | modified | +8 / -0 |
| `ui/src/strings.ts` | modified | +15 / -0 |
| `ui/src/types.ts` | modified | +9 / -0 |
| `ui/tests/fakes.ts` | modified | +5 / -1 |
| `ui/tests/newbooks.test.tsx` | added | - |
| `ui/tests/organize.test.tsx` | modified | +4 / -3 |
| `ui/tests/rename.test.tsx` | modified | +4 / -3 |
| `ui/tests/screens.test.tsx` | modified | +5 / -2 |
| `ui/tests/settings.test.tsx` | modified | +1 / -1 |

## Acceptance criteria

- [x] `ac-1` (met): Màn Phân loại: sách mới có nhãn “mới”; ô lọc “Sách mới (n)” gửi `onlyNew`; nút “Đã xem hết sách mới” gọi `markNewReviewed`, tải lại và báo, bị khóa khi không có sách mới.
- [x] `ac-2` (met): Nút “Xuất danh sách CSV” hỏi nơi lưu (hộp thoại lưu), xuất đúng bộ lọc hiện tại và báo số dòng; hủy hộp thoại thì không làm gì; lỗi từ backend hiện bằng tiếng Việt.
- [x] `ac-3` (met): Màn Nhóm trùng có nút “Xuất nhóm trùng CSV” khi có nhóm; không có nhóm thì không hiện.
- [x] `ac-4` (met): Cài đặt có mục Theo dõi thư mục (`watchMinutes`) với ghi chú; lỗi kiểm tra từ backend hiện bằng tiếng Việt và lưu thành công báo “Đã lưu”.
- [x] `ac-5` (met): Toàn bộ test giao diện, tsc, build UI, test Rust, rustfmt đều sạch.

## Required checks

- [x] `check-1` (focused): Test giao diện sách mới, xuất CSV, theo dõi (ac-1..ac-4) — pass (2026-12-14 02:54:09 +07:00)
- [x] `check-2` (focused): Build giao diện (ac-5) — pass (2026-12-14 02:54:13 +07:00)
- [x] `check-3` (focused): Toàn bộ test giao diện (ac-5) — pass (2026-12-14 02:54:26 +07:00)
- [x] `check-4` (focused): rustfmt (ac-5) — pass (2026-12-14 02:54:28 +07:00)
- [x] `check-5` (full): Toàn bộ test workspace (ac-5) — pass (2026-12-14 02:54:40 +07:00)

## Decisions

- **d-export-where** — Nút xuất đặt ngay cạnh danh sách/nhóm thay vì màn riêng
  - _Why:_ Xuất đúng thứ người dùng đang xem và lọc

## Residual risks

- **r-residual** (low) — Giao diện chưa xem bằng mắt trong Tauri; hộp thoại lưu của Tauri chưa chạy thật; số sách mới chỉ ở màn Phân loại

## Evidence

- `check-1` — pass (2026-12-14 02:54:09 +07:00): npx vitest run tests/newbooks.test.tsx — exit 0
- `check-2` — pass (2026-12-14 02:54:13 +07:00): npm build — exit 0
- `check-3` — pass (2026-12-14 02:54:26 +07:00): npm test — exit 0
- `check-4` — pass (2026-12-14 02:54:28 +07:00): cargo fmt --all --check — exit 0
- `check-5` — pass (2026-12-14 02:54:40 +07:00): cargo test — exit 0
