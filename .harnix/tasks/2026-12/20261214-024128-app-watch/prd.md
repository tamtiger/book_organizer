# PRD: Theo dõi thư mục tự động và cài đặt theo dõi

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Theo dõi thư mục tự động và cài đặt theo dõi

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**:
  - Theo dõi thư mục tự động và cài đặt theo dõi
- **Out-of-Scope (Non-Goals)**:
  - (Chưa có non-goals bổ sung)

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: Cài đặt `watchMinutes` (0 = tắt, hoặc 5–1440 phút) có kiểm tra hợp lệ và báo lỗi tiếng Việt; mặc định tắt.
- **ac-2**: `watch_tick` quét lại thư mục và mẫu loại trừ của lần quét gần nhất khi đến kỳ: tắt thì không làm gì, chưa quét lần nào thì không có gì để lặp, chưa đến kỳ thì bỏ qua, kỳ tính lại từ lần bắt đầu quét; sách mới xuất hiện trong danh sách sách mới và file bị loại trừ thì không.
- **ac-3**: Thư mục không truy cập được (ổ rời rút ra) được bỏ qua mà không lỗi và thử lại ở lần sau; đang quét hoặc đang áp dụng/hoàn tác thì báo bận và không làm gián đoạn.
- **ac-4**: Tiến trình nền chạy mỗi phút khi ứng dụng mở và phát cùng sự kiện quét như quét tay; lệnh `mark_new_reviewed` xóa danh sách sách mới.
- **ac-5**: Toàn bộ test Rust, rustfmt và clippy đều sạch.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Bảo đảm ranh giới kiến trúc và tính toàn vẹn của mã nguồn.
- Giữ vững các invariant hiện tại, tuân thủ TDD và phòng ngừa hồi quy (regression).
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/ của dự án, và không để lọt rò rỉ bảo mật.

## Giả định
- (assumed) người dùng chấp nhận quét nền khi ứng dụng đang mở; ảnh hưởng nếu sai: tắt bằng cài đặt (mặc định đã tắt).
- Worktree sạch trước khi bắt đầu; không có thay đổi của người dùng cần giữ ngoài các đường dẫn của task.
