# 09. Định dạng và dữ liệu kiểm thử

## Ma trận khả năng theo định dạng (v1)
Ký hiệu: ✔ hỗ trợ, ◐ hạn chế/tùy thư viện (xác minh ở spike S1), ✘ không.

| Định dạng | Tìm trùng (hash) | Metadata nhúng | ISBN | Trích văn bản (vài trang đầu) | Ghi chú |
|---|---|---|---|---|---|
| `.pdf` | ✔ | ✔ (Title, Author, Subject, Keywords) | ◐ (từ metadata/trang đầu) | ✔ nếu có lớp text | **PDF scan chiếm tỷ lệ lớn**: gắn cờ `scan_pdf`, chỉ dùng tên/thư mục + thumbnail (OCR ngoài v1); PDF mã hóa: bỏ qua nội dung |
| `.epub` | ✔ | ✔ (OPF: `dc:title`, `dc:creator`, `dc:subject`, `dc:identifier`, `dc:language`) | ✔ | ✔ | EPUB là zip: hash khác dù cùng nội dung nếu đóng gói lại |
| `.mobi` | ✔ | ✔ (S1: 100% có tiêu đề và tác giả) | ✘ (S1: 0% có ISBN) | ◐ (chưa đo) | Có thể có DRM; không có trong mẫu S1 |
| `.azw3` | ✔ | ✔ (S1: 100% có tiêu đề và tác giả) | ✘ (S1: 1% có ISBN) | ◐ (chưa đo) | Có thể có DRM (không gặp trong mẫu S1): nội dung không đọc được, vẫn tìm trùng được |
| `.djvu` | ✔ | ✘ (S1: chỉ nhận diện magic) | ✘ | ✘ | Dựa vào tên file/thư mục |
| `.chm` | ✔ | ✘ (S1: chỉ nhận diện magic, chưa phân tích bên trong) | ✘ | ✘ (chưa thử) | Dựa vào tên file/thư mục |
| `.txt`, `.docx` | ✔ (tùy chọn, mặc định tắt) | ✘ (v1) | ✘ | ✘ | Chỉ tham gia tìm trùng |

Quy tắc chung:
- File không đọc được metadata vẫn tham gia tìm trùng (hash) và phân loại bằng tên file/thư mục.
- File DRM hoặc mã hóa: ghi cờ, không coi là lỗi.
- Kết quả spike S1 (`docs/spikes/s1-metadata.md`) đã cập nhật các ô ◐ của MOBI, AZW3, DJVU, CHM. Còn ◐ là phần chưa đo: trích văn bản MOBI/AZW3 và ISBN PDF.

## Fixture tổng hợp (sinh bằng script, chạy trong CI)
Bộ sinh tạo thư mục thử nghiệm với kết quả mong đợi (`expected.json`) cho mỗi tình huống:
- Cặp trùng chính xác khác tên, khác thư mục, khác ổ (nếu có).
- Cùng tên khác nội dung (không được vào nhóm trùng chắc chắn).
- Tên tiếng Việt có dấu, NFC/NFD lẫn lộn, ký tự đặc biệt.
- Đường dẫn dài hơn 260 ký tự.
- File bị khóa (mở với chế độ chia sẻ độc quyền), file không đủ quyền.
- Hardlink, symlink, junction.
- File 0 byte.
- File giả lập cloud-only (thuộc tính offline) .
- Cặp "cùng sách khác phiên bản" (`... 2nd edition`, `... 3rd edition`) và "khác định dạng" (EPUB + PDF).
- Kho lớn tổng hợp (10.000–50.000 file nhỏ) cho benchmark và blocking.
- PDF có lớp text và PDF scan thuần ảnh (kiểm tra cờ `scan_pdf`), PDF rất lớn (vài trăm MB) để kiểm tra hash theo khối và RAM ổn định.
- Đổi tên hàng loạt: hai file cùng tên đích, hoán đổi tên A↔B, tên chỉ khác hoa/thường, tên vượt 260 ký tự, ký tự không hợp lệ trên Windows, regex lỗi, file thiếu metadata.
- Kịch bản hoàn tác: sửa/xóa file đích giữa lúc áp dụng và hoàn tác.

## Tập mẫu có nhãn (dữ liệu thật)
- 200–300 sách do chính bạn chọn từ kho thật, đa dạng chủ đề và định dạng, gồm cả sách thiếu metadata và sách tiếng Việt. Vì kho phần lớn là PDF scan, tập mẫu phải có **ít nhất 50% là PDF scan** và các chỉ số độ phủ/độ chính xác được báo cáo **riêng cho PDF có text và PDF scan**.
- Mỗi sách gán nhãn: chủ đề chính trong cây chủ đề của bạn, thẻ phụ (nếu có), và với các cặp trùng thì cặp nào là "cùng sách".
- Lưu dạng CSV (đường dẫn tương đối, nhãn) ngoài mã nguồn công khai nếu sách có bản quyền; chỉ dùng cục bộ.
- Chia 70% để điều chỉnh ngưỡng, 30% giữ lại để đo cuối (tránh chỉnh theo tập đo).
- Dùng để tính độ chính xác và độ phủ ở tài liệu 01.

## Benchmark hiệu năng
- Chạy trên phần cứng chuẩn của tài liệu 01; báo cáo thời gian quét lần đầu, quét lại, RAM đỉnh.
- Benchmark riêng cho so khớp tên 50.000 file (v0.2) và cho HDD/ổ mạng (không cam kết).
