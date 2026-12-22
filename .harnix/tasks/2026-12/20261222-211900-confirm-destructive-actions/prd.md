# Hỏi xác nhận trước mọi thao tác xóa

## Mục tiêu
Xóa chủ đề, bỏ thư mục khỏi phân loại và xóa bộ quy tắc chỉ chạy sau khi người dùng đồng ý; đổi tên chủ đề dùng hộp thoại của app (phát hiện F1).

## Ngoài phạm vi
- Không thêm quyền dialog mới cho webview.
- Không thêm hoàn tác cho xóa chủ đề.

## Tiêu chí nghiệm thu
- `ac-1`: Bấm × ở một chủ đề mở hộp thoại nêu tên chủ đề và số sách sẽ mất gán; chọn Hủy hoặc nhấn Escape thì chủ đề và các gán còn nguyên; chỉ khi chọn Xóa thì chủ đề mới bị xóa.
- `ac-2`: Bấm "Bỏ thư mục" mở hộp thoại nêu đường dẫn thư mục; Hủy thì không file nào bị ẩn.
- `ac-3`: Bấm "Xóa bộ" mở hộp thoại nêu tên bộ quy tắc; Hủy thì bộ quy tắc còn nguyên.
- `ac-4`: Đổi tên chủ đề dùng hộp thoại của app có ô nhập điền sẵn tên cũ; Hủy giữ tên cũ; mã trong `ui/src` không còn gọi `window.confirm` hay `window.prompt`.
- `ac-5`: Trên app Tauri thật, ba thao tác xóa với lựa chọn Hủy không làm đổi dữ liệu và console không có lỗi `dialog.message not allowed`.

## Giả định và rủi ro
- validated: `window.confirm` trong app thật là hàm async của plugin dialog, thiếu quyền `dialog:allow-message`, nên `!window.confirm(...)` luôn false; test hiện mock bản đồng bộ.
- validated: xóa chủ đề xóa theo cascade cả gán và thẻ (`store.rs:156,199`); chủ đề còn chủ đề con bị từ chối.
- validated: app thật điều khiển được bằng Playwright global qua CDP, chạy với `BO_DATA_DIR` tạm.
- assumed: số sách của chủ đề lá trong `TopicDto` đủ để nêu số gán sẽ mất; nếu sai thì hộp thoại ghi sai số, phải kiểm trong slice 1.
- validated: `cargo clippy --workspace --all-targets -- -D warnings` đang fail sẵn với 9 lỗi ở `classify.rs`, `keep.rs`, `scanner.rs`, `topics.rs` (đo 2026-12-22, trước mọi sửa đổi).

## Nguồn
Báo cáo test UI: `.harnix/tmp/ui-test-report/report.md`.
