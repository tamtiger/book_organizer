# 04. Phát hiện file trùng

## Phễu nhiều tầng
| Tầng | Cách làm | Kết quả | Chi phí |
|---|---|---|---|
| 1 | Nhóm theo dung lượng (byte) | Loại file có dung lượng duy nhất | Rất thấp |
| 2 | Hash phần đầu + cuối (vd. 64 KB mỗi đầu) | Loại tiếp file khác nhau | Thấp |
| 3 | Hash toàn bộ (BLAKE3) | **Trùng chắc chắn** | Trung bình |
| 4 | Tên chuẩn hóa + so khớp gần đúng (có blocking) | **Nghi trùng (tên)** | Thấp |
| 5 | Metadata (tiêu đề + tác giả là chính; ISBN chỉ phụ vì hiếm: spike S1 thấy 0–11% file có ISBN) | **Cùng sách, khác bản** | Thấp |
| 6 | Dung lượng chênh nhỏ (±x%) trong cùng nhóm tên gần giống | **Nghi trùng (dung lượng)** | Thấp |

Tầng 4 đến 6 chỉ cho gợi ý, không bao giờ tự xóa.

## Chuẩn hóa tên
Chuẩn hóa NFC, bỏ dấu tiếng Việt, hạ chữ thường, bỏ phần mở rộng, bỏ hậu tố sao chép như `(1)`, `- Copy`, bỏ ký tự phân cách, gộp khoảng trắng.

**Giữ lại** các token phân biệt phiên bản: năm (`2019`), số lần xuất bản (`2nd`, `3rd edition`, `ed. 4`), số phiên bản (`v2`, `vol 3`, `tập 2`). Hai tên chỉ khác nhau ở các token này **không** vào nhóm "nghi trùng (tên)" mà vào nhóm "cùng sách khác phiên bản" (chỉ gợi ý, mặc định giữ cả hai). Từ rác như `final` được bỏ.

So khớp gần đúng bằng hệ số Dice trên tập token (`similar.rs`, hợp nhóm bằng union-find) với ngưỡng cấu hình `name_threshold`, mặc định thận trọng.

## Blocking (tránh so sánh O(n²))
Không so từng cặp trên toàn bộ file. Chia khối trước, chỉ so trong khối:
- Khối theo tập token hiếm nhất của tên (hoặc n-gram ký tự đầu sau chuẩn hóa).
- Khối theo ISBN, theo (tác giả chuẩn hóa).
- Một file có thể thuộc nhiều khối; khối quá lớn (> `max_block`, mặc định 300) bị **bỏ qua** và được đếm trong thống kê (`skipped_blocks`, `skipped_files`); chưa chia nhỏ thêm.
Mục tiêu: 50.000 file so khớp tên trong thời gian cùng bậc với quét (xác minh bằng benchmark ở v0.2).

## Phân loại nhóm trùng
- **Exact**: hash toàn bộ giống nhau. Cho phép xóa hàng loạt (vào Thùng rác).
- **Cùng sách khác định dạng**: ví dụ EPUB và PDF của một sách. Mặc định giữ cả hai, chỉ gợi ý.
- **Cùng sách khác phiên bản**: khác năm/lần xuất bản. Mặc định giữ cả hai.
- **Nghi trùng**: tên hoặc dung lượng giống. Bắt buộc duyệt tay từng nhóm.

## Quy tắc chọn bản giữ (cấu hình, xếp theo ưu tiên)
1. Thư mục được đánh dấu "ưu tiên": khớp theo đường dẫn đầy đủ (tiền tố) hoặc theo tên thư mục thành phần (ví dụ `Selfhelp`, không phân biệt hoa thường).
2. Thư mục đã phân loại: file nằm trong thư mục chủ đề/con (ví dụ `Selfhelp`, `Kien thuc`) được ưu tiên hơn file nằm trực tiếp trong thư mục chưa phân loại (`Other`, `Downloads`, `Inbox`, `Chưa phân loại`, `Tải về`, `New`, `Temp`...).
3. Định dạng ưu tiên (mặc định: EPUB > PDF > MOBI > khác; cấu hình được).
4. Tên file đầy đủ thông tin hơn: có dấu hiệu bản scan (`scan`), có tác giả sau ` - ` (hoặc ` – `), có năm; tên có hậu tố sao chép `(1)`, `- Copy`, `Copy of` bị xếp sau khi tên có thông tin hữu ích.
5. Metadata đầy đủ hơn.
6. Dung lượng lớn hơn (giả định chất lượng cao hơn) khi cùng định dạng.
7. Ngày tạo cũ hơn khi mọi thứ còn lại bằng nhau. Dùng ngày tạo thay vì ngày sửa vì ngày sửa dễ bị đổi khi sao chép; nếu hai giá trị chênh nhau bất thường thì không dùng tiêu chí này.

Sau các tiêu chí trên là đường dẫn ngắn hơn, rồi thứ tự chữ cái. Mỗi lần gợi ý hiển thị **lý do** ("giữ vì: thư mục đã phân loại", "giữ vì: tên file đầy đủ thông tin hơn", ...).

Danh sách thư mục chưa phân loại ở mục 2 và lựa chọn ưu tiên bản scan/bản không scan ở mục 4 cấu hình được trong Cài đặt (`uncategorizedFolders`, `preferScanNames`); mặc định ưu tiên bản có dấu hiệu scan và dùng danh sách `Other`, `Downloads`, `Inbox`, `Chưa phân loại`, `Tải về`, `New`, `Temp`...

## Trường hợp biên
- Hardlink/symlink/junction: nhận diện qua `link_count`/file ID và không tính là bản trùng thật; không cộng vào dung lượng thu hồi.
- File 0 byte: nhóm riêng "file rỗng", không tính là trùng.
- File đang bị khóa hoặc không đủ quyền: bỏ qua, ghi vào báo cáo lỗi.
- File cloud-only (placeholder): không đọc nội dung, bỏ qua và báo cáo (xem FR-4b).
- Va chạm hash: BLAKE3 rất khó va chạm. Tùy chọn so sánh từng byte cho xóa hàng loạt là thiết kế, **chưa có trong v1**: quyết định xóa dựa vào hash toàn bộ.
- Khác ổ đĩa: không ảnh hưởng thuật toán, chỉ ảnh hưởng chi phí đọc.
- Trùng nội dung nhưng khác khung (ví dụ EPUB là file zip với dấu thời gian khác): không phải trùng chắc chắn, rơi vào "cùng sách" qua metadata.

## Hiệu năng
- Đọc theo khối, không nạp cả file vào RAM.
- Cache hash theo (file ID, dung lượng, ngày sửa).
- Hash chạy **một luồng** (đọc tuần tự); chưa có chế độ song song cho tới khi đo theo từng loại ổ (spike S3: HDD external chậm đi khi đọc song song). File là hardlink của nhau chỉ hash một lần.
