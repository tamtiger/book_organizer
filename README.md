# Book Organizer

Ứng dụng Windows tự động **sắp xếp kho sách theo chủ đề** và **tìm file trùng lặp** (theo nội dung, tên, dung lượng).

> Trạng thái: **giai đoạn tài liệu (chưa có code)**. Các tài liệu dưới đây là bản đề xuất để review.

## Mục lục tài liệu

| # | Tài liệu | Nội dung |
|---|---|---|
| 01 | [Tầm nhìn và phạm vi](docs/01-vision-scope.md) | Vấn đề, người dùng, mục tiêu, ngoài phạm vi |
| 02 | [Yêu cầu](docs/02-requirements.md) | Yêu cầu chức năng, phi chức năng, tiêu chí chấp nhận |
| 03 | [Kiến trúc](docs/03-architecture.md) | Stack, module, luồng dữ liệu, mô hình dữ liệu |
| 04 | [Phát hiện file trùng](docs/04-duplicate-detection.md) | Thuật toán phễu nhiều tầng, quy tắc giữ bản |
| 05 | [Phân loại chủ đề](docs/05-classification.md) | Nguồn tín hiệu, độ tin cậy, AI local/cloud |
| 06 | [Luồng UX](docs/06-ux-flow.md) | Màn hình, luồng chính, an toàn thao tác |
| 07 | [Lộ trình](docs/07-roadmap.md) | MVP và các phiên bản |
| 08 | [Rủi ro và câu hỏi mở](docs/08-risks-open-questions.md) | Rủi ro kỹ thuật, quyết định tạm thời, điểm cần bạn quyết |
| 09 | [Định dạng và dữ liệu kiểm thử](docs/09-formats-and-test-data.md) | Ma trận định dạng, fixture, tập mẫu có nhãn, benchmark |
| 10 | [Nhiều ổ đĩa, HDD external, pCloud](docs/10-multi-drive-and-pcloud.md) | Nhận diện ổ, ổ ngoại tuyến, quy định riêng cho pCloud |

## Nguyên tắc cốt lõi

1. **An toàn trước tính năng**: không xóa vĩnh viễn (xóa = Thùng rác Windows; nếu không đảm bảo được thì không xóa), mọi thao tác có xem trước, nhật ký và hoàn tác. Phân loại đề xuất chủ đề và thư mục đích; file chỉ được di chuyển sau khi bạn xem trước kế hoạch và bấm Áp dụng.
2. **Riêng tư mặc định**: chạy offline, AI cloud là tùy chọn và mặc định tắt.
3. **Người duyệt quyết định**: chỗ nào độ tin cậy thấp thì hỏi, không tự làm.
