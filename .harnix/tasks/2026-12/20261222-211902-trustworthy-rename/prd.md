# Đổi tên không chọn sẵn tên đáng ngờ

## Mục tiêu
Tên mới lấy từ metadata rác được đánh dấu và không chọn sẵn; thông báo đếm file đúng (F4, F19).

## Ngoài phạm vi
- Không tra cứu ISBN hay nguồn ngoài.
- Không đổi cú pháp mẫu.

## Tiêu chí nghiệm thu
- `ac-1`: Trong xem trước, dòng có tiêu đề mặc định của phần mềm (ví dụ "New Microsoft Excel Worksheet", "Microsoft Word - x.docx"), tiêu đề là tên tệp nháp, hoặc không chung từ nào đáng kể với tên cũ hiện lý do và không được chọn sẵn.
- `ac-2`: Người dùng vẫn tự chọn được dòng đáng ngờ; "Chọn tất cả" trong xem trước không tự bật lại các dòng đó; thanh tổng kết nêu số dòng cần xem và lọc được riêng chúng.
- `ac-3`: Hoàn tác một lô hoán đổi 2 file báo 2 file; "Gỡ gán" báo số file đã gỡ, không báo đã gán.

## Giả định và rủi ro
Ngưỡng "khác xa tên cũ" là chỗ rủi ro: đo trên bộ tên thật trước khi chốt.

## Nguồn
Báo cáo test UI: `.harnix/tmp/ui-test-report/report.md`.
