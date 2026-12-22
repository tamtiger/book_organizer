# Gộp màn Trùng lặp và giảm báo sai

## Mục tiêu
Một màn Trùng lặp gồm giống hệt, nghi trùng và kế hoạch; nhận ra bộ nhiều tập, phân trang, khôi phục nhóm đã bỏ qua (F5, F6, F13, F15, F16).

## Ngoài phạm vi
- Không tự xóa file nghi trùng.
- Không so nội dung bên trong sách.

## Tiêu chí nghiệm thu
- `ac-1`: Các tập hoặc phần khác số của cùng một bộ không còn thành nhóm trùng; trên bộ 50 ca ở phụ lục B (dựng lại bằng tên giả), số báo sai giảm từ 11 xuống không quá 3 và không mất ca hợp lý nào.
- `ac-2`: Nghi trùng phân trang 20 nhóm; số nhóm trong DOM không quá 20.
- `ac-3`: Nhóm đã bấm "Không phải trùng" xem lại được trong tab "Đã bỏ qua" và khôi phục được.
- `ac-4`: Nhóm giống hệt có tên khác số tập hoặc phần hiện cảnh báo và không chọn sẵn bản nào để bỏ.
- `ac-5`: Nhãn "Bạn đã chọn giữ bản này" chỉ hiện khi người dùng thật sự chọn.
- `ac-6`: Từ một màn Trùng lặp: chọn bản giữ, xem kế hoạch, áp dụng có xác nhận, hoàn tác được trong Lịch sử.

## Giả định và rủi ro
Siết gom nhóm có thể bỏ sót trùng thật: các ca hợp lý trong mẫu là test giữ.

## Nguồn
Báo cáo test UI: `.harnix/tmp/ui-test-report/report.md`.
