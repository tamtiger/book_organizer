# 06. Luồng UX

## Màn hình chính
1. **Bắt đầu**: chọn thư mục gốc, cấu hình loại trừ, chọn chế độ (Tìm trùng / Phân loại / Cả hai).
2. **Đang quét**: thanh tiến độ theo bước (liệt kê, hash, đọc metadata), nút **Hủy quét** (kết quả đã quét được giữ lại), số file lỗi. Chưa có nút tạm dừng ở v1.
3. **Tổng quan**: số file, nhóm trùng, dung lượng có thể thu hồi, số sách đã gợi ý chủ đề, số mục cần xem.
4. **Trùng lặp**: danh sách nhóm, lọc theo loại (chắc chắn / nghi trùng), so sánh cạnh nhau, chọn bản giữ.
5. **Chủ đề**: cây chủ đề bên trái, danh sách sách bên phải, kéo thả để đổi chủ đề, hàng chờ "Cần xem".
6. **Kế hoạch**: danh sách thao tác (di chuyển/đổi tên/xóa) với trước → sau, bỏ chọn từng mục, cảnh báo xung đột.
7. **Lịch sử**: các lô đã áp dụng, nút hoàn tác từng lô.
7b. **Đổi tên hàng loạt**: chọn file, xếp các quy tắc (làm sạch, mẫu, tìm/thay), bảng xem trước trước → sau theo thời gian thực, đánh dấu xung đột và mục thiếu dữ liệu, lưu bộ quy tắc; nút "Tạo kế hoạch" dẫn tới màn hình Kế hoạch.
8. **Cài đặt**: định dạng, ngưỡng, quy tắc giữ bản, mẫu đặt tên, AI local/cloud.

## Luồng chính
`Chọn thư mục → Quét → Tổng quan → Duyệt trùng + duyệt chủ đề → Xem kế hoạch → Áp dụng → (Hoàn tác nếu cần)`

## Nguyên tắc an toàn trong UI
- Không có nút nào xóa hoặc di chuyển trước màn hình Kế hoạch.
- Màn hình Kế hoạch luôn hiển thị tổng số thao tác và dung lượng bị ảnh hưởng.
- "Xóa" chỉ đưa vào Thùng rác Windows; hiển thị rõ điều này. Mục không thể vào Thùng rác (ổ mạng, file quá lớn, cloud-only) bị chặn và ghi rõ lý do, không bao giờ xóa vĩnh viễn. Cảnh báo: hoàn tác xóa chỉ được khi Thùng rác chưa bị dọn.
- Hành động hàng loạt cần xác nhận kèm con số cụ thể ("Chuyển 1.240 file vào Thùng rác?").
- Cảnh báo trước khi áp dụng nếu thư mục nằm trong thư mục đồng bộ cloud (di chuyển sẽ kích hoạt đồng bộ hàng loạt) hoặc có thể đang được app khác (Calibre, app đọc sách) quản lý: đường dẫn của chúng sẽ bị hỏng. Thiết kế: phát hiện thư viện Calibre (có `metadata.db` cùng cấu trúc `Tác giả/Sách (id)`) trong thư mục quét thì cảnh báo và mặc định loại trừ; **chưa có trong v1** (xem tài liệu 02).
- Màn hình Chủ đề chỉ hiển thị đề xuất; nút "Tạo kế hoạch sắp xếp" dẫn tới màn hình Kế hoạch, nơi xem trước, chỉnh từng mục, rồi bấm **Áp dụng** mới di chuyển file. Có thể áp dụng theo lô nhỏ (một chủ đề) để thử trước.
- Sau khi áp dụng: hiện tóm tắt kết quả, thao tác lỗi, và đường tắt hoàn tác.
- **Hủy lô đang chạy**: trong lúc áp dụng, di chuyển, đổi tên hoặc hoàn tác có nút **Hủy lô đang chạy** (lệnh `batch_cancel`). Lô dừng giữa hai file; các file đã xử lý được giữ nguyên và hoàn tác được trong Lịch sử, và giao diện nói rõ "đã hủy giữa chừng".
- **Bảng dài chỉ vẽ một phần**: xem trước di chuyển/đổi tên hiển thị từng đợt dòng, có chú thích "Hiển thị n / t dòng" và nút **Hiện thêm dòng**; các dòng chưa hiện **vẫn được áp dụng** nếu đang được chọn.
- Hộp thoại xác nhận (Modal) giữ tiêu điểm bàn phím trong hộp, đóng bằng Escape; toàn bộ chuỗi giao diện nằm ở `ui/src/strings.ts`.

## Trạng thái rỗng và lỗi
- Không tìm thấy trùng: hiển thị thông báo tích cực, vẫn cho chuyển sang phân loại.
- File không đọc được: danh sách riêng với lý do (khóa, thiếu quyền, hỏng, chỉ có trên cloud).
- Khởi động lại sau khi sập giữa lúc áp dụng: app tự đối chiếu journal với đĩa lúc khởi động (`recover`) để đưa các thao tác dở dang về trạng thái nhất quán; lô hiện trong Lịch sử để xem và hoàn tác.
- Mất ổ đĩa giữa chừng: tạm dừng, thông báo, cho tiếp tục khi ổ quay lại.

## Khả năng truy cập
Điều khiển bằng bàn phím cho danh sách dài, tương phản đủ, không chỉ dựa vào màu để phân biệt trùng chắc chắn và nghi trùng.
