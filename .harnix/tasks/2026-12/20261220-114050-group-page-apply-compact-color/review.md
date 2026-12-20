# Phân trang và áp dụng từng trang nhóm trùng, danh sách gọn nhiều màu

- **ID:** 20261220-114050-group-page-apply-compact-color
- **Mode:** full
- **Status:** completed/finishing
- **Created:** 2026-12-20 11:40:50 +07:00
- **Updated:** 2026-12-20 11:46:41 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 3/3 met or waived |
| Required checks | 100% | 4/4 passed |
| Residual risks | 1 | r-local-group-removal: medium |

## Goal

Đổi màn Nhóm trùng sang phân trang thật (25 nhóm/trang, Trang trước/Sau) và cho phép áp dụng riêng trang hiện tại sau bước xem trước/xác nhận để duyệt tới đâu xóa tới đó; đồng thời làm danh sách gọn hơn và có màu hơn nhưng giữ nguyên an toàn, trợ năng và mọi test hiện có.

## Non-goals

- Không đổi API/DTO/backend hay logic chọn bản giữ
- Không thêm thư viện UI hoặc dependency mới
- Không bỏ bước xem trước/xác nhận và không xóa vĩnh viễn file
- Không commit nếu chưa được phép (đã được phép commit sau task)

## Relevant paths

- `ui/src/App.tsx`
- `ui/src/screens/GroupsScreen.tsx`
- `ui/src/strings.ts`
- `ui/src/styles.css`
- `ui/tests/screens.test.tsx`
- `.harnix/tmp/ui-check/**`

## Relevant specs

- `.harnix/spec/guides/common.md`

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `ui/src/App.tsx` | modified | +15 / -0 |
| `ui/src/screens/GroupsScreen.tsx` | modified | +185 / -77 |
| `ui/src/strings.ts` | modified | +14 / -3 |
| `ui/src/styles.css` | modified | +25 / -0 |
| `ui/tests/polish.test.tsx` | modified | +1 / -1 |
| `ui/tests/screens.test.tsx` | modified | +48 / -5 |

## Acceptance criteria

- [x] `ac-1` (met): Màn Nhóm trùng phân trang thật 25 nhóm/trang với nút Trang trước/Trang sau và nhãn Trang x/y; tìm kiếm/lọc theo tên file hoặc đường dẫn vẫn hoạt động và hiển thị rõ tổng số nhóm, số bản, tổng dung lượng thu hồi cùng phạm vi đang xem.
- [x] `ac-2` (met): Có nút Áp dụng trang này (N file) chỉ áp dụng các bản đã chọn trong các nhóm thuộc trang hiện tại, đi qua xem trước (preview) và modal xác nhận rồi mới gọi apply; sau khi thành công nhóm đã xử lý được bỏ khỏi danh sách và lựa chọn, có thể duyệt trang tiếp; nếu kết quả không trọn vẹn thì cảnh báo cần quét lại; không đụng tới nhóm ở trang khác.
- [x] `ac-3` (met): Danh sách nhóm gọn hơn và có màu hơn (padding/gap nhỏ hơn, nhóm có điểm nhấn màu ở viền/header chip, badge màu theo trạng thái) nhưng vẫn đủ thông tin, không tràn ngang ở 1280x800 và 900x600 cả hai theme, giữ trợ năng; toàn bộ test UI/Rust, build và ảnh chụp kiểm chứng đều pass.

## Required checks

- [x] `check-ui-tests` (focused): Test giao diện Nhóm trùng, phân trang, áp dụng từng trang và các luồng liên quan — pass (2026-12-20 11:44:59 +07:00)
- [x] `check-ui-build` (focused): Build TypeScript và Vite — pass (2026-12-20 11:45:05 +07:00)
- [x] `check-capture` (focused): Chụp ảnh kiểm chứng các màn hình ở 2 theme, 2 kích thước — pass (2026-12-20 11:45:46 +07:00)
- [x] `check-suite` (full): Toàn bộ test Rust workspace — pass (2026-12-20 11:46:15 +07:00)

## Decisions

- **d-pagination-page-apply** — Phân trang thật 25 nhóm/trang và áp dụng riêng trang hiện tại qua preview + modal xác nhận; sau khi apply trọn vẹn thì bỏ nhóm đã xử lý khỏi danh sách cục bộ để duyệt trang tiếp, không đổi backend
  - _Why:_ Tận dụng API preview/apply hiện có, giữ an toàn Thùng rác/hoàn tác; backend chỉ cập nhật nhóm sau quét lại nên cần cập nhật danh sách cục bộ cho luồng duyệt từng trang
- **d-compact-color** — Làm gọn padding/gap/kích thước chữ của nhóm và thêm màu bằng token sẵn có (viền nhóm, chip header, badge trạng thái)
  - _Why:_ Không thêm màu mới ngoài token để giữ kiểm tra tương phản/theme; giảm chiều cao mỗi nhóm để xem nhiều nhóm hơn

## Residual risks

- **r-local-group-removal** (medium) — Sau khi áp dụng trang thành công, danh sách nhóm được cập nhật cục bộ trong phiên làm việc; nếu người dùng đổi cài đặt quy tắc giữ hoặc quét lại thì backend sẽ đồng bộ lại từ DB/đĩa

## Evidence

- `check-ui-tests` — pass (2026-12-20 11:44:59 +07:00): npm test -- groups screens uifixes flow contract — exit 0
- `check-ui-build` — pass (2026-12-20 11:45:05 +07:00): npm build — exit 0
- `check-capture` — pass (2026-12-20 11:45:46 +07:00): node .harnix/tmp/ui-check/capture.mjs — exit 0
- `check-suite` — pass (2026-12-20 11:46:15 +07:00): cargo test — exit 0
