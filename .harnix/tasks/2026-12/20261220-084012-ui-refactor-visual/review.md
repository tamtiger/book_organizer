# Refactor giao diện UI và sửa lỗi khoảng cách bố cục

- **ID:** 20261220-084012-ui-refactor-visual
- **Mode:** lite
- **Status:** completed/finishing
- **Created:** 2026-12-20 08:40:12 +07:00
- **Updated:** 2026-12-20 09:00:27 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 3/3 met or waived |
| Required checks | 100% | 4/4 passed |
| Residual risks | 1 | r-visual-subjective: low |

## Goal

Refactor giao diện Book Organizer đẹp, nhất quán và sửa các lỗi khoảng cách/bố cục như khoảng cách giữa các input, label, fieldset, checkbox, bảng, modal, thanh hành động; giữ nguyên hành vi, theme sáng/tối và kiểm chứng bằng test, build và ảnh chụp màn hình.

## Non-goals

- Không thay đổi logic nghiệp vụ, state, luồng gọi API, DTO hay backend Rust
- Không thêm thư viện UI/CSS hoặc dependency mới
- Không đổi nội dung tiếng Việt trong strings.ts
- Không commit, branch, push hay mở pull request

## Relevant paths

- `ui/src/styles.css`
- `ui/src/App.tsx`
- `ui/src/Modal.tsx`
- `ui/src/screens/**`
- `ui/src/theme.ts`
- `.harnix/tmp/ui-check/**`

## Relevant specs

- `.harnix/spec/guides/common.md`

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `README.md` | modified | +3 / -7 |
| `ui/src/screens/RuleFields.tsx` | modified | +3 / -3 |
| `ui/src/screens/SettingsScreen.tsx` | modified | +11 / -9 |
| `ui/src/screens/ThemeSwitch.tsx` | modified | +7 / -5 |
| `ui/src/styles.css` | modified | +526 / -62 |

## Acceptance criteria

- [x] `ac-1` (met): Giao diện được refactor bằng CSS thuần với token spacing/typography/control nhất quán; sửa các lỗi khoảng cách/bố cục (input trong .row, label/form/fieldset, checkbox, select/number, header/nav, bảng, modal, thanh hành động, banner) ở cả theme sáng/tối và kích thước 900x600 lẫn 1280x800.
- [x] `ac-2` (met): Không thay đổi hành vi nghiệp vụ, logic/trạng thái, API/DTO/backend, nội dung strings hay thêm dependency; toàn bộ test giao diện và build TypeScript/Vite pass.
- [x] `ac-3` (met): App chạy được bằng npm --prefix ui run dev; ảnh chụp tất cả màn hình chính ở 1280x800 và 900x600, cả dark/light được lưu trong .harnix/tmp/ui-check/, được xem lại và các lỗi thị giác phát hiện qua ảnh đã được sửa.

## Required checks

- [x] `check-1` (focused): Test giao diện trọng tâm (uifixes, screens, polish) sau refactor — pass (2026-12-20 08:56:36 +07:00)
- [x] `check-2` (focused): Build TypeScript và Vite production — pass (2026-12-20 08:56:57 +07:00)
- [x] `check-3` (full): Toàn bộ test giao diện (Vitest) — pass (2026-12-20 08:59:11 +07:00)
- [x] `check-4` (focused): Chay UI va chup anh tat ca man hinh o 2 kich thuoc, 2 theme — pass (2026-12-20 08:58:30 +07:00)

## Decisions

- **d-lite** — Task Lite vì chỉ thay đổi CSS/markup UI, rủi ro thấp, hợp đồng rõ ràng (không đổi hành vi/API)
  - _Why:_ Phạm vi gói gọn ở ui/src, kiểm chứng bằng Vitest, Vite build và ảnh chụp màn hình
- **d-no-deps** — Dùng CSS thuần và công cụ browser/headless có sẵn để chụp ảnh, không thêm dependency vào package.json
  - _Why:_ Giữ diff gọn và không ảnh hưởng đóng gói app
- **d-single-stylesheet** — Gop toan bo thay doi giao dien trong mot lan sua styles.css va 3 file tsx nho de giu bo cuc nhat quan
  - _Why:_ Cac token spacing, control va fieldset anh huong lan nhau tren moi man hinh; tach nho de lai ghi de CSS va khoang cach khong dong deu

## Residual risks

- **r-visual-subjective** (low) — Đánh giá thẩm mỹ mang tính chủ quan; kiểm chứng dựa trên ảnh chụp và checklist bố cục

## Evidence

- `check-1` — pass (2026-12-20 08:56:36 +07:00): npm test -- uifixes screens polish — exit 0
- `check-2` — pass (2026-12-20 08:56:57 +07:00): npm build — exit 0
- skipped (2026-12-20 08:57:26 +07:00): Task contract revised at persisted replan: Scratch capture script lives in gitignored .harnix/tmp; digest covers the UI inputs under test
- `check-4` — pass (2026-12-20 08:58:30 +07:00): node .harnix/tmp/ui-check/capture.mjs — exit 0
- `check-3` — pass (2026-12-20 08:59:11 +07:00): npm test — exit 0
