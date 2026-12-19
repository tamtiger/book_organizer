# PRD: Cứng hóa áp dụng: kiểm bản giữ bằng băm, đổi tên NFC, chủ đề trùng, trạng thái lô, tên dài

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Sửa L3, L4, L5, L6, L7, L8, L11, L12 trong lõi áp dụng theo spec.md của epic: xác minh bản giữ bằng băm, tên trùng sau NFC, chủ đề trùng, trạng thái lô chính xác, đổi tên đường dẫn dài, chặn thư mục hệ thống.

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**:
  - Cứng hóa áp dụng: kiểm bản giữ bằng băm, đổi tên NFC, chủ đề trùng, trạng thái lô, tên dài
- **Out-of-Scope (Non-Goals)**:
  - (Chưa có non-goals bổ sung)

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: Trước khi đưa bản trùng vào Thùng rác, bản giữ còn sống được xác minh bằng băm toàn bộ khớp `hash_full` của nhóm (không chỉ size và mtime): bản giữ bị sửa nội dung nhưng khôi phục cùng size và mtime thì op bị `skipped` hoặc `blocked`, bản trùng không bị recycle; trường hợp bản giữ nguyên vẹn vẫn áp dụng bình thường.
- **ac-2**: Đổi tên coi tên đích trùng sau chuẩn hóa NFC (và không phân biệt hoa thường như NTFS) với file đang có hoặc file khác cùng lô là xung đột và thêm hậu tố ` (2)` như các xung đột khác; không còn hai file có tên trông giống hệt nhau trong cùng thư mục.
- **ac-3**: Tạo hoặc đổi tên chủ đề từ chối tên trùng ở cùng cấp khi so sánh sau chuẩn hóa NFC và hạ chữ Unicode (ví dụ `LẬP TRÌNH`, `Lập trình` ở dạng NFD) bằng lỗi `topic_exists`; chủ đề khác tên vẫn tạo được.
- **ac-4**: `recover` báo cả các op di chuyển đã đối soát: `RecoverSummary` (và DTO nếu có) đếm op move chuyển sang `done` hoặc `failed`; kịch bản kill giữa lô di chuyển rồi recover không còn trả `done 0, failed 0` khi đã có op được đối soát.
- **ac-5**: Trạng thái lô phản ánh kết quả thật: lô còn op `done` kèm op `failed`, `skipped` hoặc `blocked` có trạng thái `done_with_issues` (hoàn tác được); lô không có op nào `done` mà có op không thành công có trạng thái `nothing_done` (không hoàn tác được); lô không có vấn đề vẫn là `done`; hoàn tác xong lô `interrupted` hoặc `cancelled` còn op `pending` thì các op đó chuyển `skipped` với lý do `not_run`. Giao diện dịch nhãn hai trạng thái mới và `HistoryScreen` xử lý khả năng hoàn tác đúng; dữ liệu cũ vẫn tương thích.
- **ac-6**: Đổi tên không còn bị chặn `path_too_long` khi đường dẫn mới không dài hơn đường dẫn hiện có; `RenameRowDto` có cờ `truncated` khi tên bị cắt ngắn, và `types.ts`, `mockApi.ts` đồng bộ.
- **ac-7**: `preview_move` chặn thư mục đích nằm dưới thư mục hệ thống Windows (`%SystemRoot%`, Program Files, Program Files (x86), ProgramData) bằng lỗi `dest_system_dir` kèm thông báo tiếng Việt; thư mục đích bình thường vẫn dùng được.
- **ac-8**: Không hồi quy: test Rust toàn workspace, clippy, rustfmt, kiểm tra tài liệu và test giao diện đều sạch.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Bảo đảm ranh giới kiến trúc và tính toàn vẹn của mã nguồn.
- Giữ vững các invariant hiện tại, tuân thủ TDD và phòng ngừa hồi quy (regression).
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/ của dự án, và không để lọt rò rỉ bảo mật.

## Giả định
- Trạng thái mới là chuỗi trong cột `batches.status` (không migration); dữ liệu cũ giữ nguyên trạng thái `done`.
- Worktree sạch trước khi bắt đầu; không có thay đổi của người dùng cần giữ ngoài các đường dẫn của task.
