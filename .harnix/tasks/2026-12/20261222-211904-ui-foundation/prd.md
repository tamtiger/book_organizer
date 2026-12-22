# Nền UI mới và bảng xem trước di chuyển

## Mục tiêu
Token thiết kế, thành phần dùng chung và bảng phân trang theo hướng mockup; bảng di chuyển đọc được và bỏ chọn được (F7, F8, F17, F21).

## Ngoài phạm vi
- Không đổi bố cục riêng của màn Phân loại và Trùng lặp (task sau).
- Không thêm thư viện UI.

## Tiêu chí nghiệm thu
- `ac-1`: Màu, khoảng cách, bo góc, cỡ chữ lấy từ biến trong `styles.css`; không còn mã màu viết cứng ngoài khối khai báo biến.
- `ac-2`: Ở cửa sổ 900 và 1180 px, cả giao diện tối và sáng, không màn nào cuộn ngang và điều hướng nhóm thành Chuẩn bị, Dọn dẹp, Hệ thống.
- `ac-3`: Bảng xem trước di chuyển: mỗi dòng hiện tên, thư mục đang ở và thư mục đích đọc được trên tối đa 3 dòng chữ; lọc được dòng bị chặn kèm lý do.
- `ac-4`: Bỏ chọn một dòng trong xem trước thì file đó không bị di chuyển.
- `ac-5`: Hoàn tác di chuyển xóa các thư mục rỗng do chính lô đó tạo và không xóa thư mục nào khác.
- `ac-6`: Đổi tên và Kế hoạch dùng cùng thành phần bảng; chọn dòng được giữ khi chuyển trang.

## Giả định và rủi ro
Thư mục do lô tạo cần được ghi lại để dọn an toàn; nếu phải đổi schema thì thêm migration và test `migration.rs`.

## Nguồn
Báo cáo test UI: `.harnix/tmp/ui-test-report/report.md`.
