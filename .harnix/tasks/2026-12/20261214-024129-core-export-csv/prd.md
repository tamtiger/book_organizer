# PRD: Xuất CSV danh sách gợi ý và nhóm trùng

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Xuất CSV danh sách gợi ý và nhóm trùng

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**:
  - Xuất CSV danh sách gợi ý và nhóm trùng
- **Out-of-Scope (Non-Goals)**:
  - (Chưa có non-goals bổ sung)

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: Trình ghi CSV chuẩn RFC 4180: trích dẫn ô có dấu phẩy, nháy kép, xuống dòng; xuống dòng CRLF; có BOM UTF-8 cho Excel; ô bắt đầu bằng = + - @ hoặc ký tự điều khiển được thêm dấu nháy đơn để không chạy như công thức.
- **ac-2**: `export_csv` loại `books` xuất danh sách sách (đường dẫn, tiêu đề, tác giả, năm, scan, sách mới, chủ đề, mức, độ tin cậy, lý do) theo bộ lọc, đủ mọi trang; loại `duplicates` xuất mọi thành viên các nhóm trùng, đánh dấu bản giữ và lý do.
- **ac-3**: Đích xuất được kiểm tra: phải là đường dẫn đầy đủ, đuôi .csv, thư mục cha tồn tại, không phải thư mục; file đã có chỉ bị ghi đè khi `overwrite`; ghi qua file tạm rồi đổi tên để không để lại file dở; loại xuất lạ bị từ chối.
- **ac-4**: Lệnh Tauri `export_csv` hoạt động.
- **ac-5**: Toàn bộ test Rust, rustfmt và clippy đều sạch.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Bảo đảm ranh giới kiến trúc và tính toàn vẹn của mã nguồn.
- Giữ vững các invariant hiện tại, tuân thủ TDD và phòng ngừa hồi quy (regression).
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/ của dự án, và không để lọt rò rỉ bảo mật.

## Giả định
- (assumed) tiêu đề quá dài không cần cắt; Excel chịu được ô tới 32.767 ký tự.
- Worktree sạch trước khi bắt đầu; không có thay đổi của người dùng cần giữ ngoài các đường dẫn của task.
