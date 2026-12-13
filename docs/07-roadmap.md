# 07. Lộ trình

## Công việc nền (làm trước v0.1)
- **Fixture và tập mẫu** (tài liệu 09; bộ sinh fixture `tools/fixtures/generate.py` đã xong, tập mẫu có nhãn thật vẫn cần người dùng gán nhãn): bộ sinh thư mục thử nghiệm tổng hợp và quy trình gán nhãn tập mẫu thật. Không có chúng thì không đo được tiêu chí chấp nhận.
- **Spike S1 (1–2 ngày) — xong, xem `docs/spikes/s1-metadata.md`**: đọc metadata EPUB/PDF/MOBI/AZW3/DJVU/CHM bằng thư viện Rust. Kết quả quyết định giữ Tauri hay chuyển stack/sidecar. Kết quả ghi vào tài liệu 08.

- **Spike S3 (nửa ngày) — xong một phần: ổ external đã đo, pCloud chưa kiểm chứng, xem `docs/spikes/s3-drives-pcloud.md`**: kiểm tra hành vi pCloud Drive/Sync và HDD external trên máy thật (tài liệu 10): file ID, thuộc tính offline, đọc 64 KB đầu có kích hoạt tải nguyên file không, tốc độ đọc 1 luồng trên HDD.

## Phiên bản

| Phiên bản | Phạm vi | Kết quả kiểm chứng được |
|---|---|---|
| **v0.1** | Quét thư mục (file ID, hardlink, cloud-only), phễu size → hash, nhóm trùng chắc chắn, xem nhóm, **planner tối giản + journal write-ahead + xóa qua Thùng rác + hoàn tác**, migration DB | Tìm đúng trùng trên fixture, 0 báo nhầm; xóa vào Thùng rác rồi hoàn tác trả đúng trạng thái (khi Thùng rác còn nguyên); mục không vào được Thùng rác bị chặn đúng; test sập giữa chừng đạt |
| **v0.2** | Nghi trùng theo tên (blocking) và dung lượng, "cùng sách khác phiên bản/định dạng", quy tắc giữ bản, so sánh cạnh nhau | Gợi ý giữ bản khớp kỳ vọng trên fixture; so khớp tên 50.000 file đạt mục tiêu benchmark |
| **v0.3** | Đọc metadata theo ma trận, phát hiện PDF scan và thumbnail trang đầu, cây chủ đề cố định, đề xuất chủ đề, **kế hoạch di chuyển với xem trước và Áp dụng** qua planner đầy đủ (copy-verify khác ổ), hoàn tác lô | Áp dụng rồi hoàn tác trả đúng trạng thái; có số đo độ chính xác/độ phủ đầu tiên trên tập mẫu |
| **v0.3b** | Đổi tên hàng loạt (FR-21): quy tắc làm sạch, mẫu từ metadata, tìm/thay, bộ quy tắc đã lưu | Xem trước khớp kết quả thực; xung đột và hoán đổi tên xử lý đúng; hoàn tác trả đúng tên cũ |
| **v0.4** | Spike S2 chọn mô hình; gợi ý bằng embeddings local, gom cụm, hàng chờ độ tin cậy thấp, quy tắc học | Đạt chỉ số phân loại ở tài liệu 01 trên tập mẫu |
| **v0.5** | Theo dõi thư mục (sách mới tự gợi ý), xuất CSV, cài đặt đầy đủ | Sách mới tải về xuất hiện trong hàng chờ |
| **v1.0** | Đóng gói trình cài đặt ký số, cập nhật không cần admin, tối ưu hiệu năng kho lớn, tài liệu người dùng | Đạt chỉ số hiệu năng ở tài liệu 01 trên phần cứng chuẩn |

Spike S2 (trước v0.4): so 2–3 mô hình embeddings đa ngôn ngữ trên tập mẫu về chất lượng tiếng Việt, kích thước và tốc độ CPU.

## Sau v1
- Tra ISBN trực tuyến, AI cloud tùy chọn (thuộc mục "Kết nối ngoài", mặc định tắt).
- OCR cục bộ cho PDF scan (ưu tiên số 1, vì phần lớn kho là PDF scan; spike S4 đánh giá Tesseract/tiếng Việt trước).
- Tìm trùng theo nội dung (hash ngữ nghĩa) cho cùng sách khác bản scan.
- Xuất sang thư viện Calibre.

## Nguyên tắc cắt phạm vi
Mỗi phiên bản phải dùng được độc lập và **không bao giờ có thao tác phá hủy mà không có nhật ký và hoàn tác** (do đó journal nằm ở v0.1). Nếu trễ, giữ v0.1 đến v0.3 (an toàn + trùng + phân loại cơ bản) và hoãn AI.
