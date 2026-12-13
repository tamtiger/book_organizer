# PRD: Gom cụm tự động với nhãn c-TF-IDF

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Gom cụm tự động với nhãn c-TF-IDF

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**:
  - Gom cụm tự động với nhãn c-TF-IDF
- **Out-of-Scope (Non-Goals)**:
  - (Chưa có non-goals bổ sung)

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: Gom cụm: `cluster` gom các tiêu đề giống nhau thành nhóm bằng vector nội dung, bỏ nhóm dưới 3 cuốn, sách rỗng hoặc lạ, nhóm lớn nhất đứng đầu, kết quả xác định và an toàn với đầu vào rỗng.
- **ac-2**: Nhãn nhóm bằng c-TF-IDF: các từ đặc trưng nhất của nhóm (giữ dấu tiếng Việt, bỏ từ vô nghĩa, tối đa 4 từ), không dùng LLM.
- **ac-3**: `clusters` của Service chỉ gom sách chưa có chủ đề, trả từ khóa, số lượng, vài tên mẫu và danh sách file; đặt tên nhóm bằng `add_topic` rồi `assign` thì các sách rời khỏi gợi ý gom cụm; giới hạn số sách mỗi lần và báo số bị bỏ qua; DTO camelCase.
- **ac-4**: Lệnh Tauri `clusters` và `classification_report` hoạt động.
- **ac-5**: Toàn bộ test Rust, rustfmt và clippy đều sạch.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Bảo đảm ranh giới kiến trúc và tính toàn vẹn của mã nguồn.
- Giữ vững các invariant hiện tại, tuân thủ TDD và phòng ngừa hồi quy (regression).
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/ của dự án, và không để lọt rò rỉ bảo mật.

## Giả định
- (assumed) ngưỡng gom 0.12 phù hợp tiêu đề ngắn tiếng Việt; ảnh hưởng nếu sai: nhóm quá rộng hoặc quá vụn, chỉnh được sau khi có dữ liệu thật.
- Worktree sạch trước khi bắt đầu; không có thay đổi của người dùng cần giữ ngoài các đường dẫn của task.
