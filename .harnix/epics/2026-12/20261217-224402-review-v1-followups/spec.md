# Phạm vi epic: sửa các vấn đề còn lại sau review epic v1

Nguồn: báo cáo kết thúc epic `20261217-205449-review-v1-fixes`, review độc lập của epic đó, và các rủi ro mở R21–R24 trong `docs/08-risks-open-questions.md`. Mỗi member phải đối chiếu lại với code hiện tại trước khi `ready`; mục nào không tái hiện được thì ghi lại và giữ test bất biến, không sửa mù.

## 1. core-followups (crates/core)
- R21: `hasher.rs` dùng `UPDATE ... WHERE (IDENT) = ? AND size = ?` nên không dùng được index `files_identity` (O(n²), 9,4 giây cho 5.000 file). Cập nhật theo khóa có index (id/rowid hoặc cột định danh có index). Đo trước/sau bằng `tests/perf.rs`; kết quả hash không đổi.
- R22: `recover_moves` sau khi sập giữa "đã copy" và "recycle nguồn" ghi `failed/both_exist` và không undo được. Phân biệt bằng size và mtime (hoặc hash) rồi chuyển về trạng thái theo dõi được và undo được như `source_not_removed`; không xóa gì khi không chắc.
- R23: digest xem trước đổi tên chỉ nằm trong bộ nhớ, mất khi khởi động lại. Lưu bền (bảng kv/settings hiện có) để `rename_plan_changed` còn hiệu lực sau khi mở lại app, kèm dọn khi hết hạn.
- F2 (reviewer): một thư mục con không đọc được ổn định khiến root đó không bao giờ dọn hàng đã mất. Chỉ giữ lại các dòng nằm dưới thư mục lỗi; vẫn dọn các dòng khác của root.
- F4: hủy undo trước khi hoàn tác được file nào không được đổi lô sang `partially_undone`.
- F5: lô bị người dùng hủy phải có trạng thái riêng (ví dụ `cancelled`), không hiện là `interrupted` (dở dang do sự cố). Tương thích ngược với dữ liệu cũ; UI dịch trạng thái ở member 2.
- F6: `service_move.rs check_exact_dests` kiểm tra chuỗi đã trim nhưng truyền chuỗi chưa trim: dùng cùng một giá trị.

## 2. shell-followups (src-tauri và ui/)
- F3: `core.rs` xả `busy` rồi mới phát `scan-finished`, nên một lần quét mới có thể chen vào giữa và `scan-progress` mới đến trước `scan-finished` cũ. Đóng khe hở (ví dụ giữ khóa `running` qua cả hai bước hoặc đánh số lần quét trong sự kiện) mà không làm lại lỗi M3 (apply ngay sau `scan-finished` bị từ chối).
- F7: `mergeSelection` giữ dấu chọn cũ cả khi người dùng chủ động quét lại hoặc đổi luật giữ file. Chỉ quét do watcher mới được giữ dấu chọn; quét thủ công hoặc đổi luật áp lại mặc định.
- UI dịch trạng thái lô mới từ F5 (lịch sử) bằng chuỗi trong `strings.ts`.

## Ngoài phạm vi (cần máy thật của bạn)
- R24: hộp thoại "xóa vĩnh viễn" của Windows khi mục quá lớn cho Thùng rác. Chưa kiểm chứng được nếu không có máy thật và thư mục lớn.
- pCloud: app chưa nhận diện pCloud (spike S3 chưa chạy trên pCloud thật).
- Đóng gói NSIS và chạy thử trên máy sạch.
- Ổ đĩa `D:` gần đầy khi build: xử lý cấu hình build riêng (không thuộc epic này).

## Thứ tự
core-followups → shell-followups (UI cần trạng thái lô mới của core).
