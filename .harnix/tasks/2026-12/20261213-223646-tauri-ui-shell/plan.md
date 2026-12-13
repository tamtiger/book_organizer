# Implementation Plan: Giao diện Tauri

## Execution Slices

Mỗi slice: test RED trước, rồi GREEN.

- [x] [check-1] Slice 1 (ac-1): `bo_core::service` (`Service`, nhận `Box<dyn Recycler>`): `scan`, `groups`, `preview`, `apply`, `history`, `undo`, `recover`. RED: `crates/core/tests/service.rs` trên fixture với recycler giả.
- [x] [check-1] Slice 2 (ac-2): DTO serde camelCase và `ErrorDto`. RED: `crates/core/tests/contract.rs` so với mẫu JSON cố định.
- [x] [check-3] Slice 3 (ac-3): `src-tauri` (`bo_app`): các lệnh Tauri, trạng thái `AppState`, thread quét nền, sự kiện `scan-progress`, `recover` khi khởi động. RED: `src-tauri/tests` hoặc test trong crate cho các hàm xử lý lệnh.
- [x] [check-7] Slice 4 (ac-4): scaffold `ui/` (Vite + React + TS, vitest) và logic chọn thuần trong `ui/src/selection.ts`. RED: `ui/tests/selection.test.ts`.
- [x] [check-7] Slice 5 (ac-5): `ui/src/api.ts` (bọc `invoke`, có bản giả) và bốn màn hình. RED: `ui/tests/screens.test.tsx`.
- [x] [check-4] Slice 6 (ac-6): `npm run build` (tsc nghiêm ngặt + vite) sạch.
- [x] [check-6] Slice 7 (ac-7): `tools/e2e/smoke_app.py` build, khởi chạy `bo_app`, tìm cửa sổ `Book Organizer`, kiểm tiến trình sống, tắt.
- [x] [check-5] Slice 8: `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check` sạch.

## Patterns to Mirror
- `crates/core/src/executor.rs`, `recycle.rs`: trait `Recycler` để tiêm recycler giả khi test.
- `crates/core/tests/executor.rs`: dựng fixture tạm, DB file, `FakeBin`.
- `tools/e2e/check_scan.py`: script e2e Python dùng thư mục tạm và in số liệu, không in đường dẫn.
- `docs/06-ux-flow.md`: tên màn hình, quy tắc an toàn trong UI.

## NOT Building
- Màn hình Chủ đề, phân loại, đổi tên hàng loạt, Cài đặt, so sánh cạnh nhau, "nghi trùng" (v0.2 trở đi).
- Tạm dừng/tiếp tục quét trong UI (lõi có `pause` nhưng UI chỉ có Hủy ở v0.1).
- Cảnh báo thư mục cloud/Calibre, danh sách file không đọc được (task sau).
- Đóng gói installer, ký, tự cập nhật; i18n; chủ đề tối.

## Guardrails & Invariants
- Không có nút xóa/di chuyển nào trước màn Kế hoạch; Áp dụng luôn qua xác nhận nêu số cụ thể.
- UI nói rõ "xóa" = Thùng rác Windows; mục bị chặn hiện lý do.
- Lõi không bị sửa hành vi: chỉ thêm module `service` và serde.
- Lệnh Tauri không chặn luồng UI; lỗi trả `ErrorDto` có mã, không chứa đường dẫn tuyệt đối.
- Không commit `node_modules`, `ui/dist` (trừ `.gitkeep`), `target`.
- Tuân thủ AGENTS.md và `.harnix/spec/guides/`.

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2 | check-1 | `cargo test -p bo_core --test service --test contract` | focused |
| ac-4, ac-5 | check-7 | `npm test -- tests/selection.test.ts tests/screens.test.tsx` (cwd `ui`) | focused |
| ac-4, ac-5 | check-2 | `npm test` (cwd `ui`) | full |
| ac-3 | check-3 | `cargo test -p bo_app` | focused |
| ac-6 | check-4 | `npm run build` (cwd `ui`) | focused |
| ac-6 | check-5 | `cargo test` | full |
| ac-7 | check-6 | `python -B tools/e2e/smoke_app.py` | focused |

## Premortem
Dễ thất bại nhất: UI đẹp trên giả lập nhưng hợp đồng JSON lệch với Rust, hoặc app không khởi động. Chặn bởi ac-2 (mẫu JSON cố định ở phía Rust, cùng mẫu dùng trong fixture của UI) và ac-7 (smoke khởi chạy thật).
