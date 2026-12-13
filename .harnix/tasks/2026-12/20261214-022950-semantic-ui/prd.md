# PRD: Giao diện nhóm gợi ý và độ chính xác

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Giao diện nhóm gợi ý và độ chính xác

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**:
  - Giao diện nhóm gợi ý và độ chính xác
- **Out-of-Scope (Non-Goals)**:
  - (Chưa có non-goals bổ sung)

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: Màn Phân loại có nút “Nhóm tự động” mở/ẩn bảng nhóm: mỗi nhóm hiện từ khóa, số sách, vài tên mẫu; ghi chú số sách đã xét và số bị bỏ qua.
- **ac-2**: Đặt tên cho nhóm (gợi ý sẵn từ khóa đầu) rồi “Tạo chủ đề và gán” tạo chủ đề, gán cả nhóm, báo kết quả, tải lại nhóm và danh sách chủ đề; tên trống bị từ chối bằng tiếng Việt không gọi backend.
- **ac-3**: Hiện độ chính xác và độ phủ đo được (hoặc giải thích chưa đủ dữ liệu); trạng thái chưa có nhóm có thông báo rõ.
- **ac-4**: Toàn bộ test giao diện, tsc, build UI, test Rust, rustfmt và clippy đều sạch.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Bảo đảm ranh giới kiến trúc và tính toàn vẹn của mã nguồn.
- Giữ vững các invariant hiện tại, tuân thủ TDD và phòng ngừa hồi quy (regression).
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/ của dự án, và không để lọt rò rỉ bảo mật.

## Giả định
- (assumed) tên gợi ý từ hai từ khóa đầu đủ làm điểm bắt đầu; người dùng sửa được.
- Worktree sạch trước khi bắt đầu; không có thay đổi của người dùng cần giữ ngoài các đường dẫn của task.
