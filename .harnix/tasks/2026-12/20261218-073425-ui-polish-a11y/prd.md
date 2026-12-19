# PRD: Hoàn thiện giao diện: bố cục hẹp, lỗi theo màn, focus và trợ năng, tóm tắt quét, cài đặt

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Hoàn thiện giao diện theo spec.md của epic: bố cục hẹp, lỗi theo màn, focus và trợ năng, tóm tắt quét, ô lọc đuôi file, nhãn trạng thái lô mới, các lỗi UX nhỏ.

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**:
  - Hoàn thiện giao diện: bố cục hẹp, lỗi theo màn, focus và trợ năng, tóm tắt quét, cài đặt
- **Out-of-Scope (Non-Goals)**:
  - (Chưa có non-goals bổ sung)

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: Bố cục hẹp: `styles.css` có `@media (max-width: 900px)` đưa `.organize-layout` về một cột và thanh `.bar` sticky gọn; `.filters` xuống dòng (`flex-wrap`); thẻ gợi ý (`.suggestions .card`, `.compare .card`) không kéo chip và nút ra hết chiều ngang (`align-items: flex-start`); `select` và `input[type=checkbox]` có kiểu `:focus-visible`.
- **ac-2**: Lỗi theo màn: banner lỗi toàn cục tự xóa khi đổi màn và khi một thao tác kế tiếp thành công; lỗi thêm chủ đề và lưu bộ quy tắc hiện ngay cạnh ô nhập (`role=alert`); Enter trong ô tên chủ đề và ô tên bộ quy tắc thực hiện thêm hoặc lưu; ô số trong Cài đặt rỗng hoặc ngoài biên báo đúng tên ô sai, lỗi hiện cạnh nút Lưu và tự xóa khi người dùng sửa.
- **ac-3**: Focus và trạng thái: sau khi xác nhận ở Modal (Kế hoạch, Di chuyển, Đổi tên) và sau Hoàn tác (Kế hoạch, Lịch sử), focus chuyển tới tiêu đề kết quả (`tabIndex=-1`); kết quả áp dụng, kết quả hoàn tác và "Đã lưu" nằm trong vùng `role=status` để trình đọc màn hình đọc được.
- **ac-4**: Màn Quét có tóm tắt kết quả sau khi quét xong (số file, lỗi, cloud-only, liên kết bị bỏ qua, gốc offline từ `offlineRoots`); khi có lỗi quét có nút xem danh sách file lỗi (gọi `scanErrors`, tối đa 50 mục, đường dẫn và lý do tiếng Việt); nhãn pha cuối không còn kẹt ở "Đang tính hash"; đường dẫn gốc tương đối bị cảnh báo, và đường dẫn đã có (không phân biệt hoa thường, bỏ dấu `\` cuối) báo "đã có trong danh sách" thay vì bỏ qua im lặng.
- **ac-5**: Cài đặt có mục chọn định dạng quét (`scanExtensions`): các định dạng sách mặc định kèm txt, docx bật tắt được, ít nhất một định dạng phải được chọn, lưu và nạp lại đúng; Cài đặt tải lỗi có nút Thử lại.
- **ac-6**: Các lỗi UX nhỏ: Đổi tên không báo lỗi quy tắc trống trước khi người dùng nhập và giữ xem trước cũ mờ đi khi một quy tắc sai; ô "Bước" của quy tắc Đánh số cho phép rỗng tạm thời; thông báo "Đã gán N file" tự mất sau khi người dùng làm việc khác; thông báo lỗi chung nêu rõ việc cần làm tiếp; nút Xuất CSV nằm cạnh tiêu đề màn Nhóm trùng; nút "Xác nhận" nêu rõ hành động; số đếm trong Lịch sử viết hoa nhất quán.
- **ac-7**: Không hồi quy: toàn bộ test giao diện và build TypeScript sạch.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Bảo đảm ranh giới kiến trúc và tính toàn vẹn của mã nguồn.
- Giữ vững các invariant hiện tại, tuân thủ TDD và phòng ngừa hồi quy (regression).
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/ của dự án, và không để lọt rò rỉ bảo mật.

## Giả định
- Test mới nằm trong `ui/tests/polish.test.tsx` (tên chứa `polish`).
- Worktree sạch trước khi bắt đầu; không có thay đổi của người dùng cần giữ ngoài các đường dẫn của task.
