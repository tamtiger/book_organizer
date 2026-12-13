# PRD: Vector nội dung cục bộ, tín hiệu ngữ nghĩa và báo cáo độ chính xác

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Vector nội dung cục bộ, tín hiệu ngữ nghĩa và báo cáo độ chính xác

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**:
  - Vector nội dung cục bộ, tín hiệu ngữ nghĩa và báo cáo độ chính xác
- **Out-of-Scope (Non-Goals)**:
  - (Chưa có non-goals bổ sung)

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: Vector nội dung cục bộ: `embed` băm từ và n-gram ký tự của tiêu đề/chủ đề thành vector thưa chuẩn hóa, không phụ thuộc thư viện ngoài; kết quả xác định, không phân biệt dấu/hoa thường, bỏ từ vô nghĩa; `cosine` và `Centroid` (kể cả bỏ-một-phần-tử) khớp phép tính tường minh; sách liên quan gần nhau hơn sách không liên quan.
- **ac-2**: Tín hiệu `semantic` trong `suggest`: chỉ tính khi chủ đề có đủ ví dụ (từ 3 sách đã gán), độ mạnh tăng theo độ giống giữa ngưỡng sàn và ngưỡng đầy, kết hợp noisy-or với các tín hiệu khác, và lý do nêu số sách, tên chủ đề và phần trăm giống.
- **ac-3**: `suggestions` dùng nội dung các sách đã gán tay làm ví dụ: sách chưa gán được gợi ý đúng chủ đề kèm lý do `semantic`; chủ đề ít ví dụ hoặc sách lạ thì không gán bừa.
- **ac-4**: `classification_report` đo độ chính xác và độ phủ bằng cách bỏ-một-cuốn (không dùng nhãn của chính nó, không dùng quy tắc học), trả số sách đã gán, số dự đoán chắc chắn, số đúng, accuracy, coverage và thống kê theo mức; DTO camelCase.
- **ac-5**: Toàn bộ test Rust, rustfmt và clippy đều sạch.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Bảo đảm ranh giới kiến trúc và tính toàn vẹn của mã nguồn.
- Giữ vững các invariant hiện tại, tuân thủ TDD và phòng ngừa hồi quy (regression).
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/ của dự án, và không để lọt rò rỉ bảo mật.

## Giả định
- (assumed) vài chục nghìn sách tính vector theo yêu cầu vẫn đủ nhanh; ảnh hưởng nếu sai: gợi ý chậm, sẽ đo ở v1.0.
- Worktree sạch trước khi bắt đầu; không có thay đổi của người dùng cần giữ ngoài các đường dẫn của task.
