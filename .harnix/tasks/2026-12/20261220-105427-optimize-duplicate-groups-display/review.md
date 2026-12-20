# Tối ưu hiển thị danh sách nhóm trùng

- **ID:** 20261220-105427-optimize-duplicate-groups-display
- **Mode:** full
- **Epic:** 20261220-104112-keep-rules-config-ui
- **Status:** completed/finishing
- **Created:** 2026-12-20 10:54:27 +07:00
- **Updated:** 2026-12-20 11:19:50 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 3/3 met or waived |
| Required checks | 100% | 4/4 passed |
| Residual risks | 1 | r-selection-filter: medium |

## Goal

Tối ưu màn Nhóm trùng cho danh sách lớn (hàng trăm file/nhiều nhóm): phân trang hoặc tải theo lô, tìm kiếm/lọc nhanh, rút gọn đường dẫn dài, thẻ nhóm gọn có thu gọn/mở rộng và tóm tắt rõ ràng, giữ nguyên mọi hành vi chọn giữ/bỏ và lập kế hoạch.

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `ui/src/screens/GroupsScreen.tsx` | modified | +135 / -49 |
| `ui/src/strings.ts` | modified | +9 / -0 |
| `ui/src/styles.css` | modified | +10 / -1 |
| `ui/tests/screens.test.tsx` | modified | +41 / -0 |

## Acceptance criteria

- [x] `ac-1` (met): Danh sách nhóm trùng được phân trang hoặc tải theo lô (không render toàn bộ vô hạn với kho lớn), có tìm kiếm/lọc nhanh theo tên file hoặc đường dẫn và hiển thị rõ tổng số nhóm, số bản, tổng dung lượng thu hồi cùng trạng thái lọc hiện tại.
- [x] `ac-2` (met): Mỗi nhóm gọn hơn: đường dẫn dài được rút gọn vừa khung kèm title/tooltip hoặc cách xem đầy đủ, nhóm có thể thu gọn/mở rộng, không lặp lại ghi chú dài trên mọi dòng; thao tác chọn bỏ, Giữ bản này, Giữ bản/Xem kế hoạch vẫn hoạt động đúng cho mọi nhóm kể cả nhóm ở trang sau hoặc sau khi lọc.
- [x] `ac-3` (met): Không thay đổi API/DTO hay logic chọn bản giữ; toàn bộ test giao diện và Rust, build TypeScript/Vite và bộ ảnh chụp 1280x800/900x600 cả hai theme đều pass, không tràn ngang và giữ trợ năng (aria, label, bàn phím).

## Required checks

- [x] `check-suite` (full): Toàn bộ test Rust workspace — pass (2026-12-20 11:19:24 +07:00)
- [x] `check-ui-tests` (focused): Test man Nhom trung va cac luong chon ban giu/lap ke hoach lien quan — pass (2026-12-20 11:18:10 +07:00)
- [x] `check-ui-build` (focused): Build TypeScript va Vite — pass (2026-12-20 11:18:20 +07:00)
- [x] `check-capture` (focused): Chạy UI và chụp ảnh kiểm chứng màn Nhóm trùng và các màn chính ở 2 theme, 2 kích thước — pass (2026-12-20 11:18:56 +07:00)

## Decisions

- **d-ui-only-pagination** — Tối ưu thuần phía UI (phân trang hoặc tải theo lô, rút gọn đường dẫn, thu gọn nhóm); không đổi DTO/API hay logic selection/canMark
  - _Why:_ Đủ giải quyết danh sách hàng trăm file mà không đổi hợp đồng backend; mọi thay đổi được kiểm chứng bằng test giao diện và ảnh chụp

## Residual risks

- **r-selection-filter** (medium) — Lọc/phân trang có thể làm người dùng tưởng mất lựa chọn hoặc không thấy nhóm đang có file được chọn; cần giữ selection theo id và hiển thị tổng đã chọn độc lập với trang/lọc

## Evidence

- `check-ui-tests` — pass (2026-12-20 11:18:10 +07:00): npm test -- groups screens uifixes flow contract — exit 0
- `check-ui-build` — pass (2026-12-20 11:18:20 +07:00): npm build — exit 0
- `check-capture` — pass (2026-12-20 11:18:56 +07:00): node .harnix/tmp/ui-check/capture.mjs — exit 0
- `check-suite` — pass (2026-12-20 11:19:24 +07:00): cargo test — exit 0
