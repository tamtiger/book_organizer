# Sửa giao diện và test UI

- **ID:** 20261217-205453-ui-fixes
- **Mode:** full
- **Epic:** 20261217-205449-review-v1-fixes
- **Status:** completed/finishing
- **Created:** 2026-12-17 20:54:53 +07:00
- **Updated:** 2026-12-17 22:13:20 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 6/6 met or waived |
| Required checks | 100% | 4/4 passed |

## Goal

Sửa B2, M6, M8, m8-m12 ở ui/ và tools/, thêm test hồi quy và kiểm tra hợp đồng types.ts với DTO Rust.

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `src-tauri/src/lib.rs` | modified | +6 / -1 |
| `tools/e2e/smoke_app.py` | modified | +33 / -18 |
| `tools/fixtures/tests/test_generate.py` | modified | +1 / -1 |
| `ui/src/App.tsx` | modified | +4 / -3 |
| `ui/src/Modal.tsx` | added | - |
| `ui/src/api.ts` | modified | +3 / -0 |
| `ui/src/boot.tsx` | added | - |
| `ui/src/main.tsx` | modified | +2 / -13 |
| `ui/src/mockApi.ts` | modified | +269 / -53 |
| `ui/src/screens/CancelBatch.tsx` | added | - |
| `ui/src/screens/ClusterPanel.tsx` | modified | +12 / -4 |
| `ui/src/screens/ExportButton.tsx` | modified | +1 / -1 |
| `ui/src/screens/GroupsScreen.tsx` | modified | +1 / -1 |
| `ui/src/screens/HistoryScreen.tsx` | modified | +19 / -2 |
| `ui/src/screens/MovePanel.tsx` | modified | +61 / -17 |
| `ui/src/screens/OrganizeScreen.tsx` | modified | +21 / -8 |
| `ui/src/screens/PlanScreen.tsx` | modified | +16 / -11 |
| `ui/src/screens/RenameScreen.tsx` | modified | +56 / -17 |
| `ui/src/screens/ScanScreen.tsx` | modified | +4 / -0 |
| `ui/src/screens/SettingsScreen.tsx` | modified | +12 / -2 |
| `ui/src/screens/SimilarScreen.tsx` | modified | +11 / -2 |
| `ui/src/selection.ts` | modified | +14 / -0 |
| `ui/src/strings.ts` | modified | +31 / -1 |
| `ui/tests/contract-lib.ts` | added | - |
| `ui/tests/contract.test.ts` | added | - |
| `ui/tests/fakes.ts` | modified | +1 / -0 |
| `ui/tests/mockapi.test.ts` | added | - |
| `ui/tests/organize.test.tsx` | modified | +1 / -1 |
| `ui/tests/rename.test.tsx` | modified | +51 / -20 |
| `ui/tests/screens.test.tsx` | modified | +1 / -0 |
| `ui/tests/selection.test.ts` | modified | +21 / -0 |
| `ui/tests/strings.test.ts` | added | - |
| `ui/tests/uifixes.test.tsx` | added | - |

## Acceptance criteria

- [x] `ac-1` (met): Quét do watcher kết thúc không đặt lại lựa chọn đánh dấu xóa của người dùng trên màn Nhóm trùng; chỉ nhóm mới xuất hiện nhận lựa chọn mặc định (B2).
- [x] `ac-2` (met): MovePanel xóa kế hoạch cũ khi danh sách mục đổi và số lượng hiển thị khớp số file thực sự di chuyển (M6); RenameScreen chỉ áp dụng các hàng người dùng thấy hoặc hiển thị đầy đủ có ghi chú, không áp dụng hàng ẩn (M8).
- [x] `ac-3` (met): Settings không gửi NaN và báo lỗi đúng thông điệp; phản hồi không theo thứ tự không ghi đè danh sách mới (Rename/Organize); Accept high theo bộ lọc chủ đề; Undo bấm đúp chỉ chạy một lần ở Rename/Move; addFolder/ScanScreen/main.tsx xử lý lỗi không để unhandled rejection hoặc màn trắng; ClusterPanel làm mới danh sách chủ đề khi lỗi giữa chừng (m8).
- [x] `ac-4` (met): UI có nút Hủy gọi lệnh batch_cancel khi đang apply/move/rename/undo, mockApi hỗ trợ lệnh này, và hiện trạng thái bị hủy (nối với lệnh Tauri đã thêm ở member tauri-runtime).
- [x] `ac-5` (met): mockApi khớp hành vi backend (query/onlyNew/excludeIds, lỗi bad_rule/blocked, bỏ đăng ký đúng handler) (m9); hộp thoại xác nhận có focus trap và Escape, checkbox nhóm trùng có tên accessible phân biệt, chuỗi tiếng Việt hard-code chuyển vào strings.ts (m10).
- [x] `ac-6` (met): Có test tự động so khớp types.ts với DTO Rust (hợp đồng), smoke_app.py dùng thư mục dữ liệu tạm và chờ theo điều kiện, test Rename dùng fake timers, test_generate.py không phụ thuộc Path.cwd().anchor (m11, m12).

## Required checks

- [x] `check-suite` (full): Toàn bộ test UI — pass (2026-12-17 22:12:51 +07:00)
- [x] `chk-ui` (focused): Test UI vitest — pass (2026-12-17 22:12:34 +07:00)
- [x] `chk-tools` (focused): Test fixture generator — pass (2026-12-17 22:12:37 +07:00)
- [x] `chk-build` (full): tsc và vite build — pass (2026-12-17 22:12:53 +07:00)

## Evidence

- `chk-ui` — pass (2026-12-17 22:12:34 +07:00): npm test — exit 0
- `chk-tools` — pass (2026-12-17 22:12:37 +07:00): python -m pytest tools/fixtures/tests -q — exit 0
- `check-suite` — pass (2026-12-17 22:12:51 +07:00): npm test — exit 0
- `chk-build` — pass (2026-12-17 22:12:53 +07:00): npm build — exit 0
