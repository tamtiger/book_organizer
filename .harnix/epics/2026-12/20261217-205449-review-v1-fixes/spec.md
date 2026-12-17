# Phạm vi epic: sửa toàn bộ lỗi từ review v1 và refactor

Nguồn: báo cáo review toàn repo ngày 2026-12-17 (finding có mã B/M/m). Mã [X] = đã xác minh với code, [U] = ứng viên cần tái hiện/xác minh trước khi sửa. Mỗi member phải đối chiếu lại với code hiện tại trước khi `ready`.

## 1. core-data-safety (crates/core)
- B1 [X] `scanner.rs:289-296,314,412-420`: chỉ purge `files` của root khi quét không có lỗi đọc thư mục/metadata; không để cascade xóa `book_meta`/`assignments`.
- M1 [U] `recycle.rs:87,94`, `executor.rs:122,262,303`: undo/recover khớp thêm mtime hoặc hash, tránh khôi phục nhầm mục Thùng rác.
- M2 [U] `mover.rs:596,780-887`: op `failed/source_not_removed` phải được theo dõi và undo được, không để lại bản sao mồ côi.
- M7 [U] `service_rename.rs:242-251`: apply rename gắn với bản xem trước, phát hiện metadata đổi.
- m1 [U] đường dẫn dài `\\?\` cho recycler và tra cứu Thùng rác.
- m2 [U] `.ok()` nuốt lỗi SQLite (`executor.rs:358`, `service_move.rs:138-147`).
- m7 [U] `apply_move_to`/`preview_move_to` nhận đường dẫn tùy ý: kiểm tra hoặc hạ phạm vi.
- m13 [U] `service_export.rs:48`: dọn file tạm khi ghi lỗi.
- Mỗi lỗi: viết test fail trước (test-first), giữ làm regression.

## 2. tauri-runtime (src-tauri, một phần crates/core/service)
- M3 [X] `core.rs:123-133`: xóa cờ `busy` trước khi phát `scan-finished`; phát sự kiện thất bại khi thread quét panic.
- m3 [U] `scan_start`/`check_roots` không chặn UI với ổ mạng offline.
- m4 [U] apply/move/rename/undo có thể hủy, không giữ writer lock vô hạn.
- m5 [U] giới hạn tần suất sự kiện tiến trình (throttle) thay vì mỗi file một event.
- Gộp code lặp: 4 preamble writer-lock/`is_scanning` trong `core.rs`, 2 closure emit trong `lib.rs`.

## 3. core-perf (crates/core)
- M4 [X] transaction và `synchronous` hợp lý cho ghi hash/metadata theo lô (`hasher.rs`, `bookmeta.rs`, `store.rs`). Đo trước/sau bằng `tests/perf.rs`.
- M5 [U] cache hoặc tái dùng vector embed giữa các trang gợi ý/báo cáo (`service_classify.rs`, `service_semantic.rs`).
- m6 [U] PDF không parse toàn bộ hai lần (`metadata.rs:166-201`).
- Ràng buộc: không đổi kết quả phân loại; có số đo.

## 4. ui-fixes (ui/)
- B2 [X] watcher không reset selection nhóm trùng của người dùng (`App.tsx:30-34`).
- M6 [U] `MovePanel.tsx`: xóa `plan` khi `items` đổi.
- M8 [U] `RenameScreen.tsx:275`: không áp dụng hàng đang bị ẩn, hoặc hiển thị đầy đủ/ghi chú "và N hàng nữa".
- m8 [U] Settings NaN; guard thứ tự phản hồi (Rename/Organize); "Accept high" theo bộ lọc; Undo bấm đúp (Rename/Move); unhandled rejection (`addFolder`, `ScanScreen`, `main.tsx`); `ClusterPanel` lỗi giữa chừng.
- m9 [U] `mockApi.ts` khớp hành vi backend.
- m10 [U] focus trap và Escape cho hộp thoại; tên accessible cho checkbox; đưa chuỗi hard-code vào `strings.ts`.
- m11/m12 [U] `tools/e2e/smoke_app.py` dùng DB tạm và chờ theo điều kiện; test Rename dùng fake timers; `test_generate.py` không phụ thuộc `Path.cwd().anchor`.
- Thêm kiểm tra tự động hợp đồng `types.ts` ↔ DTO Rust.

## 5. refactor-docs (chạy cuối, sau khi bốn member trên xong)
- Tách `mover.rs`, `service.rs`, `service_classify.rs`; thu hẹp `pub mod` trong `crates/core/src/lib.rs`; gộp ánh xạ DTO lặp. Không đổi hành vi.
- Lưu trữ `spikes/s1-metadata` (sửa link `docs/spikes/s1-metadata.md` trước); giữ `spikes/s3-drives`.
- Viết lại `README.md`: bỏ "giai đoạn tài liệu", thêm tài liệu 11 vào mục lục, yêu cầu hệ thống, build/chạy/test/e2e, cấu trúc thư mục, đóng gói NSIS. Chạy thử hoặc đối chiếu mọi lệnh.
- Đối chiếu `docs/01..11` với code và cập nhật chỗ lệch (đặc biệt `03-architecture.md`, `07-roadmap.md`, `08-risks-open-questions.md`).

## Lý do 5 member (> 4)
Khác `cwd` và check: `crates/core`, `src-tauri`, `ui/`, tài liệu. Hiệu năng cần đo riêng. Refactor phải chạy sau cùng vì di chuyển code mà các member trước đang sửa.

## Thứ tự
core-data-safety → tauri-runtime → core-perf → ui-fixes → refactor-docs.
