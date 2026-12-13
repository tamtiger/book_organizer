# PRD: Tài liệu người dùng và cập nhật lộ trình

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Tài liệu người dùng và cập nhật lộ trình

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**:
  - Tài liệu người dùng và cập nhật lộ trình
- **Out-of-Scope (Non-Goals)**:
  - (Chưa có non-goals bổ sung)

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: Có `docs/11-user-guide.md` tiếng Việt hướng dẫn cài đặt, quét, nhóm trùng, nghi trùng, phân loại (gợi ý, nhóm tự động, độ chính xác, di chuyển), đổi tên, sách mới và theo dõi, xuất CSV, lịch sử và hoàn tác, hiệu năng đo được và giới hạn đã biết (chưa ký số, không tự cập nhật, chưa OCR).
- **ac-2**: `docs/07-roadmap.md` có mục trạng thái ghi các điểm khác kế hoạch (vector băm thay ONNX, theo dõi bằng quét định kỳ, cài đặt chưa ký số) và trỏ tới tài liệu 11.
- **ac-3**: Số đo hiệu năng trong hướng dẫn khớp kết quả benchmark đã chạy và nêu cách chạy lại.
- **ac-4**: Giao diện và test vẫn sạch (không đổi mã).

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Bảo đảm ranh giới kiến trúc và tính toàn vẹn của mã nguồn.
- Giữ vững các invariant hiện tại, tuân thủ TDD và phòng ngừa hồi quy (regression).
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/ của dự án, và không để lọt rò rỉ bảo mật.

## Giả định
- (assumed) người dùng đọc tiếng Việt; ảnh hưởng nếu sai: cần bản dịch.
- Worktree sạch trước khi bắt đầu; không có thay đổi của người dùng cần giữ ngoài các đường dẫn của task.
