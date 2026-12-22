# Màn Phân loại mới theo hướng A

## Mục tiêu
Màn Phân loại ba cột (cây chủ đề, bảng sách, chi tiết) với nút "Đúng" để nhận gợi ý từng cuốn; tách component lớn (F7, F14).

## Ngoài phạm vi
- Không đổi thuật toán phân loại.
- Không làm chế độ duyệt dạng thẻ (hướng B).

## Tiêu chí nghiệm thu
- `ac-1`: Ở 1180 px thấy đồng thời cây chủ đề thu gọn được, bảng ít nhất 8 sách và khung chi tiết; ở 900 px bảng sách vẫn thấy ngay khi mở màn, cây chủ đề mở bằng nút.
- `ac-2`: Sách có gợi ý hiện lý do và nút "Đúng"; bấm thì sách được gán tay với chủ đề đó và chuyển sang dòng kế.
- `ac-3`: Bảng phân trang 100 dòng: ở bất kỳ trang nào số dòng trong DOM không quá 100; lựa chọn giữ qua trang.
- `ac-4`: Mọi thao tác hiện có (gán, ghi nhớ, gán cả thư mục, thẻ, gỡ gán, loại trừ, khôi phục, nhóm tự động, sách mới, CSV, di chuyển) vẫn làm được.
- `ac-5`: Duyệt được danh sách, chọn và nhận gợi ý chỉ bằng bàn phím, có vòng focus nhìn thấy được.

## Giả định và rủi ro
Phụ thuộc task phân loại trung thực (trường nguồn gán) và nền UI.

## Nguồn
Báo cáo test UI: `.harnix/tmp/ui-test-report/report.md`.
