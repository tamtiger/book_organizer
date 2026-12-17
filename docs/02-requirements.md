# 02. Yêu cầu

## Yêu cầu chức năng

### Quét
- FR-1. Chọn một hoặc nhiều thư mục gốc, có danh sách loại trừ (glob). Mặc định tự loại trừ thư mục hệ thống (`$RECYCLE.BIN`, `System Volume Information`) và thư viện Calibre phát hiện được (có thể bật lại).
- FR-1b. Thư mục gốc có thể nằm trên **nhiều ổ đĩa khác nhau**, gồm ổ nội bộ, ổ HDD external (USB) và ổ ảo pCloud Drive. Mỗi thư mục gốc được nhận diện theo ổ bằng volume GUID/serial (không theo ký tự ổ, vì ổ external đổi chữ cái khi cắm lại). Tìm trùng hoạt động xuyên ổ.
- FR-1c. Ổ external bị rút hoặc chưa cắm: thư mục gốc đó chuyển sang trạng thái "ngoại tuyến", dữ liệu cũ giữ nguyên trong DB, không coi file là đã bị xóa; quét lại khi ổ trở lại.
- FR-2. Quét nền, hiển thị tiến độ, tạm dừng/tiếp tục/hủy. (v1: giao diện có tiến độ và **Hủy quét**; `ScanControl` trong lõi hỗ trợ tạm dừng/tiếp tục nhưng chưa có lệnh Tauri hay nút nào dùng đến.)
- FR-3. Cache theo (file ID NTFS, dung lượng, ngày sửa), dự phòng theo đường dẫn khi ổ không có file ID. Chỉ xử lý lại file đổi; file chỉ đổi tên/di chuyển không phải hash lại.
- FR-4. Xử lý đường dẫn dài (>260 ký tự), Unicode tiếng Việt (chuẩn hóa NFC), file đang bị khóa (bỏ qua và báo cáo).
- FR-4b. Phát hiện file cloud-only (placeholder OneDrive/Dropbox: thuộc tính offline/recall; file chỉ có trên pCloud Drive): **không đọc nội dung** (tránh kích hoạt tải về), liệt kê riêng và báo cáo. Cảnh báo khi thư mục gốc nằm trong thư mục đồng bộ cloud trước khi áp dụng thay đổi.
- FR-4c. **Hỗ trợ pCloud** (xem tài liệu 10): nhận diện hai kiểu, ổ ảo pCloud Drive (thường `P:`, file tải theo yêu cầu) và thư mục pCloud Sync (thư mục thật trên máy, đồng bộ nền). Mặc định chỉ hash các file đã có sẵn trên máy; file chưa tải được hiển thị riêng và chỉ so tên/metadata nếu có. Cho phép người dùng chọn tải về từng phần, có cảnh báo dung lượng và thời gian.

### Tìm trùng
- FR-5. Trùng chắc chắn: nội dung giống hệt (hash toàn bộ).
- FR-6. Nghi trùng theo tên (chuẩn hóa + so khớp gần đúng) và theo dung lượng gần nhau (ngưỡng cấu hình).
- FR-7. Nhóm kết quả theo cụm; mỗi cụm hiển thị đường dẫn, dung lượng, ngày sửa, định dạng, metadata.
- FR-8. Quy tắc "giữ bản nào" cấu hình được; gợi ý bản giữ lại, người dùng có thể đổi.
- FR-9. Cách ly hàng loạt chỉ cho phép trên nhóm trùng chắc chắn; nhóm nghi trùng phải duyệt từng nhóm.
- FR-9b. Dung lượng "có thể thu hồi" không tính hardlink cùng dữ liệu.

