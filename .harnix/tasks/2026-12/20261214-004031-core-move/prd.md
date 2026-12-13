# PRD: Di chuyển file: planner, copy-verify, journal và hoàn tác

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Di chuyển file: planner, copy-verify, journal và hoàn tác

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**:
  - Di chuyển file: planner, copy-verify, journal và hoàn tác
- **Out-of-Scope (Non-Goals)**:
  - (Chưa có non-goals bổ sung)

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: Di chuyển cùng ổ đĩa là một lần đổi tên nguyên tử không ghi đè (MoveFileExW không REPLACE_EXISTING); dòng `files` đổi sang đường dẫn mới và giữ hash, id, metadata và phân công chủ đề; thư mục đích được tạo khi cần.
- **ac-2**: Xung đột không bao giờ ghi đè: đích đã có file hoặc trùng chỉ khác hoa thường trong cùng lô thì thêm hậu tố ` (2)`, ` (3)`; đích xuất hiện sau khi lập kế hoạch bị bỏ qua (`dest_exists`) và file lạ giữ nguyên; đổi hoa thường của chính file đó được phép.
- **ac-3**: Kiểm tra đầu vào khi lập kế hoạch: đường dẫn tương đối hoặc có `..` hoặc tiền tố `\\?\` là `bad_path`; tên chứa ký tự cấm, tên thiết bị (CON, NUL...), kết thúc bằng dấu chấm hoặc cách, hoặc thành phần dài hơn 255 là `bad_name`; đường dẫn đầy đủ dài hơn 259 ký tự là `path_too_long`; đích trùng nguồn là `same_location`; file lạ hoặc đã mất là `unknown_file` hay `source_missing`; file placeholder đám mây hoặc reparse là `not_regular`; mọi op bị chặn đều được ghi vào nhật ký và không đụng tới file.
- **ac-4**: Khác ổ đĩa: sao chép sang `<đích>.bo-part`, flush, so sánh hash BLAKE3 toàn phần với nguồn, đổi tên vào chỗ (không ghi đè), giữ mtime, rồi mới đưa nguồn vào Thùng rác; sai hash hay lỗi thì xóa file tạm và nguồn còn nguyên; nếu không đưa được nguồn vào Thùng rác thì giữ cả hai bản và op `failed` với lý do `source_not_removed`.
- **ac-5**: Nhật ký ghi trước (write-ahead): lô và các op được commit trước khi đụng file, mỗi op chuyển `in_progress` trước khi di chuyển; nguồn đổi hoặc mất sau lập kế hoạch bị bỏ qua (`changed`, `missing`); huỷ giữa chừng dừng giữa hai file; `recover` xử lý op bị gián đoạn dựa trên đĩa: đích có nguồn mất là `done`, chưa bắt đầu là `interrupted`, cả hai cùng tồn tại là `both_exist` (không xóa gì), xóa file `.bo-part` mồ côi.
- **ac-6**: Hoàn tác di chuyển (`undo`): đưa file về đường dẫn cũ, không bao giờ ghi đè; bỏ qua có lý do và thử lại được khi đường dẫn cũ đã bị chiếm (`occupied`), file ở đích đã bị sửa (`changed`) hoặc mất (`missing`); trạng thái lô `undone` hoặc `partially_undone`; hoạt động cả với lô khác ổ đĩa (sao chép về và kiểm tra hash).
- **ac-7**: Service: `preview_move`/`apply_move` đặt file vào `<thư mục đích>\<đường dẫn chủ đề>\<tên file>` với tên chủ đề được làm sạch cho hợp lệ trên Windows; xem trước trả số lượng planned, blocked, renamed, cross_volume, tổng byte và không đụng file; thư mục đích không phải đường dẫn tuyệt đối trả `bad_dest`, chủ đề lạ trả `unknown_topic`; `preview_move_to`/`apply_move_to` cho đường dẫn chính xác (dùng khi đổi tên); `history` có trường `kind` (`delete` hoặc `move`); Settings có `destRoot` hợp lệ khi rỗng hoặc tuyệt đối; hợp đồng JSON camelCase được test.
- **ac-8**: Toàn bộ test Rust và giao diện, rustfmt và clippy đều sạch, kể cả kiểu TypeScript của Settings.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Bảo đảm ranh giới kiến trúc và tính toàn vẹn của mã nguồn.
- Giữ vững các invariant hiện tại, tuân thủ TDD và phòng ngừa hồi quy (regression).
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/ của dự án, và không để lọt rò rỉ bảo mật.

## Giả định
- (validated) MoveFileExW không cờ từ chối khi đích tồn tại. - (assumed) khác ổ đĩa được suy ra từ số serial volume của nguồn so với thư mục cha gần nhất của đích; ảnh hưởng nếu sai: dùng nhầm đường sao chép (chậm hơn nhưng vẫn an toàn). - (assumed) ổ HDD ngoài exFAT/NTFS đều hỗ trợ Thùng rác riêng; nếu không thì Recycler báo lỗi và bản sao được giữ cả hai.
- Worktree sạch trước khi bắt đầu; không có thay đổi của người dùng cần giữ ngoài các đường dẫn của task.
