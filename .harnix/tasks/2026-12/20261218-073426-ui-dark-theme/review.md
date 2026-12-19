# Dark theme mặc định với công tắc Tối, Sáng, Theo hệ thống

- **ID:** 20261218-073426-ui-dark-theme
- **Mode:** full
- **Epic:** 20261218-073421-explore-v1-improvements
- **Status:** completed/finishing
- **Created:** 2026-12-18 07:34:26 +07:00
- **Updated:** 2026-12-19 17:20:19 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 5/5 met or waived |
| Required checks | 100% | 3/3 passed |

## Goal

Thêm dark theme mặc định bằng biến CSS, công tắc Tối, Sáng, Theo hệ thống trong Cài đặt, không nháy sáng khi khởi động, test và ảnh chụp cả hai theme theo spec.md của epic.

## Relevant paths

- `CHANGELOG.md`
- `ui/index.html`
- `ui/public/**`
- `ui/src/**`
- `ui/tests/**`

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `CHANGELOG.md` | modified | +2 / -0 |
| `ui/index.html` | modified | +1 / -0 |
| `ui/public/theme-init.js` | added | - |
| `ui/src/main.tsx` | modified | +3 / -0 |
| `ui/src/screens/SettingsScreen.tsx` | modified | +2 / -0 |
| `ui/src/screens/ThemeSwitch.tsx` | added | - |
| `ui/src/strings.ts` | modified | +4 / -0 |
| `ui/src/styles.css` | modified | +87 / -31 |
| `ui/src/theme.ts` | added | - |
| `ui/tests/polish.test.tsx` | modified | +1 / -1 |
| `ui/tests/theme.test.tsx` | added | - |

## Acceptance criteria

- [x] `ac-1` (met): Dark là mặc định và không nháy sáng: `ui/index.html` nạp đồng bộ trong head một script ngoài `ui/public/theme-init.js` (không nội tuyến vì CSP của Tauri là default-src 'self'; không defer, không module) chạy trước khi React dựng, đọc lựa chọn từ `localStorage` (khóa `bo-theme`: `dark`, `light`, `system`; mặc định `dark` khi chưa có hoặc giá trị lạ) và đặt `data-theme` lẫn `color-scheme` trên `<html>`; `ui/src/theme.ts` có hàm thuần `resolveTheme(pref, prefersDark)` và `applyTheme` dùng cùng quy tắc, test khẳng định theme-init.js và theme.ts khớp (cùng khóa, cùng mặc định); `main.tsx` gọi `applyTheme` trước `bootApp`.
- [x] `ac-2` (met): Cài đặt có công tắc Tối, Sáng, Theo hệ thống (mặc định Tối): đổi có hiệu lực ngay, được lưu vào `localStorage` và khôi phục khi mở lại; "Theo hệ thống" theo `prefers-color-scheme` và tự cập nhật khi hệ thống đổi (sự kiện `change` của `matchMedia`); chuỗi nằm trong `strings.ts`.
- [x] `ac-3` (met): Toàn bộ màu đi qua biến CSS: `styles.css` định nghĩa token cho nền, chữ, chữ phụ, viền, nút, nút chính, focus ring, lỗi, cảnh báo, thành công, huy hiệu, modal và lớp phủ ở khối `:root[data-theme="dark"]` và `:root[data-theme="light"]`; ngoài hai khối token không còn màu hard-code (hex, rgb, rgba) trong `styles.css` và không có màu nội tuyến trong `.tsx`; `color-scheme` được đặt đúng nên ô nhập, select, thanh cuộn gốc cũng theo theme.
- [x] `ac-4` (met): Tương phản WCAG AA ở cả hai theme: test tính tỉ lệ tương phản từ giá trị token và khẳng định tối thiểu 4,5:1 cho các cặp chữ trên nền (chữ thường, chữ phụ, chữ nút chính, lỗi, cảnh báo, thành công, huy hiệu, liên kết/focus ring tối thiểu 3:1 so với nền).
- [x] `ac-5` (met): Không hồi quy: toàn bộ test giao diện và build TypeScript sạch; giao diện Sáng giữ diện mạo gần như hiện tại.

## Required checks

- [x] `check-1` (focused): Test dark theme (ac-1..ac-4) — pass (2026-12-19 17:19:36 +07:00)
- [x] `check-2` (focused): Build TypeScript và vite (ac-5) — pass (2026-12-19 17:19:41 +07:00)
- [x] `check-3` (full): Toàn bộ test giao diện (ac-5) — pass (2026-12-19 17:19:58 +07:00)

## Decisions

- **d-theme-storage** — Lưu lựa chọn theme trong localStorage khóa bo-theme, không thêm vào bảng settings của core
  - _Why:_ Đọc được đồng bộ trước khi React dựng nên không nháy sáng; là tùy chọn thuần giao diện (đã ghi ở spec epic, người dùng duyệt)
- **d-inline-script** — Script nội tuyến trong index.html lặp lại quy tắc của theme.ts vì phải chạy trước bundle; test khẳng định hai bản khớp (cùng khóa, cùng giá trị mặc định)
  - _Why:_ Tránh nháy sáng; Tauri CSP phải cho phép script nội tuyến hoặc dùng cách khác nếu bị chặn: kiểm tra src-tauri/tauri.conf.json
- **d-light-same** — Theme Sáng giữ đúng bảng màu hiện tại chuyển thành token
  - _Why:_ Tránh hồi quy thị giác cho ai chọn Sáng
- **d-csp** — Dùng ui/public/theme-init.js thay cho script nội tuyến
  - _Why:_ tauri.conf.json csp là default-src 'self'; script ngoài cùng origin được phép và vẫn chạy đồng bộ trước khi React dựng

## Evidence

- skipped (2026-12-19 17:14:53 +07:00): Task contract revised at persisted replan: CSP của Tauri chặn script nội tuyến nên dùng script ngoài đồng bộ trong head
- `check-1` — pass (2026-12-19 17:19:36 +07:00): npm test -- theme — exit 0
- `check-2` — pass (2026-12-19 17:19:41 +07:00): npm build — exit 0
- `check-3` — pass (2026-12-19 17:19:58 +07:00): npm test — exit 0
