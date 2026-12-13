# PRD: Sách mới: đánh dấu lần đầu thấy, nhớ thư mục quét, bộ lọc sách mới

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Sách mới: đánh dấu lần đầu thấy, nhớ thư mục quét, bộ lọc sách mới

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**:
  - Sách mới: đánh dấu lần đầu thấy, nhớ thư mục quét, bộ lọc sách mới
- **Out-of-Scope (Non-Goals)**:
  - (Chưa có non-goals bổ sung)

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: Schema v8 thêm `files.first_run` (lần quét đầu tiên thấy file); migration từ phiên bản cũ không mất dữ liệu; quét ghi `first_run` khi thêm file mới và không đổi khi quét lại hay khi file bị sửa.
- **ac-2**: Lần quét hoàn tất đầu tiên là mốc: cả thư viện sẵn có không bị coi là mới; quét bị hủy không ghi mốc hay thư mục; các sách thêm sau đó là mới cho tới khi `mark_new_reviewed` xóa danh sách.
- **ac-3**: `suggestions` trả `isNew` cho từng sách và `newCount`, có bộ lọc `onlyNew` kết hợp được với bộ lọc chữ (newCount theo bộ lọc chữ và quét, không theo mức hay chủ đề).
- **ac-4**: Thư mục của lần quét hoàn tất gần nhất được nhớ (`last_scan_roots`) để theo dõi tự động lặp lại.
- **ac-5**: Toàn bộ test Rust, rustfmt và clippy đều sạch.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Bảo đảm ranh giới kiến trúc và tính toàn vẹn của mã nguồn.
- Giữ vững các invariant hiện tại, tuân thủ TDD và phòng ngừa hồi quy (regression).
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/ của dự án, và không để lọt rò rỉ bảo mật.

## Giả định
- (assumed) file người dùng tự chuyển thư mục ngoài app hiện là sách mới; chấp nhận được vì vẫn nằm trong hàng chờ.
- Worktree sạch trước khi bắt đầu; không có thay đổi của người dùng cần giữ ngoài các đường dẫn của task.
