# Luồng nhóm trùng và kế hoạch trên giao diện: đổi bản giữ, tải lại sau áp dụng, giữ lựa chọn

- **ID:** 20261218-073424-ui-flow-fixes
- **Mode:** full
- **Epic:** 20261218-073421-explore-v1-improvements
- **Status:** completed/finishing
- **Created:** 2026-12-18 07:34:24 +07:00
- **Updated:** 2026-12-19 17:04:20 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 7/7 met or waived |
| Required checks | 100% | 3/3 passed |

## Goal

Sửa U01, U02, U03, U11, U17, U25, U26 trên giao diện theo spec.md của epic: lọc Nghi trùng, đổi bản giữ, tải lại sau áp dụng, giữ lựa chọn và trạng thái khi đổi màn.

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `CHANGELOG.md` | modified | +4 / -0 |
| `ui/src/App.tsx` | modified | +54 / -13 |
| `ui/src/screens/GroupsScreen.tsx` | modified | +20 / -9 |
| `ui/src/screens/HistoryScreen.tsx` | modified | +2 / -1 |
| `ui/src/screens/PlanScreen.tsx` | modified | +16 / -6 |
| `ui/src/screens/ScanScreen.tsx` | modified | +7 / -0 |
| `ui/src/screens/SettingsScreen.tsx` | modified | +4 / -1 |
| `ui/src/screens/SimilarScreen.tsx` | modified | +7 / -2 |
| `ui/src/selection.ts` | modified | +13 / -0 |
| `ui/src/strings.ts` | modified | +6 / -2 |
| `ui/tests/flow.test.tsx` | added | - |
| `ui/tests/screens.test.tsx` | modified | +1 / -1 |
| `ui/tests/similar.test.tsx` | modified | +5 / -1 |

## Acceptance criteria

- [x] `ac-1` (met): Nghi trùng: khi lọc theo một loại mà nhóm cuối của loại đó bị loại (Không phải trùng), bộ lọc tự quay về "Tất cả" và chip tương ứng có `aria-pressed=true`; không còn danh sách trống không giải thích.
- [x] `ac-2` (met): Nhóm trùng: mỗi bản có nút "Giữ bản này": một thao tác đưa bản đó thành bản giữ (bỏ đánh dấu bản đó, đánh dấu các bản còn lại); bản đang giữ luôn có nhãn "Giữ"; lý do giữ hiển thị đúng với lựa chọn hiện tại (khi người dùng đổi bản giữ, lý do ghi là do người dùng chọn); ô đánh dấu bị khóa có giải thích nói rõ cách đổi.
- [x] `ac-3` (met): Sau khi áp dụng hoặc hoàn tác (ở màn Kế hoạch và Lịch sử), Nhóm trùng khóa việc đánh dấu và nút xem kế hoạch cho đến khi quét lại, banner nhắc quét lại có nút "Đến màn Quét"; quét xong thì mở khóa; không còn cho đánh dấu các file đã vào Thùng rác.
- [x] `ac-4` (met): Khi áp dụng báo lỗi, lựa chọn của người dùng không bị xóa; danh sách được đánh dấu cần quét lại; màn Kế hoạch không kẹt ở trạng thái đang áp dụng và hiện lỗi.
- [x] `ac-5` (met): Bấm "Bắt đầu quét" hai lần liên tiếp chỉ bắt đầu một lần quét, lần bấm thứ hai không làm nút bật lại hay hiện lỗi giả khi lần quét đầu vẫn đang chạy.
- [x] `ac-6` (met): Rời màn Phân loại, Đổi tên, Nghi trùng rồi quay lại giữ nguyên bộ lọc, ô tìm, lựa chọn và quy tắc đang soạn; các màn đó được làm mới (dựng lại) sau khi quét xong, áp dụng hoặc hoàn tác; rời màn Kế hoạch giữa lúc đang áp dụng không làm mất kết quả, nút Hoàn tác và nút Hủy lô; màn Kế hoạch ẩn không gọi xem trước.
- [x] `ac-7` (met): Không hồi quy: toàn bộ test giao diện và build TypeScript sạch.

## Required checks

- [x] `check-1` (focused): Test luồng giao diện mới (ac-1..ac-6) — pass (2026-12-19 17:03:46 +07:00)
- [x] `check-2` (focused): Build TypeScript và vite (ac-7) — pass (2026-12-19 17:03:50 +07:00)
- [x] `check-3` (full): Toàn bộ test giao diện (ac-7) — pass (2026-12-19 17:04:06 +07:00)

## Decisions

- **d-hidden-mount** — Giữ màn Phân loại, Đổi tên, Nghi trùng, Kế hoạch được dựng sau lần mở đầu và chỉ ẩn bằng hidden (như màn Quét); dựng lại bằng key tăng khi quét xong hoặc áp dụng hoặc hoàn tác
  - _Why:_ Giữ trạng thái đang soạn mà không cần nâng state từng màn lên App; dữ liệu cũ bị dựng lại đúng lúc dữ liệu đổi
- **d-groups-lock** — Khóa đánh dấu khi needsRescan thay vì tự quét lại: App không biết danh sách thư mục quét (ScanScreen giữ), và core giữ dòng DB cho đến lần quét kế tiếp
  - _Why:_ Tự quét ngầm cần thêm API; khóa kèm nút đến màn Quét là đủ an toàn và đơn giản
- **d-dismiss-undo-out** — Hoàn tác Không phải trùng (U21, B8) không làm: cần lưu trữ ở core
  - _Why:_ Ghi ngoài phạm vi trong spec

## Evidence

- `check-1` — pass (2026-12-19 17:03:46 +07:00): npm test -- flow — exit 0
- `check-2` — pass (2026-12-19 17:03:50 +07:00): npm build — exit 0
- `check-3` — pass (2026-12-19 17:04:06 +07:00): npm test — exit 0
