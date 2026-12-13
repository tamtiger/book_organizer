# Giao diện đổi tên hàng loạt

- **ID:** 20261214-021607-rename-ui
- **Mode:** full
- **Epic:** 20261214-021604-v03b-rename
- **Status:** completed/finishing
- **Created:** 2026-12-14 02:16:07 +07:00
- **Updated:** 2026-12-14 02:29:23 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 7/7 met or waived |
| Required checks | 100% | 6/6 passed |
| Residual risks | 1 | r-residual: low |

## Goal

Giao diện đổi tên hàng loạt

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `crates/core/src/service_classify.rs` | modified | +10 / -0 |
| `crates/core/tests/suggestions.rs` | modified | +28 / -0 |
| `src-tauri/src/core.rs` | modified | +30 / -2 |
| `src-tauri/src/lib.rs` | modified | +37 / -3 |
| `src-tauri/tests/core.rs` | modified | +44 / -0 |
| `ui/src/App.tsx` | modified | +4 / -1 |
| `ui/src/api.ts` | modified | +13 / -0 |
| `ui/src/mockApi.ts` | modified | +26 / -1 |
| `ui/src/screens/RenameScreen.tsx` | added | - |
| `ui/src/strings.ts` | modified | +65 / -0 |
| `ui/src/styles.css` | modified | +3 / -0 |
| `ui/src/types.ts` | modified | +40 / -0 |
| `ui/tests/fakes.ts` | modified | +5 / -0 |
| `ui/tests/rename-types.ts` | added | - |
| `ui/tests/rename.test.tsx` | added | - |
| `ui/tests/screens.test.tsx` | modified | +5 / -0 |

## Acceptance criteria

- [x] `ac-1` (met): Lệnh Tauri `rename_preview`, `apply_rename`, `get_rulesets`, `save_ruleset`, `delete_ruleset`; `apply_rename` bị từ chối khi đang quét (`scan_running`) hoặc bận như `apply`; bộ lọc `query` của đề xuất lọc theo chuỗi con (không phân biệt hoa thường) của đường dẫn và có test.
- [x] `ac-2` (met): Màn hình Đổi tên: chọn file bằng ô tìm theo đường dẫn, danh sách phân trang có hộp chọn, chọn tất cả theo bộ lọc (duyệt hết các trang) và bỏ chọn; cho biết số file đã chọn.
- [x] `ac-3` (met): Trình soạn quy tắc: thêm, xóa, đổi thứ tự các quy tắc làm sạch, hoa thường, tìm/thay (có tùy chọn regex và phân biệt hoa thường), mẫu từ metadata, đánh số; nút “Mẫu chuẩn” thêm mẫu `{title}[ - {author}][ ({year})]`; lỗi quy tắc từ backend (`bad_rule`) hiện ngay bằng tiếng Việt.
- [x] `ac-4` (met): Xem trước trước → sau tự cập nhật khi đổi file chọn hoặc quy tắc: bảng tên cũ, tên mới, trạng thái (đổi, không đổi, thiếu dữ liệu kèm trường thiếu, bị chặn kèm lý do, đổi vì trùng); tổng số liệu; mỗi dòng có hộp chọn để bỏ khỏi lần áp dụng.
- [x] `ac-5` (met): Áp dụng cần hộp xác nhận nêu số file, chỉ gửi các dòng được chọn và có trạng thái đổi; sau khi áp dụng hiện kết quả và nút Hoàn tác lô; không gọi `apply_rename` trước khi xác nhận hoặc khi không có dòng nào đổi.
- [x] `ac-6` (met): Bộ quy tắc đã lưu: lưu theo tên (ghi đè cùng tên), nạp lại vào trình soạn, xóa có xác nhận; lỗi tên trống hiện tiếng Việt.
- [x] `ac-7` (met): Toàn bộ test Rust và giao diện, tsc, build UI, rustfmt và clippy đều sạch.

## Required checks

- [x] `check-1` (focused): Test giao diện màn hình Đổi tên (ac-2..ac-6) — pass (2026-12-14 02:28:12 +07:00)
- [x] `check-2` (focused): Test tầng Core Tauri và lọc query (ac-1) — pass (2026-12-14 02:28:15 +07:00)
- [x] `check-3` (focused): rustfmt (ac-7) — pass (2026-12-14 02:28:18 +07:00)
- [x] `check-4` (focused): Build giao diện (ac-7) — pass (2026-12-14 02:28:21 +07:00)
- [x] `check-5` (focused): Toàn bộ test giao diện (ac-7) — pass (2026-12-14 02:28:33 +07:00)
- [x] `check-6` (full): Toàn bộ test workspace (ac-7) — pass (2026-12-14 02:29:00 +07:00)

## Decisions

- **d-live-preview** — Xem trước gọi lại backend mỗi khi đổi quy tắc hoặc file chọn, có trì hoãn 300 ms
  - _Why:_ Kết quả luôn khớp thực tế (xung đột, hậu tố, độ dài) mà không nhân đôi logic ở giao diện
- **d-text-filter** — Chọn file bằng ô tìm theo đường dẫn thay vì cây thư mục
  - _Why:_ Đủ cho 'theo thư mục hoặc theo tên' của FR-21 với chi phí thấp; chọn tay vẫn có

## Residual risks

- **r-residual** (low) — Giao diện chưa xem bằng mắt trong cửa sổ Tauri thật; xem trước tối đa 500 dòng hiển thị; chọn file bằng ô tìm đường dẫn chứ chưa có cây thư mục; xóa bộ quy tắc dùng window.confirm

## Evidence

- `check-1` — pass (2026-12-14 02:28:12 +07:00): npx vitest run tests/rename.test.tsx — exit 0
- `check-2` — pass (2026-12-14 02:28:15 +07:00): cargo test -p bo_app --test core — exit 0
- `check-3` — pass (2026-12-14 02:28:18 +07:00): cargo fmt --all --check — exit 0
- `check-4` — pass (2026-12-14 02:28:21 +07:00): npm build — exit 0
- `check-5` — pass (2026-12-14 02:28:33 +07:00): npm test — exit 0
- `check-6` — pass (2026-12-14 02:29:00 +07:00): cargo test — exit 0
