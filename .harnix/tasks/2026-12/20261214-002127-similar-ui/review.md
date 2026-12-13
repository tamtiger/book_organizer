# Giao diện nghi trùng, so sánh và cài đặt quy tắc

- **ID:** 20261214-002127-similar-ui
- **Mode:** full
- **Epic:** 20261214-002125-v02-similar
- **Status:** completed/finishing
- **Created:** 2026-12-14 00:21:27 +07:00
- **Updated:** 2026-12-14 00:40:02 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 6/6 met or waived |
| Required checks | 100% | 6/6 passed |
| Residual risks | 1 | r-residual: low |

## Goal

Giao diện nghi trùng, so sánh và cài đặt quy tắc

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `crates/core/src/service.rs` | modified | +23 / -0 |
| `src-tauri/src/core.rs` | modified | +38 / -2 |
| `src-tauri/src/lib.rs` | modified | +35 / -2 |
| `src-tauri/tests/core.rs` | modified | +73 / -0 |
| `ui/dist/.gitkeep` | added | - |
| `ui/src/App.tsx` | modified | +7 / -1 |
| `ui/src/api.ts` | modified | +13 / -0 |
| `ui/src/format.ts` | modified | +5 / -0 |
| `ui/src/mockApi.ts` | modified | +51 / -1 |
| `ui/src/screens/GroupsScreen.tsx` | modified | +1 / -0 |
| `ui/src/screens/SettingsScreen.tsx` | added | - |
| `ui/src/screens/SimilarScreen.tsx` | added | - |
| `ui/src/strings.ts` | modified | +47 / -1 |
| `ui/src/styles.css` | modified | +12 / -0 |
| `ui/src/types.ts` | modified | +31 / -0 |
| `ui/tests/fakes.ts` | added | - |
| `ui/tests/screens.test.tsx` | modified | +6 / -1 |
| `ui/tests/selection.test.ts` | modified | +1 / -1 |
| `ui/tests/settings.test.tsx` | added | - |
| `ui/tests/similar.test.tsx` | added | - |

## Acceptance criteria

- [x] `ac-1` (met): Màn hình Nghi trùng liệt kê các nhóm từ `similar_groups`: mỗi nhóm hiện loại (Khác phiên bản, Khác định dạng, Dung lượng gần nhau, Tên gần giống) bằng tiếng Việt, lý do, và thẻ so sánh cạnh nhau cho từng file (tên file, định dạng, dung lượng, ngày sửa, ổ); bản được gợi ý giữ có nhãn "Gợi ý giữ" cùng lý do; nhóm khác phiên bản/định dạng ghi rõ "mặc định giữ cả hai"; có thể lọc theo loại; khi không có nhóm thì hiện trạng thái rỗng.
- [x] `ac-2` (met): Màn hình Nghi trùng không có bất kỳ nút xóa nào: mỗi nhóm chỉ có "Mở thư mục" cho từng file và "Không phải trùng" (bỏ qua nhóm); bấm "Không phải trùng" gọi `dismiss_similar` và nhóm biến mất khỏi danh sách; nếu `skippedBlocks` > 0 hiện cảnh báo nêu số file chưa được so sánh.
- [x] `ac-3` (met): Màn hình Cài đặt cho sửa: danh sách thư mục ưu tiên (thêm bằng hộp thoại chọn thư mục, xóa từng mục), thứ tự định dạng (đưa lên/xuống), ngưỡng giống tên, ngưỡng chênh dung lượng %, giới hạn khối; bấm Lưu gọi `save_settings`, thành công hiện "Đã lưu", lỗi `bad_settings` hiện thông báo tiếng Việt của máy chủ và giữ nguyên giá trị người dùng đang nhập.
- [x] `ac-4` (met): Màn hình Nhóm trùng chắc chắn hiện thêm định dạng của từng bản; thanh điều hướng có thêm "Nghi trùng" và "Cài đặt"; sau khi quét xong danh sách nghi trùng được tải lại khi mở màn hình.
- [x] `ac-5` (met): Lệnh "Mở thư mục" (`reveal`) chỉ mở được file đã có trong cơ sở dữ liệu: đường dẫn lạ bị từ chối bằng mã `unknown_path` và không chạy tiến trình nào; đường dẫn hợp lệ gọi Explorer với đối số `/select,` và đường dẫn đó; các lệnh Tauri mới `similar_groups`, `dismiss_similar`, `get_settings`, `save_settings`, `reveal` được đăng ký.
- [x] `ac-6` (met): Toàn bộ test giao diện, test Rust của workspace, build giao diện, clippy và rustfmt đều sạch; app khởi động được (smoke) với giao diện mới.

## Required checks

- [x] `check-1` (focused): Test giao diện tập trung: màn hình Nghi trùng, Cài đặt, điều hướng (ac-1..ac-4) — pass (2026-12-14 00:39:10 +07:00)
- [x] `check-2` (focused): Test Rust lệnh reveal an toàn và dịch vụ (ac-5) — pass (2026-12-14 00:39:12 +07:00)
- [x] `check-3` (full): Toàn bộ test workspace — pass (2026-12-14 00:39:36 +07:00)
- [x] `check-4` (full): Toàn bộ test giao diện và build tsc/vite — pass (2026-12-14 00:39:47 +07:00)
- [x] `check-5` (focused): Build giao diện (kiểm kiểu strict) — pass (2026-12-14 00:39:15 +07:00)
- [x] `check-6` (focused): Smoke: ứng dụng khởi động với giao diện mới — pass (2026-12-14 00:39:23 +07:00)

## Decisions

- **d-reveal-known-only** — reveal chỉ mở file có trong DB, dùng explorer.exe /select, với raw_arg và loại đường dẫn chứa dấu nháy
  - _Why:_ Webview không được dùng lệnh này để chạy hay mở đường dẫn tùy ý
- **d-no-delete-similar** — Màn hình nghi trùng chỉ có Mở thư mục và Không phải trùng; không có thao tác xóa
  - _Why:_ Nhóm nghi trùng nội dung khác nhau; người dùng tự xử lý trong Explorer (quyết định d-similar-not-deletable của task trước)

## Residual risks

- **r-residual** (low) — Reveal dùng explorer.exe với raw_arg trên đường dẫn đã kiểm với chỉ mục (chưa kiểm thử Explorer thật); giao diện chưa được người dùng xem trực quan; thư mục ưu tiên so khớp theo tiền tố chuỗi, không chuẩn hóa junction

## Evidence

- `check-1` — pass (2026-12-14 00:39:10 +07:00): npm test -- tests/similar.test.tsx tests/settings.test.tsx tests/screens.test.tsx — exit 0
- `check-2` — pass (2026-12-14 00:39:12 +07:00): cargo test -p bo_app --test core — exit 0
- `check-5` — pass (2026-12-14 00:39:15 +07:00): npm build — exit 0
- `check-6` — pass (2026-12-14 00:39:23 +07:00): python -B tools/e2e/smoke_app.py — exit 0
- `check-3` — pass (2026-12-14 00:39:36 +07:00): cargo test — exit 0
- `check-4` — pass (2026-12-14 00:39:47 +07:00): npm test — exit 0
