# PRD: Đo hiệu năng kho 50.000 sách và tối ưu điểm nghẽn

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Đo hiệu năng kho 50.000 sách và tối ưu điểm nghẽn

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**:
  - Đo hiệu năng kho 50.000 sách và tối ưu điểm nghẽn
- **Out-of-Scope (Non-Goals)**:
  - (Chưa có non-goals bổ sung)

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: Có benchmark kho lớn (`tests/perf.rs`, chạy bằng `--ignored` ở chế độ release, số sách chỉnh bằng `BO_BENCH_FILES`) đo gợi ý, gom cụm, báo cáo độ chính xác, nghi trùng và nhóm trùng trên 50.000 sách nạp thẳng vào DB, kèm ca xấu nhất là tiêu đề gần như khác nhau hoàn toàn.
- **ac-2**: Gom cụm dùng chỉ mục đảo (không so từng sách với mọi tâm nhóm): 20.000 tiêu đề khác nhau gom dưới 2 giây ở bản release (trước tối ưu 8,7 giây); kết quả gom vẫn đúng ở các test hiện có; giới hạn mỗi lần gom nâng lên 50.000 sách.
- **ac-3**: Test bảo vệ trong bộ test thường kiểm tra thời gian phân tích tăng gần tuyến tính (không bậc hai) khi số sách tăng 4 lần.
- **ac-4**: Số đo 50.000 sách ở bản release: một trang gợi ý, gom cụm, báo cáo, nghi trùng đều dưới 1 giây (xác minh bằng benchmark và ghi vào tài liệu người dùng).
- **ac-5**: Toàn bộ test Rust, rustfmt và clippy đều sạch.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Bảo đảm ranh giới kiến trúc và tính toàn vẹn của mã nguồn.
- Giữ vững các invariant hiện tại, tuân thủ TDD và phòng ngừa hồi quy (regression).
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/ của dự án, và không để lọt rò rỉ bảo mật.

## Giả định
- (assumed) tiêu đề thật tiếng Việt phân bố giữa hai ca đo (cùng chủ đề và gần như khác hoàn toàn); ảnh hưởng nếu sai: thời gian nằm trong khoảng hai ca.
- Worktree sạch trước khi bắt đầu; không có thay đổi của người dùng cần giữ ngoài các đường dẫn của task.
