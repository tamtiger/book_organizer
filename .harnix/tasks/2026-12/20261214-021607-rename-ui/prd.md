# PRD: Giao diện đổi tên hàng loạt

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Giao diện đổi tên hàng loạt

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**:
  - Giao diện đổi tên hàng loạt
- **Out-of-Scope (Non-Goals)**:
  - (Chưa có non-goals bổ sung)

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: Lệnh Tauri `rename_preview`, `apply_rename`, `get_rulesets`, `save_ruleset`, `delete_ruleset`; `apply_rename` bị từ chối khi đang quét (`scan_running`) hoặc bận như `apply`; bộ lọc `query` của đề xuất lọc theo chuỗi con (không phân biệt hoa thường) của đường dẫn và có test.
- **ac-2**: Màn hình Đổi tên: chọn file bằng ô tìm theo đường dẫn, danh sách phân trang có hộp chọn, chọn tất cả theo bộ lọc (duyệt hết các trang) và bỏ chọn; cho biết số file đã chọn.
- **ac-3**: Trình soạn quy tắc: thêm, xóa, đổi thứ tự các quy tắc làm sạch, hoa thường, tìm/thay (có tùy chọn regex và phân biệt hoa thường), mẫu từ metadata, đánh số; nút “Mẫu chuẩn” thêm mẫu `{title}[ - {author}][ ({year})]`; lỗi quy tắc từ backend (`bad_rule`) hiện ngay bằng tiếng Việt.
- **ac-4**: Xem trước trước → sau tự cập nhật khi đổi file chọn hoặc quy tắc: bảng tên cũ, tên mới, trạng thái (đổi, không đổi, thiếu dữ liệu kèm trường thiếu, bị chặn kèm lý do, đổi vì trùng); tổng số liệu; mỗi dòng có hộp chọn để bỏ khỏi lần áp dụng.
- **ac-5**: Áp dụng cần hộp xác nhận nêu số file, chỉ gửi các dòng được chọn và có trạng thái đổi; sau khi áp dụng hiện kết quả và nút Hoàn tác lô; không gọi `apply_rename` trước khi xác nhận hoặc khi không có dòng nào đổi.
- **ac-6**: Bộ quy tắc đã lưu: lưu theo tên (ghi đè cùng tên), nạp lại vào trình soạn, xóa có xác nhận; lỗi tên trống hiện tiếng Việt.
- **ac-7**: Toàn bộ test Rust và giao diện, tsc, build UI, rustfmt và clippy đều sạch.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Bảo đảm ranh giới kiến trúc và tính toàn vẹn của mã nguồn.
- Giữ vững các invariant hiện tại, tuân thủ TDD và phòng ngừa hồi quy (regression).
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/ của dự án, và không để lọt rò rỉ bảo mật.

## Giả định
- (assumed) vài nghìn file được xem trước mỗi lần là đủ nhanh; ảnh hưởng nếu sai: chậm khi chọn rất nhiều file.
- Worktree sạch trước khi bắt đầu; không có thay đổi của người dùng cần giữ ngoài các đường dẫn của task.