### Phân loại
- FR-10. Trích metadata theo ma trận định dạng ở tài liệu 09 (tiêu đề, tác giả, ISBN, subject, năm, ngôn ngữ).
- FR-11. Cây chủ đề do người dùng định nghĩa, có mẫu sẵn; hỗ trợ gom cụm tự động làm gợi ý (từ v0.4).
- FR-12. Mỗi gợi ý có điểm tin cậy và lý do; dưới ngưỡng thì vào hàng chờ "Cần xem".
- FR-12b. Phân loại tạo đề xuất (chủ đề, thư mục đích, tên mới) lưu trong cơ sở dữ liệu. File **chỉ bị di chuyển khi người dùng xem trước kế hoạch rồi bấm Áp dụng**; không có di chuyển ngầm. Người dùng có thể chỉ xem/lọc/xuất CSV mà không áp dụng.
- FR-13. Mẫu đặt tên và thư mục đích cấu hình được, mặc định `{chu_de}/{tieu_de} - {tac_gia} ({nam}).{ext}` (tên file theo mẫu của người dùng: `Tên sách - Tác giả (năm).pdf`), áp dụng trong **thư mục thư viện đích** do người dùng chọn (mặc định: ngay trong thư mục gốc đang quét).

### Áp dụng thay đổi
- FR-14. Xem trước toàn bộ kế hoạch (di chuyển, đổi tên, xóa) trước khi thực hiện; chỉnh từng mục.
- FR-15. "Xóa" = **đưa vào Thùng rác Windows**; app không bao giờ xóa vĩnh viễn. Bắt buộc dùng cơ chế báo lỗi thay vì xóa vĩnh viễn khi không vào được Thùng rác (IFileOperation với cờ `FOFX_RECYCLEONDELETE`). Trước khi lập kế hoạch kiểm tra từng ổ/file: ổ không có Thùng rác (ổ mạng, một số ổ external), file vượt giới hạn Thùng rác của ổ, hoặc file cloud-only → mục đó bị **chặn xóa** (hiển thị lý do, người dùng có thể giữ nguyên hoặc tự xử lý ngoài app). Thùng rác của ổ external nằm trên chính ổ đó nên cắm sang máy khác vẫn còn. Với thư mục pCloud Sync: xóa cục bộ vào Thùng rác sẽ được pCloud đồng bộ thành xóa trên cloud (vào thùng rác pCloud), xem tài liệu 10.
- FR-16. Nhật ký ghi trước khi thực thi (write-ahead); hoàn tác theo lô, có kiểm tra điều kiện (xem tài liệu 03, mục Thực thi và hoàn tác).
- FR-21. **Đổi tên hàng loạt** độc lập với phân loại: chọn tập file (theo thư mục, bộ lọc, hoặc chọn tay) rồi áp một hoặc nhiều quy tắc, xem trước trước → sau cho từng file, chỉnh/bỏ chọn từng mục, rồi Áp dụng (cùng cơ chế journal và hoàn tác).
  - Quy tắc làm sạch: bỏ hậu tố sao chép (`(1)`, `- Copy`), thay `_` bằng khoảng trắng, gộp khoảng trắng, chuẩn hóa hoa/thường (Title Case, giữ nguyên chữ viết tắt), chuẩn hóa NFC, bỏ ký tự không hợp lệ trên Windows.
  - Quy tắc theo mẫu từ metadata: mẫu mặc định `{tieu_de} - {tac_gia} ({nam}).{ext}` và các biến khác (`{isbn}`, `{dinh_dang}`, `{so_thu_tu}`). Trong ứng dụng v1 các biến là `{title}`, `{author}`, `{year}`, `{isbn}`, `{topic}`, `{name}` (tên hiện tại); phần trong `[ ... ]` bị bỏ khi thiếu dữ liệu; đánh số là một quy tắc riêng chứ không phải biến.
  - Tìm và thay thế (văn bản thường hoặc regex), thêm tiền tố/hậu tố, đánh số thứ tự.
  - Có thể kết hợp nhiều quy tắc theo thứ tự; lưu thành **bộ quy tắc đặt tên** dùng lại.
  - File thiếu biến cần thiết (ví dụ scan PDF không có metadata) bị đánh dấu "không đủ dữ liệu", mặc định bỏ chọn, không tự đoán.
  - Không bao giờ đổi phần mở rộng trừ khi người dùng chọn rõ.
- FR-17. Xử lý xung đột tên (thêm hậu tố, hỏi người dùng), gồm cả xung đột do đổi tên hàng loạt tạo ra hai file cùng tên đích, trùng tên không phân biệt hoa/thường (Windows), và tên vượt giới hạn độ dài đường dẫn.
- FR-17b. Điều kiện tiên quyết: mỗi thao tác lưu (size, mtime) lúc lập kế hoạch; nếu lúc áp dụng khác đi thì bỏ qua mục đó và báo cáo.

