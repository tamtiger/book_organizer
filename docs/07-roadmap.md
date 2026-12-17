# 07. Lộ trình

## Công việc nền (làm trước v0.1)
- **Fixture và tập mẫu** (tài liệu 09; bộ sinh fixture `tools/fixtures/generate.py` đã xong, tập mẫu có nhãn thật vẫn cần người dùng gán nhãn): bộ sinh thư mục thử nghiệm tổng hợp và quy trình gán nhãn tập mẫu thật. Không có chúng thì không đo được tiêu chí chấp nhận.
- **Spike S1 (1–2 ngày) — xong, xem `docs/spikes/s1-metadata.md`** (mã nguồn đã chuyển sang `spikes/archive/s1-metadata/`, ngoài workspace Cargo): đọc metadata EPUB/PDF/MOBI/AZW3/DJVU/CHM bằng thư viện Rust. Kết quả quyết định giữ Tauri hay chuyển stack/sidecar. Kết quả ghi vào tài liệu 08.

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

## Trạng thái thực hiện (v1.0)
Mọi mốc v0.1 đến v1.0 đã làm xong. Điểm khác kế hoạch ban đầu, đã chốt khi làm:
- **v0.4**: thay vì ONNX và mô hình tải về, dùng vector băm từ và n-gram ký tự học từ chính các sách đã gán (không tải gì, không kết nối ngoài, tức thì trên CPU); spike S2 không còn cần thiết. Có thể thay bằng mô hình thần kinh sau mà không đổi nơi gọi (`embed.rs`). Chỉ số độ chính xác/độ phủ đo bằng bỏ-một-cuốn trên sách đã gán tay.
- **v0.5**: theo dõi thư mục bằng quét định kỳ (không dùng sự kiện hệ thống tập tin) vì ổn định hơn với ổ rời và pCloud.
- **v1.0**: trình cài đặt NSIS cài theo người dùng nhưng **chưa ký số** và **chưa tự cập nhật** (cần chứng chỉ và khóa phát hành). Hướng dẫn sử dụng: tài liệu 11.

Spike S2 (trước v0.4): so 2–3 mô hình embeddings đa ngôn ngữ trên tập mẫu về chất lượng tiếng Việt, kích thước và tốc độ CPU. Không thực hiện vì v0.4 dùng vector băm (xem trên).

### Sau v1.0: review toàn repo và sửa lỗi
Review độc lập v1 dẫn tới một đợt sửa, đã làm xong (tài liệu 03 mô tả chi tiết, 08 ghi rủi ro còn lại):
- **An toàn dữ liệu (`crates/core`)**: quét chỉ dọn dòng đã biến mất ở thư mục gốc duyệt không lỗi; migration V9 gắn hoàn tác/khôi phục xóa với khoảng thời gian của thao tác trong Thùng rác; hoàn tác `failed/source_not_removed` đưa bản sao mồ côi vào Thùng rác; đổi tên từ chối `rename_plan_changed` khi dữ liệu đổi sau lúc xem trước; đích di chuyển được kiểm tra.
- **Hiệu năng**: ghi hash/metadata theo lô (`WriteBatch`: 500 dòng hoặc 1 giây), cache vector embed trong `Service`, PDF đọc một lần.
- **Vỏ Tauri**: sự kiện kết thúc quét phát sau khi xóa cờ bận (panic thành `scan_panicked`), tiến độ giới hạn 20 sự kiện/giây, lệnh mới `batch_cancel`, `BO_DATA_DIR` (chỉ bản debug).
- **Giao diện**: nút Hủy lô, hộp thoại có bẫy tiêu điểm và Escape, chuỗi giao diện tập trung ở `strings.ts`, test hợp đồng `types.ts` với DTO Rust.
- **Cấu trúc mã**: tách `mover`, `service`, `service_classify` thành thư mục con, thu hẹp phần lớn module `service_*` thành `pub(crate)`, lưu trữ spike S1; README và tài liệu được cập nhật, `tools/check_docs.py` kiểm liên kết.
Việc còn mở nằm ở tài liệu 08 (hasher O(n²), `both_exist` không hoàn tác được, digest đổi tên chỉ trong bộ nhớ, xác minh Windows/pCloud).

## Sau v1
- Tra ISBN trực tuyến, AI cloud tùy chọn (thuộc mục "Kết nối ngoài", mặc định tắt).
- OCR cục bộ cho PDF scan (ưu tiên số 1, vì phần lớn kho là PDF scan; spike S4 đánh giá Tesseract/tiếng Việt trước).
- Tìm trùng theo nội dung (hash ngữ nghĩa) cho cùng sách khác bản scan.
- Xuất sang thư viện Calibre.

## Nguyên tắc cắt phạm vi
Mỗi phiên bản phải dùng được độc lập và **không bao giờ có thao tác phá hủy mà không có nhật ký và hoàn tác** (do đó journal nằm ở v0.1). Nếu trễ, giữ v0.1 đến v0.3 (an toàn + trùng + phân loại cơ bản) và hoãn AI.
