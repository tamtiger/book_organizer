# Lịch sử, tiến độ quét và Cài đặt dễ hiểu

## Mục tiêu
Lịch sử ghi đúng loại lô và xem được file; quét có tiến độ và chặn đường dẫn sai; Cài đặt nhập được thư mục ưu tiên (F10, F18, F20).

## Ngoài phạm vi
- Không làm tạm dừng quét.

## Tiêu chí nghiệm thu
- `ac-1`: Lô đổi tên hiện là "Đổi tên", lô di chuyển là "Di chuyển", kể cả lô đã có trong cơ sở dữ liệu cũ.
- `ac-2`: Mở một lô thấy danh sách file kèm đường dẫn trước, sau và trạng thái; hoàn tác lô hỏi xác nhận.
- `ac-3`: Trong khi đọc metadata và băm, màn Quét hiện số đã làm trên tổng số và phần trăm, cập nhật ít nhất mỗi 2 giây.
- `ac-4`: Thêm đường dẫn không tồn tại hoặc là file thì bị báo ngay và không vào danh sách.
- `ac-5`: Thư mục ưu tiên nhập được bằng gõ đường dẫn hoặc tên thư mục, hoặc chọn bằng hộp thoại.

## Giả định và rủi ro
Phân biệt lô đổi tên cũ cần dựa trên dữ liệu đã lưu trong `ops`; nếu không đủ thì ghi rõ giới hạn và thêm cột mới cho lô sau.

## Nguồn
Báo cáo test UI: `.harnix/tmp/ui-test-report/report.md`.
