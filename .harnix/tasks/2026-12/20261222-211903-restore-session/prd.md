# Mở lại app vẫn còn thư mục và nhóm trùng

## Mục tiêu
Danh sách thư mục đã quét và nhóm trùng được nạp lại từ cơ sở dữ liệu khi mở app (F12).

## Ngoài phạm vi
- Không tự quét lại khi mở app.

## Tiêu chí nghiệm thu
- `ac-1`: Sau khi quét, đóng rồi mở lại app: màn Quét liệt kê đúng các thư mục của lần quét gần nhất và bấm "Bắt đầu quét" được ngay.
- `ac-2`: Mở lại app: màn Nhóm trùng hiện đúng số nhóm như trước khi đóng, lựa chọn mặc định theo quy tắc giữ.
- `ac-3`: Thư mục đang không truy cập được vẫn hiện trong danh sách kèm nhãn và không làm lỗi việc nạp.

## Giả định và rủi ro
`Core.last_scan_roots` đã có; cần kiểm xem đã có lệnh IPC cho UI chưa trước khi thêm.

## Nguồn
Báo cáo test UI: `.harnix/tmp/ui-test-report/report.md`.
