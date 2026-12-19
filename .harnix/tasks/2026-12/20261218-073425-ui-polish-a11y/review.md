# Hoàn thiện giao diện: bố cục hẹp, lỗi theo màn, focus và trợ năng, tóm tắt quét, cài đặt

- **ID:** 20261218-073425-ui-polish-a11y
- **Mode:** full
- **Epic:** 20261218-073421-explore-v1-improvements
- **Status:** completed/finishing
- **Created:** 2026-12-18 07:34:25 +07:00
- **Updated:** 2026-12-19 17:14:14 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 7/7 met or waived |
| Required checks | 100% | 4/4 passed |

## Goal

Hoàn thiện giao diện theo spec.md của epic: bố cục hẹp, lỗi theo màn, focus và trợ năng, tóm tắt quét, ô lọc đuôi file, nhãn trạng thái lô mới, các lỗi UX nhỏ.

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `CHANGELOG.md` | modified | +6 / -0 |
| `ui/src/App.tsx` | modified | +8 / -3 |
| `ui/src/screens/GroupsScreen.tsx` | modified | +9 / -2 |
| `ui/src/screens/HistoryScreen.tsx` | modified | +12 / -1 |
| `ui/src/screens/MovePanel.tsx` | modified | +12 / -3 |
| `ui/src/screens/OrganizeScreen.tsx` | modified | +51 / -8 |
| `ui/src/screens/PlanScreen.tsx` | modified | +14 / -6 |
| `ui/src/screens/RenameScreen.tsx` | modified | +56 / -96 |
| `ui/src/screens/RuleFields.tsx` | added | - |
| `ui/src/screens/ScanScreen.tsx` | modified | +27 / -9 |
| `ui/src/screens/ScanSummary.tsx` | added | - |
| `ui/src/screens/SettingsScreen.tsx` | modified | +69 / -15 |
| `ui/src/strings.ts` | modified | +25 / -6 |
| `ui/src/styles.css` | modified | +12 / -3 |
| `ui/src/useFocus.ts` | added | - |
| `ui/tests/flow.test.tsx` | modified | +1 / -1 |
| `ui/tests/organize.test.tsx` | modified | +1 / -1 |
| `ui/tests/polish.test.tsx` | added | - |
| `ui/tests/rename.test.tsx` | modified | +2 / -2 |
| `ui/tests/screens.test.tsx` | modified | +3 / -3 |
| `ui/tests/uifixes.test.tsx` | modified | +6 / -6 |

## Acceptance criteria

- [x] `ac-1` (met): Bố cục hẹp: `styles.css` có `@media (max-width: 900px)` đưa `.organize-layout` về một cột và thanh `.bar` sticky gọn; `.filters` xuống dòng (`flex-wrap`); thẻ gợi ý (`.suggestions .card`, `.compare .card`) không kéo chip và nút ra hết chiều ngang (`align-items: flex-start`); `select` và `input[type=checkbox]` có kiểu `:focus-visible`.
- [x] `ac-2` (met): Lỗi theo màn: banner lỗi toàn cục tự xóa khi đổi màn và khi một thao tác kế tiếp thành công; lỗi thêm chủ đề và lưu bộ quy tắc hiện ngay cạnh ô nhập (`role=alert`); Enter trong ô tên chủ đề và ô tên bộ quy tắc thực hiện thêm hoặc lưu; ô số trong Cài đặt rỗng hoặc ngoài biên báo đúng tên ô sai, lỗi hiện cạnh nút Lưu và tự xóa khi người dùng sửa.
- [x] `ac-3` (met): Focus và trạng thái: sau khi xác nhận ở Modal (Kế hoạch, Di chuyển, Đổi tên) và sau Hoàn tác (Kế hoạch, Lịch sử), focus chuyển tới tiêu đề kết quả (`tabIndex=-1`); kết quả áp dụng, kết quả hoàn tác và "Đã lưu" nằm trong vùng `role=status` để trình đọc màn hình đọc được.
- [x] `ac-4` (met): Màn Quét có tóm tắt kết quả sau khi quét xong (số file, lỗi, cloud-only, liên kết bị bỏ qua, gốc offline từ `offlineRoots`); khi có lỗi quét có nút xem danh sách file lỗi (gọi `scanErrors`, tối đa 50 mục, đường dẫn và lý do tiếng Việt); nhãn pha cuối không còn kẹt ở "Đang tính hash"; đường dẫn gốc tương đối bị cảnh báo, và đường dẫn đã có (không phân biệt hoa thường, bỏ dấu `\` cuối) báo "đã có trong danh sách" thay vì bỏ qua im lặng.
- [x] `ac-5` (met): Cài đặt có mục chọn định dạng quét (`scanExtensions`): các định dạng sách mặc định kèm txt, docx bật tắt được, ít nhất một định dạng phải được chọn, lưu và nạp lại đúng; Cài đặt tải lỗi có nút Thử lại.
- [x] `ac-6` (met): Các lỗi UX nhỏ: Đổi tên không báo lỗi quy tắc trống trước khi người dùng nhập và giữ xem trước cũ mờ đi khi một quy tắc sai; ô "Bước" của quy tắc Đánh số cho phép rỗng tạm thời; thông báo "Đã gán N file" tự mất sau khi người dùng làm việc khác; thông báo lỗi chung nêu rõ việc cần làm tiếp; nút Xuất CSV nằm cạnh tiêu đề màn Nhóm trùng; nút "Xác nhận" nêu rõ hành động; số đếm trong Lịch sử viết hoa nhất quán.
- [x] `ac-7` (met): Không hồi quy: toàn bộ test giao diện và build TypeScript sạch.

## Required checks

- [x] `check-1` (focused): Test hoàn thiện giao diện (ac-1..ac-6) — pass (2026-12-19 17:13:27 +07:00)
- [x] `check-2` (focused): Build TypeScript và vite (ac-7) — pass (2026-12-19 17:13:34 +07:00)
- [x] `check-3` (focused): Test hợp đồng giao diện (ac-7) — pass (2026-12-19 17:13:40 +07:00)
- [x] `check-4` (full): Toàn bộ test giao diện (ac-7) — pass (2026-12-19 17:13:59 +07:00)

## Decisions

- **d-css-test** — Kiểm CSS bằng test đọc styles.css (có @media, flex-wrap, focus-visible) và đo thủ công bằng Chrome ở bước verify
  - _Why:_ jsdom không dựng layout; test chặn việc xóa nhầm quy tắc, ảnh chụp kiểm bố cục thật
- **d-styles-before-dark** — Task này sửa styles.css trước dark theme; giữ màu hard-code như hiện có, không thêm màu mới ngoài những màu đã dùng
  - _Why:_ Dark theme (task sau) đổi toàn bộ màu sang token, tránh trùng việc
- **d-no-history-detail** — Không làm tóm tắt file trong Lịch sử (U22) và hiệu năng danh sách (U24)
  - _Why:_ Cần đo thật hoặc thêm dữ liệu ở core; nằm ngoài phạm vi epic

## Evidence

- `check-1` — pass (2026-12-19 17:13:27 +07:00): npm test -- polish — exit 0
- `check-2` — pass (2026-12-19 17:13:34 +07:00): npm build — exit 0
- `check-3` — pass (2026-12-19 17:13:40 +07:00): npm test -- contract — exit 0
- `check-4` — pass (2026-12-19 17:13:59 +07:00): npm test — exit 0
