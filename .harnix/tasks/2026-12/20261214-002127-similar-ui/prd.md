# PRD: Giao diện nghi trùng, so sánh và cài đặt quy tắc

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Giao diện nghi trùng, so sánh và cài đặt quy tắc

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**:
  - Giao diện nghi trùng, so sánh và cài đặt quy tắc
- **Out-of-Scope (Non-Goals)**:
  - (Chưa có non-goals bổ sung)

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: Màn hình Nghi trùng liệt kê các nhóm từ `similar_groups`: mỗi nhóm hiện loại (Khác phiên bản, Khác định dạng, Dung lượng gần nhau, Tên gần giống) bằng tiếng Việt, lý do, và thẻ so sánh cạnh nhau cho từng file (tên file, định dạng, dung lượng, ngày sửa, ổ); bản được gợi ý giữ có nhãn "Gợi ý giữ" cùng lý do; nhóm khác phiên bản/định dạng ghi rõ "mặc định giữ cả hai"; có thể lọc theo loại; khi không có nhóm thì hiện trạng thái rỗng.
- **ac-2**: Màn hình Nghi trùng không có bất kỳ nút xóa nào: mỗi nhóm chỉ có "Mở thư mục" cho từng file và "Không phải trùng" (bỏ qua nhóm); bấm "Không phải trùng" gọi `dismiss_similar` và nhóm biến mất khỏi danh sách; nếu `skippedBlocks` > 0 hiện cảnh báo nêu số file chưa được so sánh.
- **ac-3**: Màn hình Cài đặt cho sửa: danh sách thư mục ưu tiên (thêm bằng hộp thoại chọn thư mục, xóa từng mục), thứ tự định dạng (đưa lên/xuống), ngưỡng giống tên, ngưỡng chênh dung lượng %, giới hạn khối; bấm Lưu gọi `save_settings`, thành công hiện "Đã lưu", lỗi `bad_settings` hiện thông báo tiếng Việt của máy chủ và giữ nguyên giá trị người dùng đang nhập.
- **ac-4**: Màn hình Nhóm trùng chắc chắn hiện thêm định dạng của từng bản; thanh điều hướng có thêm "Nghi trùng" và "Cài đặt"; sau khi quét xong danh sách nghi trùng được tải lại khi mở màn hình.
- **ac-5**: Lệnh "Mở thư mục" (`reveal`) chỉ mở được file đã có trong cơ sở dữ liệu: đường dẫn lạ bị từ chối bằng mã `unknown_path` và không chạy tiến trình nào; đường dẫn hợp lệ gọi Explorer với đối số `/select,` và đường dẫn đó; các lệnh Tauri mới `similar_groups`, `dismiss_similar`, `get_settings`, `save_settings`, `reveal` được đăng ký.
- **ac-6**: Toàn bộ test giao diện, test Rust của workspace, build giao diện, clippy và rustfmt đều sạch; app khởi động được (smoke) với giao diện mới.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Bảo đảm ranh giới kiến trúc và tính toàn vẹn của mã nguồn.
- Giữ vững các invariant hiện tại, tuân thủ TDD và phòng ngừa hồi quy (regression).
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/ của dự án, và không để lọt rò rỉ bảo mật.

## Giả định
- (validated) Giao diện hiện có 4 màn hình và fakeApi trong test; (assumed) Explorer chấp nhận `/select,` với raw_arg, ảnh hưởng nếu sai: chỉ mở thư mục thay vì chọn file.
- Worktree sạch trước khi bắt đầu; không có thay đổi của người dùng cần giữ ngoài các đường dẫn của task.
