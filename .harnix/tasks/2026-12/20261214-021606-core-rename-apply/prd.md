# PRD: Đổi tên an toàn: hoán đổi, chuỗi phụ thuộc, áp dụng qua journal

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Đổi tên an toàn: hoán đổi, chuỗi phụ thuộc, áp dụng qua journal

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**:
  - Đổi tên an toàn: hoán đổi, chuỗi phụ thuộc, áp dụng qua journal
- **Out-of-Scope (Non-Goals)**:
  - (Chưa có non-goals bổ sung)

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: Với `allow_chain`, đích là tên mà file khác trong cùng lô sắp rời đi không bị coi là bị chiếm: các thao tác được sắp xếp theo thứ tự phụ thuộc (chuỗi a→b, b→c, c→d chạy c trước), và vòng (hoán đổi a↔b, xoay 3 file) được giải bằng một tên tạm `.bo-swap-*.tmp` rồi hoàn tất; kết quả cuối đúng và không còn file tạm.
- **ac-2**: Tên đích mà file không di chuyển (bị chặn hoặc không nằm trong lô) đang giữ vẫn bị coi là bị chiếm và được thêm hậu tố ` (2)`; không bật `allow_chain` thì hoán đổi vẫn là xung đột và không bao giờ ghi đè.
- **ac-3**: Lỗi giữa chừng không làm mất file: đích bị chiếm sau khi lập kế hoạch khiến thao tác bị bỏ qua và mọi thao tác phụ thuộc cũng bị bỏ qua; mọi file còn nguyên.
- **ac-4**: Hoàn tác lô có chuỗi hoặc hoán đổi chạy theo thứ tự ngược và trả đúng tên cũ cho mọi file, kể cả khi dùng tên tạm; dòng `files` đi theo file ở mọi bước.
- **ac-5**: Service: `apply_rename` lập lại kế hoạch từ cùng đầu vào rồi áp dụng qua nhật ký di chuyển (lô `kind=move`, hoàn tác được), `done` đếm số file chứ không đếm bước đỗ tạm; xem trước dùng tên cuối cùng của file hoán đổi; quy tắc rỗng hoặc sai bị từ chối `bad_rule` trước khi đụng file.
- **ac-6**: Toàn bộ test Rust và giao diện, rustfmt và clippy đều sạch.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Bảo đảm ranh giới kiến trúc và tính toàn vẹn của mã nguồn.
- Giữ vững các invariant hiện tại, tuân thủ TDD và phòng ngừa hồi quy (regression).
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/ của dự án, và không để lọt rò rỉ bảo mật.

## Giả định
- (assumed) tên `.bo-swap-<id>-<n>.tmp` không trùng file của người dùng; được kiểm tra không tồn tại trước khi dùng.
- Worktree sạch trước khi bắt đầu; không có thay đổi của người dùng cần giữ ngoài các đường dẫn của task.
