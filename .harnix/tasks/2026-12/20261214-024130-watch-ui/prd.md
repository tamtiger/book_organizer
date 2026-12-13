# PRD: Giao diện sách mới, theo dõi, xuất CSV và cài đặt

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Giao diện sách mới, theo dõi, xuất CSV và cài đặt

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**:
  - Giao diện sách mới, theo dõi, xuất CSV và cài đặt
- **Out-of-Scope (Non-Goals)**:
  - (Chưa có non-goals bổ sung)

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: Màn Phân loại: sách mới có nhãn “mới”; ô lọc “Sách mới (n)” gửi `onlyNew`; nút “Đã xem hết sách mới” gọi `markNewReviewed`, tải lại và báo, bị khóa khi không có sách mới.
- **ac-2**: Nút “Xuất danh sách CSV” hỏi nơi lưu (hộp thoại lưu), xuất đúng bộ lọc hiện tại và báo số dòng; hủy hộp thoại thì không làm gì; lỗi từ backend hiện bằng tiếng Việt.
- **ac-3**: Màn Nhóm trùng có nút “Xuất nhóm trùng CSV” khi có nhóm; không có nhóm thì không hiện.
- **ac-4**: Cài đặt có mục Theo dõi thư mục (`watchMinutes`) với ghi chú; lỗi kiểm tra từ backend hiện bằng tiếng Việt và lưu thành công báo “Đã lưu”.
- **ac-5**: Toàn bộ test giao diện, tsc, build UI, test Rust, rustfmt đều sạch.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Bảo đảm ranh giới kiến trúc và tính toàn vẹn của mã nguồn.
- Giữ vững các invariant hiện tại, tuân thủ TDD và phòng ngừa hồi quy (regression).
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/ của dự án, và không để lọt rò rỉ bảo mật.

## Giả định
- (assumed) hộp thoại lưu của Tauri tự hỏi khi ghi đè nên giao diện gửi overwrite=true.
- Worktree sạch trước khi bắt đầu; không có thay đổi của người dùng cần giữ ngoài các đường dẫn của task.
