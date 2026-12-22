# Phân loại trung thực: gợi ý thay vì tự gán

## Mục tiêu
Bộ chủ đề mẫu không còn tự coi gợi ý là lựa chọn của người dùng; độ tin cậy và độ chính xác phản ánh đúng nguồn gán (F2, F3, F9).

## Ngoài phạm vi
- Không thêm mô hình ngôn ngữ hay dịch vụ ngoài.
- Không tự xóa gán đã có của người dùng.

## Tiêu chí nghiệm thu
- `ac-1`: Bấm "Dùng bộ chủ đề mẫu" chỉ tạo chủ đề; không sách nào được gán cho tới khi người dùng chọn "Gán gợi ý", xem số sách sẽ gán và xác nhận.
- `ac-2`: Lần gán gợi ý hàng loạt có nút hoàn tác, đưa đúng các sách đó về chưa gán và không đụng gán tay.
- `ac-3`: Mỗi sách đã gán hiện nguồn "Tự gán" hoặc "Bạn gán"; sách tự gán không hiện "100%" và không ghi "bạn đã chọn chủ đề này".
- `ac-4`: Độ chính xác chỉ tính trên sách gán tay; chưa có sách gán tay thì màn hình nói chưa đủ dữ liệu.
- `ac-5`: Mở cơ sở dữ liệu cũ: các gán `template` được giữ và hiện là "Tự gán", gán `manual` không đổi.
- `ac-6`: Với bộ ca sai đã ghi ở phụ lục A của báo cáo (dựng lại bằng tiêu đề và tên thư mục giả), số ca bị gợi ý sai ở mức cao hoặc trung bình giảm ít nhất một nửa và các test phân loại hiện có vẫn đạt.

## Giả định và rủi ro
Đây là thay đổi hành vi đã ghi trong hướng dẫn sử dụng. Nguyên nhân gợi ý sai mới là giả thuyết, phải lần từng ca trước khi sửa.

## Nguồn
Báo cáo test UI: `.harnix/tmp/ui-test-report/report.md`.
