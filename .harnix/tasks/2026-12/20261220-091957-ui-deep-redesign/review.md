# Thiết kế lại giao diện sâu hơn với sidebar và icon

- **ID:** 20261220-091957-ui-deep-redesign
- **Mode:** lite
- **Status:** completed/finishing
- **Created:** 2026-12-20 09:19:57 +07:00
- **Updated:** 2026-12-20 09:27:44 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 3/3 met or waived |
| Required checks | 100% | 4/4 passed |
| Residual risks | 1 | r-visual-subjective: low |

## Goal

Thiết kế lại giao diện Book Organizer rõ nét hơn: sidebar dọc kèm icon, vùng nội dung chính rộng rãi, panel/stat/card/bảng/modal có điểm nhấn thị giác, responsive ở 900x600; giữ nguyên hành vi, theme sáng/tối, strings và không thêm dependency.

## Non-goals

- Không thay đổi logic nghiệp vụ, state, API/DTO hay backend Rust
- Không thêm thư viện UI/CSS hoặc dependency mới
- Không đổi nội dung tiếng Việt trong strings.ts
- Không commit, branch, push hay mở pull request

## Relevant paths

- `ui/src/styles.css`
- `ui/src/App.tsx`
- `ui/src/icons.tsx`
- `ui/src/screens/**`
- `.harnix/tmp/ui-check/**`

## Relevant specs

- `.harnix/spec/guides/common.md`

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `README.md` | modified | +3 / -7 |
| `ui/src/App.tsx` | modified | +23 / -12 |
| `ui/src/icons.tsx` | added | - |
| `ui/src/screens/RuleFields.tsx` | modified | +3 / -3 |
| `ui/src/screens/ScanScreen.tsx` | modified | +50 / -48 |
| `ui/src/screens/SettingsScreen.tsx` | modified | +11 / -9 |
| `ui/src/screens/ThemeSwitch.tsx` | modified | +7 / -5 |
| `ui/src/styles.css` | modified | +631 / -62 |

## Acceptance criteria

- [x] `ac-1` (met): Giao diện có sidebar dọc kèm icon cho 8 mục điều hướng, vùng nội dung chính căn giữa, điểm nhấn thị giác ở tiêu đề/panel/card/bảng/modal/nút chính; ở 900x600 sidebar chuyển thành thanh điều hướng ngang gọn và không tràn ngang.
- [x] `ac-2` (met): Không thay đổi hành vi nghiệp vụ, logic/trạng thái, API/DTO/backend, nội dung strings hay thêm dependency; toàn bộ test giao diện và build TypeScript/Vite pass.
- [x] `ac-3` (met): Ảnh chụp tất cả màn hình chính ở 1280x800 và 900x600, cả dark/light được lưu trong .harnix/tmp/ui-check/, được xem lại và các lỗi thị giác phát hiện qua ảnh đã được sửa.

## Required checks

- [x] `check-1` (focused): Test giao diện trọng tâm (uifixes, screens, polish) sau redesign — pass (2026-12-20 09:25:53 +07:00)
- [x] `check-2` (focused): Build TypeScript và Vite production — pass (2026-12-20 09:26:03 +07:00)
- [x] `check-3` (full): Toàn bộ test giao diện (Vitest) — pass (2026-12-20 09:27:02 +07:00)
- [x] `check-4` (focused): Chạy UI và chụp ảnh tất cả màn hình ở 2 kích thước, 2 theme — pass (2026-12-20 09:26:38 +07:00)

## Decisions

- **d-lite** — Task Lite vì chỉ thay đổi CSS/markup/icon UI, rủi ro thấp, không đổi hành vi hay hợp đồng
  - _Why:_ Kiểm chứng bằng Vitest, Vite build, ảnh chụp Playwright và smoke app
- **d-svg-inline** — Icon vẽ bằng SVG inline dùng currentColor trong file icons.tsx mới, không thêm thư viện icon
  - _Why:_ Không thêm dependency, tự đổi màu theo theme và token hiện có
- **d-sidebar-shell** — Doi khung ung dung sang sidebar doc co icon va thanh dieu huong ngang o 900px, giu nguyen toan bo id/role/aria va logic man hinh
  - _Why:_ Tao khac biet thi giac ro ret tren desktop ma khong doi hanh vi hay hop dong API; CSS/media query hien co van duoc giu

## Residual risks

- **r-visual-subjective** (low) — Đánh giá thẩm mỹ mang tính chủ quan; kiểm chứng dựa trên ảnh chụp và checklist bố cục

## Evidence

- `check-1` — pass (2026-12-20 09:25:53 +07:00): npm test -- uifixes screens polish — exit 0
- `check-2` — pass (2026-12-20 09:26:03 +07:00): npm build — exit 0
- `check-4` — pass (2026-12-20 09:26:38 +07:00): node .harnix/tmp/ui-check/capture.mjs — exit 0
- `check-3` — pass (2026-12-20 09:27:02 +07:00): npm test — exit 0
