# 01. Tầm nhìn và phạm vi

## Vấn đề
Kho sách số (PDF, EPUB, MOBI, AZW3, DJVU, CHM) thường lộn xộn: tên file không nhất quán (`Sach_final_v2 (1).pdf`), nhiều bản trùng ở nhiều thư mục, không có cấu trúc theo chủ đề. Dọn thủ công tốn hàng giờ và dễ xóa nhầm.

## Người dùng mục tiêu
- Người sưu tầm sách số cá nhân (vài trăm đến vài chục nghìn file; kho thực tế vài trăm GB, phần lớn là PDF, trong đó nhiều PDF là ảnh scan không có lớp text).
- Dùng Windows 10/11, ổ nội bộ là chính, có thể có ổ ngoài hoặc ổ mạng.
- Không nhất thiết rành kỹ thuật: cần giao diện trực quan, có xem trước.

## Mục tiêu
- G1. Tìm file trùng chính xác và nghi trùng, báo dung lượng có thể thu hồi.
- G2. Gợi ý chủ đề cho từng sách và đề xuất cấu trúc thư mục.
- G3. Áp dụng thay đổi an toàn: xem trước, Thùng rác, hoàn tác.
- G4. Chạy được trên kho lớn mà không treo máy (quét nền, cache, tạm dừng được).

## Chỉ số thành công (đề xuất)
Đo trên **phần cứng chuẩn**: máy Windows 10/11, SSD SATA, 8 GB RAM, 4 nhân; kho mẫu 10.000 file, khoảng 50 GB, tối đa 20% file nằm trong nhóm trùng dung lượng. Ổ HDD hoặc ổ mạng được đo riêng và không nằm trong cam kết này.
Kho thực tế của người dùng là vài trăm GB trên nhiều ổ. Chuẩn đo thứ hai (kho lớn): khoảng 50.000 file, 300 GB, SSD; mục tiêu quét lần đầu dưới 30 phút (nhờ phễu size → hash đầu/cuối → hash toàn bộ chỉ cho file trùng kích thước), quét lại dưới 2 phút. HDD external đo riêng.
- Quét 10.000 file trong dưới 5 phút ở lần đầu, dưới 30 giây ở lần quét lại (nhờ cache).
- Nhóm "trùng chắc chắn" có 0 báo nhầm trên bộ fixture (tài liệu 09).
- Phân loại, đo trên tập mẫu do người dùng gán nhãn (tài liệu 09):
  - **Độ chính xác**: trong số sách được gợi ý với độ tin cậy cao, ít nhất 80% khớp nhãn (người dùng chấp nhận không sửa).
  - **Độ phủ**: ít nhất 50% sách có text nhận được gợi ý độ tin cậy cao. Với PDF scan chưa có OCR, mục tiêu độ phủ thấp hơn (đề xuất ≥ 30% qua tên/thư mục) và phần còn lại phải duyệt nhanh nhờ thumbnail; chốt con số sau số đo đầu ở v0.3.
  Hai chỉ số được chốt lại sau khi có số đo đầu tiên ở v0.3.

## Ngoài phạm vi (v1)
- Đọc sách, đồng bộ thiết bị, quản lý thư viện kiểu Calibre đầy đủ.
- OCR cho PDF scan.
- Hỗ trợ macOS/Linux.
- Tải sách, tra cứu bản quyền.
- Tìm trùng cho ảnh, video, nhạc.
- Tôn trọng liên kết của app khác (Calibre, app đọc sách): app không cập nhật thư viện của chúng; xem cảnh báo ở tài liệu 06.

## Định dạng hỗ trợ v1
Gồm `.pdf`, `.epub`, `.mobi`, `.azw3`, `.djvu`, `.chm`. Tài liệu văn phòng `.txt`, `.docx` là **tùy chọn, mặc định tắt**: chỉ tham gia tìm trùng, không phân loại bằng metadata. Mở rộng qua danh sách cấu hình. Khả năng của từng định dạng (trích metadata, DRM) xem ma trận ở tài liệu 09.
