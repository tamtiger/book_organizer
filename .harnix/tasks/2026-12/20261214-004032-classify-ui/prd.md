# PRD: Giao diện phân loại và kế hoạch di chuyển

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Giao diện phân loại và kế hoạch di chuyển

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**:
  - Giao diện phân loại và kế hoạch di chuyển
- **Out-of-Scope (Non-Goals)**:
  - (Chưa có non-goals bổ sung)

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: Lệnh Tauri: `get_topics`, `apply_template`, `add_topic`, `rename_topic`, `delete_topic`, `assign`, `assign_folder`, `suggestions`, `thumbnail`, `preview_move`, `apply_move`; `apply_move` bị từ chối khi đang quét (`scan_running`) hoặc có lệnh ghi khác (`busy`), như `apply`; test tầng Core xác nhận các từ chối này và rằng quét lại không làm mất phân công.
- **ac-2**: Màn hình Phân loại: cây chủ đề với số lượng file mỗi chủ đề, nút tạo chủ đề mẫu khi chưa có chủ đề nào, thêm, đổi tên và xóa chủ đề (xóa có xác nhận); lỗi `topic_exists` và `bad_topic` hiện thành thông báo tiếng Việt.
- **ac-3**: Danh sách đề xuất phân trang theo bộ lọc mức (Tất cả, Cao, Trung bình, Cần xem, Đã gán), chủ đề và chỉ PDF scan; mỗi dòng hiện tên, tác giả, năm, chủ đề đề xuất, độ tin cậy dạng phần trăm và các lý do tiếng Việt; PDF scan có nút Xem bìa tải ảnh thumbnail theo yêu cầu; có nút Tải thêm khi còn mục.
- **ac-4**: Gán chủ đề: chọn dòng rồi gán cho chủ đề được chọn kèm tùy chọn ghi nhớ theo tác giả hoặc thư mục; gán cả thư mục; gỡ gán; nút Chấp nhận các đề xuất mức cao gán mọi đề xuất mức cao trong một thao tác (duyệt hết các trang); chọn tất cả mục trong bộ lọc hiện tại kể cả các trang chưa tải.
- **ac-5**: Di chuyển: chọn thư mục đích (nhớ trong Settings.destRoot), Xem trước hiện số file, số bị đổi tên do trùng, số khác ổ đĩa, tổng dung lượng, bảng từ nguồn đến đích và lý do bị chặn bằng tiếng Việt; Áp dụng có hộp xác nhận nêu rõ file được chuyển thật; kết quả hiện số liệu và nút Hoàn tác lô; không có lệnh nào chạy khi chưa xác nhận.
- **ac-6**: Lịch sử hiển thị loại lô (Xóa hoặc Di chuyển); lý do hoàn tác bị bỏ qua của lô di chuyển (`occupied`, `changed`, `missing`) hiện bằng tiếng Việt; cảnh báo hoàn tác của lô di chuyển không nhắc Thùng rác.
- **ac-7**: Toàn bộ test Rust, test giao diện, tsc, build UI, rustfmt và clippy đều sạch; test smoke e2e của app vẫn chạy.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Bảo đảm ranh giới kiến trúc và tính toàn vẹn của mã nguồn.
- Giữ vững các invariant hiện tại, tuân thủ TDD và phòng ngừa hồi quy (regression).
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/ của dự án, và không để lọt rò rỉ bảo mật.

## Giả định
- (assumed) vài nghìn dòng đề xuất tải theo trang 100 là đủ nhanh; ảnh hưởng nếu sai: chậm khi tải thêm, không mất dữ liệu.
- Worktree sạch trước khi bắt đầu; không có thay đổi của người dùng cần giữ ngoài các đường dẫn của task.
