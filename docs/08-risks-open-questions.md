# 08. Rủi ro và câu hỏi mở

## Rủi ro
| # | Rủi ro | Mức | Giảm thiểu |
|---|---|---|---|
| R1 | Xóa/di chuyển nhầm dữ liệu | Cao | Chỉ xóa qua Thùng rác (thất bại thay vì xóa vĩnh viễn), chặn ổ/file không có Thùng rác, xem trước, journal write-ahead, hoàn tác có kiểm tra, xóa hàng loạt chỉ cho trùng chắc chắn |
| R2 | Kho rất lớn hoặc ổ mạng chậm | Trung bình | Phễu lọc, cache theo file ID, giới hạn song song, quét tăng dần, blocking khi so tên |
| R3 | Đường dẫn dài, Unicode, file bị khóa | Trung bình | Dùng API đường dẫn dài, chuẩn hóa NFC, bỏ qua và báo cáo |
| R4 | Phân loại sai do metadata kém | Trung bình | Điểm tin cậy, hàng chờ duyệt, quy tắc học, bỏ qua nguồn sai, xem trước kế hoạch, mục thấp không vào kế hoạch, áp dụng theo lô nhỏ, hoàn tác |
| R5 | PDF scan không có text (phần lớn kho của người dùng) | **Cao** | Gắn cờ, thumbnail trang đầu, gán hàng loạt theo thư mục, quy tắc học, OCR là ưu tiên số 1 sau v1; chỉ số tách riêng scan/text |
| R6 | Mô hình embeddings nặng hoặc kém tiếng Việt | Trung bình | Spike S2, mô hình nhỏ tải về khi cần, đo trên tập mẫu trước khi cam kết |
| R7 | Lộ dữ liệu khi dùng kết nối ngoài | Trung bình | Mặc định tắt, hiển thị dữ liệu gửi, chỉ gửi trường tối thiểu |
| R8 | Học Rust làm chậm tiến độ | Trung bình | Giữ phương án dự phòng, lõi tách module rõ ràng |
| R9 | Thư viện Rust đọc MOBI/AZW3/DJVU/CHM yếu | Trung bình | Spike S1 đã chạy (`docs/spikes/s1-metadata.md`): EPUB/PDF/MOBI/AZW3 đọc tốt bằng thư viện thuần Rust, không cần sidecar; DJVU/CHM chỉ nhận diện, dựa vào tên file; định dạng không đọc được vẫn tham gia tìm trùng |
| R10 | Thư mục đồng bộ cloud (placeholder, đồng bộ hàng loạt) | Trung bình | Phát hiện thuộc tính offline, không đọc nội dung, cảnh báo trước khi áp dụng |
| R11 | Di chuyển file làm hỏng liên kết của Calibre/app khác | Trung bình | Cảnh báo trước khi áp dụng, kế hoạch hiển thị rõ số file bị đổi đường dẫn, hoàn tác |
| R12 | Sập giữa lúc copy khác ổ | Cao | Copy sang tên tạm, verify hash, journal, rollback khi khởi động lại, test chèn lỗi |
| R13 | Trình cài đặt chưa ký bị SmartScreen cảnh báo | Thấp | Ký số ở v1.0 |
| R14 | Quét pCloud Drive kích hoạt tải hàng loạt, hoặc thao tác hàng loạt gây đồng bộ quá tải | Cao | Không đọc file chưa tải, throttle, chia lô, spike S3, chỉ thao tác trên thư mục pCloud Sync cục bộ, cảnh báo khi thêm cả ổ ảo pCloud Drive (tài liệu 10) |
| R15 | HDD external chậm, bị rút giữa chừng, đổi chữ ổ | Trung bình | Nhận diện theo volume GUID, 1 luồng đọc cho ổ USB (S3: 4 luồng chậm hơn 1 luồng 46%; không phát hiện được HDD qua MediaType/DriveType), trạng thái ngoại tuyến, journal |
| R16 | Đổi tên hàng loạt sai (regex lỗi, mẫu ra tên xấu, xung đột, vượt 260 ký tự) | Trung bình | Xem trước từng file, bỏ chọn mục thiếu dữ liệu, kiểm tra xung đột và độ dài trước khi Áp dụng, hoàn tác, áp dụng theo lô nhỏ |

## Quyết định tạm thời (giả định để bắt đầu; đổi được)
Mục 9 và 10 đã được người dùng chốt; các mục còn lại là mặc định tài liệu đang dùng, chưa được xác nhận. Khi quyết khác, cập nhật mục này và các tài liệu liên quan.

| # | Câu hỏi | Mặc định đang áp dụng |
|---|---|---|
| 1 | Quy mô kho và loại ổ | Nhiều thư mục trên nhiều ổ (nội bộ, HDD external, pCloud), xem tài liệu 10. Vài trăm GB (khoảng 300 GB, ~50.000 file giả định). Chuẩn đo ở tài liệu 01 (10.000 file/50 GB và 50.000 file/300 GB, SSD); HDD/pCloud đo riêng |
| 2 | Stack | **Tauri, được spike S1 xác nhận** (docs/spikes/s1-metadata.md); dự phòng Electron/.NET |
| 3 | Chủ đề | Cả cây cố định và gom cụm (gom cụm từ v0.4) |
| 4 | AI | Local mặc định; cloud tùy chọn, tắt, sau v1 |
| 5 | Định dạng | PDF, EPUB, MOBI, AZW3, DJVU, CHM; TXT/DOCX tùy chọn tắt; `.cbz/.cbr` ngoài v1 |
| 6 | Mẫu thư mục đích | Tên file `{tieu_de} - {tac_gia} ({nam}).{ext}` (người dùng chốt), thư mục `{chu_de}/`, trong thư mục gốc đang quét; phần thiếu dữ liệu bị bỏ khỏi tên |
| 7 | Quy tắc giữ bản | EPUB > PDF > MOBI > khác, cấu hình được |
| 8 | Tên dự án | `Book Organizer` |
| 9 | Xóa file | **Đã quyết: Thùng rác Windows.** Chặn (không xóa vĩnh viễn) với ổ/file không vào được Thùng rác; hoàn tác xóa chỉ khi Thùng rác chưa bị dọn |
| 10 | pCloud | **Đã quyết: đồng bộ với file local** (xóa cục bộ → thùng rác pCloud) |

## Câu hỏi mở còn lại cần bạn quyết
1. (Đã biết: vài trăm GB, nhiều ổ, phần lớn là PDF trong đó nhiều PDF scan.) Còn mở: số file ước tính, và có muốn đưa OCR vào trước v1 không (phân loại PDF scan tốt hơn nhiều nhưng tốn thời gian xử lý và dung lượng; đề xuất: để sau v1)?
2. (Đã chốt) pCloud Sync theo từng thư mục (Selective Sync): chỉ thư mục được chọn đồng bộ.
3. (Đã chốt) Có dùng Calibre nhưng ở thư mục khác, không liên quan. Chỉ cần loại trừ thư mục đó và cảnh báo nếu thư mục quét chứa thư viện Calibre.
4. (Đã chốt) Xóa = Thùng rác; phân loại → xem trước → Áp dụng thì di chuyển file.