### Khác
- FR-20. Phát hiện PDF scan (không có lớp text: ít ký tự trên trang đầu) và ghi cờ `is_scan` trong `book_meta`. Với PDF scan, hiển thị **ảnh bìa/trang đầu** (thumbnail) ở hàng chờ "Cần xem" và màn hình so sánh trùng, để người dùng nhận ra sách bằng mắt và gán chủ đề nhanh. Ảnh được tạo cục bộ và cache, không gửi ra ngoài.
- FR-18. Xuất báo cáo CSV (nhóm trùng, kế hoạch phân loại).
- FR-19. Giao diện tiếng Việt, sẵn sàng thêm ngôn ngữ khác.

### Trạng thái thực hiện ở v1.0
Các yêu cầu sau đây **chưa có trong code** (đã đối chiếu `crates/`, `src-tauri/`, `ui/src/`), chỉ là thiết kế hoặc để sau v1:
- Nhận diện thư viện Calibre và cảnh báo/loại trừ mặc định (FR-1, tài liệu 06, 08).
- Nhận diện riêng pCloud Drive/Sync, cảnh báo khi thêm cả hai, tùy chọn "tải để phân tích", nhãn pCloud trong kế hoạch (FR-4c, tài liệu 10). Hiện app chỉ làm việc với hệ thống file cục bộ; file cloud-only (thuộc tính offline/recall) được phát hiện và không bị đọc nội dung (FR-4b).
- So sánh từng byte khi xóa hàng loạt (tài liệu 04) và ước lượng thời gian di chuyển khác ổ.
- Tạm dừng/tiếp tục quét (FR-2), kết nối ngoài (tra ISBN, AI cloud, NFR-3: chưa có mục cài đặt vì chưa có kết nối nào), ký số và tự cập nhật (NFR-5).

## Yêu cầu phi chức năng
- NFR-1. Hiệu năng: xem mục tiêu và phần cứng chuẩn ở tài liệu 01; dùng bộ nhớ ổn định, không nạp cả file lớn vào RAM.
- NFR-2. An toàn dữ liệu: không ghi/xóa gì trước khi người dùng xác nhận; di chuyển cùng ổ dùng rename nguyên tử; khác ổ dùng copy, kiểm tra hash, rồi mới xóa nguồn; mọi thao tác ghi nhật ký trước.
- NFR-3. Riêng tư: mặc định không gửi dữ liệu ra ngoài. Mọi kết nối ngoài (tra ISBN, AI cloud) nằm dưới một mục cài đặt "Kết nối ngoài", mặc định tắt; khi bật nói rõ dữ liệu nào được gửi. Tra ISBN chỉ gửi ISBN.
- NFR-4. Độ tin cậy: sập giữa chừng không làm hỏng kho; khôi phục được từ nhật ký (xem tài liệu 03).
- NFR-5. Cài đặt: một file cài đặt, không cần quyền admin; ký số để tránh cảnh báo SmartScreen; cập nhật không cần admin.
- NFR-6. Cơ sở dữ liệu có phiên bản schema và migration; cài đặt tương thích ngược.

## Tiêu chí chấp nhận (mẫu)
Chạy trên bộ fixture và tập mẫu ở tài liệu 09.
- Cho 2 file cùng nội dung khác tên, kết quả đưa chúng vào cùng một nhóm "trùng chắc chắn".
- Cho 2 file cùng tên nhưng khác nội dung, kết quả **không** vào nhóm "trùng chắc chắn".
- Sau khi áp dụng kế hoạch rồi hoàn tác, cây thư mục và hash của mọi file giống trạng thái ban đầu.
- Giả lập sập giữa lúc áp dụng (kể cả giữa copy khác ổ): khởi động lại không mất file nào, journal cho phép tiếp tục hoặc hoàn tác.
- File bị khóa, không đọc được hoặc cloud-only không làm dừng cả lần quét.
- Hardlink không bị tính là bản trùng và không tính vào dung lượng thu hồi.
- Hoàn tác khi file đích đã bị người dùng sửa/xóa: bỏ qua mục đó, báo cáo, không ghi đè.
