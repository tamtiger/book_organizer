# PRD: Trích metadata, phát hiện PDF scan và thumbnail

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Trích metadata, phát hiện PDF scan và thumbnail

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**:
  - Trích metadata, phát hiện PDF scan và thumbnail
- **Out-of-Scope (Non-Goals)**:
  - (Chưa có non-goals bổ sung)

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: Nhận diện định dạng theo cấu trúc, không theo phần mở rộng (`metadata::sniff`): PDF (`%PDF`), DJVU, CHM, MOBI/AZW3 (`BOOKMOBI`/`TEXtREAd` ở byte 60) và EPUB chỉ khi là zip có mục `mimetype` bằng `application/epub+zip`; zip thường, file rỗng và file không tồn tại là `Unknown`.
- **ac-2**: Đọc metadata nhúng: EPUB (OPF: tiêu đề, tác giả, ISBN 10/13 đã chuẩn hóa, subject, ngôn ngữ, năm từ `dc:date`), PDF (Info: tiêu đề, tác giả, subject, số trang) và MOBI/AZW3 (tiêu đề, tác giả, ISBN); trường rỗng thành None; tên tiếng Việt có dấu giữ nguyên.
- **ac-3**: Độ bền: file hỏng, cắt cụt, rỗng, PDF mã hóa, MOBI gây panic, và PDF lớn hơn giới hạn kích thước (mặc định 300 MB) đều trả `Err` hoặc kết quả có ghi chú (`encrypted`, `too_large`, `drm`) mà không panic, không nạp cả file lớn vào RAM và không làm dừng lần quét.
- **ac-4**: Phát hiện PDF scan và thumbnail: trang đầu dưới 20 ký tự chữ (không tính khoảng trắng) và có ít nhất 1 ảnh nhúng thì `is_scan = true`; PDF có text thì false; PDF mã hóa không bị coi là scan; `pdf_thumbnail` trả PNG có cạnh dài nhất không quá `max_px` cho PDF scan, và lỗi tiếng Việt rõ ràng cho PDF không có ảnh nhúng hoặc bộ lọc ảnh chưa hỗ trợ.
- **ac-5**: Đoán từ tên file và thư mục (`namehint::parse`): mặc định theo mẫu `Tên sách - Tác giả (năm).ext`, đọc được năm trong ngoặc cuối, đảo thứ tự khi cấu hình `author_title`, tên không có dấu ` - ` chỉ cho tiêu đề, loại hậu tố sao chép, và lấy tên thư mục cha làm gợi ý chủ đề; mọi giá trị đoán được ghi nguồn `filename`.
- **ac-6**: Lưu trữ và quét: migration v4 thêm bảng `book_meta` (một dòng mỗi file, có tiêu đề, tác giả, ISBN, subject, ngôn ngữ, năm, định dạng, số trang, `is_scan`, ghi chú, nguồn từng trường, size và mtime lúc đọc); `extract_pending` chỉ đọc file mới hoặc đã đổi size/mtime, hỗ trợ hủy, gộp metadata nhúng với đoán từ tên file (nhúng thắng), không ghi gì vào thư mục được quét; `Service::scan` chạy bước này sau khi hash và `ScanResultDto` có thêm `metadataRead` và `scanPdfs`.
- **ac-7**: Điểm metadata (`meta_score`) = số trường tiêu đề, tác giả, ISBN, năm, subject có giá trị từ metadata nhúng; quy tắc giữ bản tiêu chí 3 dùng điểm này nên khi mọi tiêu chí trước bằng nhau bản có metadata nhúng đầy đủ hơn được gợi ý giữ, ở cả nhóm trùng chắc chắn và nhóm nghi trùng.
- **ac-8**: Toàn bộ test Rust và giao diện, rustfmt đều sạch; hợp đồng JSON `ScanResultDto` mới được cập nhật ở cả test Rust và kiểu TypeScript.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Bảo đảm ranh giới kiến trúc và tính toàn vẹn của mã nguồn.
- Giữ vững các invariant hiện tại, tuân thủ TDD và phòng ngừa hồi quy (regression).
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/ của dự án, và không để lọt rò rỉ bảo mật.

## Giả định
- (validated) Spike S1 chạy được thư viện lopdf, mobi, zip, roxmltree, image trên file thật. - (assumed) catch_unwind đủ bảo vệ khỏi panic của crate mobi; ảnh hưởng nếu sai: một lần quét có thể dừng.
- Worktree sạch trước khi bắt đầu; không có thay đổi của người dùng cần giữ ngoài các đường dẫn của task.
