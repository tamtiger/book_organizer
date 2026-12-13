# 05. Phân loại theo chủ đề

## Nguồn tín hiệu (theo độ tin cậy giảm dần)
1. **Metadata nhúng**: EPUB `dc:subject`, PDF Title/Keywords/Subject, header MOBI.
2. **ISBN**: trích từ metadata hoặc trang đầu. Tra Open Library/Google Books để lấy danh mục là **kết nối ngoài** (mặc định tắt, chỉ gửi ISBN, thuộc mục "Kết nối ngoài" ở NFR-3; triển khai sau v1). Nếu chưa bật, ISBN vẫn dùng được để nhận diện cùng sách.
3. **Tên file và thư mục hiện có**: parse dạng "Tác giả - Tên sách", dùng tên thư mục cha làm gợi ý.
4. **Nội dung**: trích tên sách, mục lục, lời nói đầu, vài trang đầu.
5. **Mô hình AI**: embeddings local (ưu tiên đa ngôn ngữ, có tiếng Việt) hoặc LLM cloud (tùy chọn).

Điểm tin cậy cuối cùng là tổng hợp có trọng số của các tín hiệu; ghi lại tín hiệu nào đóng góp để hiển thị "lý do".

## Từ gợi ý đến di chuyển file
Phân loại tạo ra **đề xuất trong DB** (chủ đề chính, thẻ phụ, lý do, đường dẫn đích). Người dùng duyệt chủ đề, rồi xem **kế hoạch di chuyển** (trước → sau, xung đột, tổng số file và dung lượng), chỉnh/bỏ chọn từng mục và bấm **Áp dụng** thì file mới được di chuyển. Mọi di chuyển đi qua journal và hoàn tác được (tài liệu 03). Vì có thể di chuyển hàng nghìn file nên: mục độ tin cậy thấp không vào kế hoạch; mục trung bình mặc định bỏ chọn cho tới khi duyệt; có thể áp dụng theo lô nhỏ (ví dụ chỉ một chủ đề) để thử trước.

## Hai chế độ chủ đề
- **Cây cố định**: người dùng định nghĩa hoặc chọn mẫu (Lập trình, Kinh tế, Văn học, Khoa học, Kỹ năng sống...). Sách được gán vào nút gần nhất.
- **Gom cụm tự động** (từ v0.4): gom theo độ tương đồng embeddings. Tên gợi ý cho cụm lấy từ các từ khóa nổi bật nhất của cụm (c-TF-IDF trên tiêu đề, mục lục, subject), không cần LLM; người dùng đổi tên/gộp/tách. Hợp khi chưa biết nên chia thế nào.

## Mô hình embeddings local
Chọn mô hình đa ngôn ngữ nhỏ, chạy bằng ONNX Runtime (ứng viên: họ multilingual-e5-small). Tiêu chí chọn: chất lượng tiếng Việt trên tập mẫu, kích thước (mục tiêu ≤ 150 MB), tốc độ trên CPU. Mô hình **tải về khi bật tính năng lần đầu** (không nằm trong file cài đặt) để giữ trình cài đặt gọn; việc tải là kết nối ngoài nên cần người dùng đồng ý. Chọn mô hình qua spike S2 (tài liệu 07) trước v0.4.

## Độ tin cậy và hàng chờ
| Điểm tin cậy | Hành vi |
|---|---|
| Cao (≥ ngưỡng A) | Đưa vào kế hoạch, đánh dấu "đề xuất" |
| Trung bình | Đưa vào kế hoạch nhưng yêu cầu duyệt |
| Thấp (< ngưỡng B) | Vào hàng chờ "Cần bạn xem", không tự xếp |

Ngưỡng A, B cấu hình được. Khi người dùng sửa gợi ý, ghi nhớ làm **quy tắc học** (vd. tác giả X luôn thuộc chủ đề Y) cho lần sau.

## AI local và cloud
| | Local | Cloud |
|---|---|---|
| Riêng tư | Tốt, không rời máy | Gửi tiêu đề/tác giả/đoạn trích ra ngoài |
| Chi phí | Miễn phí, tốn CPU/RAM | Tính theo lượt gọi |
| Chất lượng | Khá, tốt với embeddings | Cao hơn với sách ít metadata |
| Mặc định | **Bật** (mô hình tải về một lần, cần đồng ý) | **Tắt**, bật cần xác nhận và cho xem dữ liệu sẽ gửi (sau v1) |

Khi dùng cloud chỉ gửi trường tối thiểu (tiêu đề, tác giả, đoạn mô tả ngắn), không gửi đường dẫn hay toàn bộ nội dung sách.

## Mẫu đặt tên thư mục đích
Mặc định `{chu_de}/{tieu_de} - {tac_gia} ({nam}).{ext}` (ví dụ `Lập trình/Clean Code - Robert C. Martin (2008).pdf`), áp dụng bên trong **thư mục thư viện đích** do người dùng chọn (mặc định: thư mục gốc đang quét; di chuyển cùng ổ dùng rename, khác ổ dùng copy-verify, xem tài liệu 03). Các phần của mẫu là **tùy chọn theo dữ liệu**: thiếu tác giả thì bỏ ` - {tac_gia}`, thiếu năm thì bỏ ` ({nam})`, nên tên không bao giờ chứa chữ giữ chỗ như "Không rõ". Thiếu `{tieu_de}` thì không đổi tên (giữ tên cũ, đánh dấu "không đủ dữ liệu"). Mỗi phần thiếu hạ điểm tin cậy của việc đổi tên. Tên được làm sạch ký tự không hợp lệ trên Windows và cắt độ dài hợp lý.

## Hạn chế đã biết
- **PDF scan (phần lớn kho của người dùng):** không có text để trích nên chỉ dùng được metadata nhúng (nếu có), tên file và thư mục cha. Hệ quả: tỷ lệ vào hàng chờ "Cần xem" sẽ cao hơn. Giảm thiểu: (1) hiển thị thumbnail trang đầu để duyệt nhanh (FR-20); (2) quy tắc học theo thư mục/tác giả để một lần gán áp dụng cho cả nhóm; (3) gán hàng loạt theo thư mục cha; (4) OCR cục bộ (Tesseract, có tiếng Việt) là ưu tiên số 1 sau v1, đánh giá bằng spike S4 trên mẫu PDF scan của bạn.
- Sách đa chủ đề: gán một chủ đề chính, cho phép thẻ phụ (không tạo bản sao file).
- Metadata sai sẵn trong file: cho phép bỏ qua nguồn này theo từng sách.
