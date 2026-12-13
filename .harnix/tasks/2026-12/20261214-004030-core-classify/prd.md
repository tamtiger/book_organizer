# PRD: Cây chủ đề, đề xuất phân loại và quy tắc học

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Cây chủ đề, đề xuất phân loại và quy tắc học

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**:
  - Cây chủ đề, đề xuất phân loại và quy tắc học
- **Out-of-Scope (Non-Goals)**:
  - (Chưa có non-goals bổ sung)

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: Cây chủ đề: migration v5 thêm bảng `topics`, `topic_rules`, `assignments`; `apply_template` tạo bộ chủ đề mẫu tiếng Việt (Lập trình, Kinh tế, Văn học, Khoa học, Kỹ năng sống, Giáo khoa, Lịch sử, Ngoại ngữ, Y học, Khác) đúng một lần; thêm, đổi tên, xóa chủ đề hoạt động; tên rỗng trả `bad_topic`, tên trùng cùng cấp trả `topic_exists`, xóa chủ đề còn chủ đề con trả `topic_has_children`; xóa chủ đề gỡ luôn phân công và quy tắc học của nó.
- **ac-2**: Tín hiệu phân loại (`classify::suggest`, hàm thuần): subject nhúng khớp từ khóa chủ đề (trọng số 0,85), tiêu đề (0,65) và tên thư mục cha (0,55) được so sau khi bỏ dấu và hạ chữ thường; điểm của một chủ đề là 1 trừ tích (1 - trọng số) của các tín hiệu khớp; chọn chủ đề điểm cao nhất; mỗi đề xuất có danh sách lý do tiếng Việt nêu rõ tín hiệu nào đóng góp; không có tín hiệu nào thì không đề xuất chủ đề (confidence 0).
- **ac-3**: Mức tin cậy: `high` khi điểm không dưới ngưỡng cao (mặc định 0,8), `medium` khi không dưới ngưỡng thấp (mặc định 0,5), còn lại `low` (hàng chờ Cần xem); hai ngưỡng nằm trong Settings (`thresholdHigh`, `thresholdLow`), lưu và đọc lại được, giá trị ngoài (0;1] hoặc thấp lớn hơn cao bị `bad_settings`; file `is_scan` không có tín hiệu nào luôn ở mức `low` kèm cờ scan.
- **ac-4**: Quy tắc học: gán chủ đề với `remember = author` hoặc `folder` lưu quy tắc; từ đó mọi file cùng tác giả (hoặc cùng tên thư mục cha) chưa gán tay được đề xuất chủ đề đó với điểm 0,95 hoặc 0,9 và lý do nêu rõ quy tắc; quy tắc tác giả so khớp sau khi bỏ dấu và hạ chữ thường, tác giả rỗng không tạo quy tắc.
- **ac-5**: Gán tay: `assign` lưu phân công theo file và giữ qua lần quét lại; phân công thắng đề xuất tự động và hiện `assigned = true` với mức `assigned`; `topic_id = None` gỡ phân công; gán vào chủ đề không tồn tại trả `unknown_topic`; `assign_folder` gán mọi file cùng thư mục cha với file được chọn.
- **ac-6**: Danh sách đề xuất (`suggestions`) phân trang (`limit`, `offset`, tối đa 500 mỗi trang) và lọc theo mức, chủ đề, chỉ PDF scan; trả kèm tổng số và số lượng theo từng mức (`high`, `medium`, `low`, `assigned`) tính trên toàn bộ kết quả lọc trước phân trang; mỗi mục có tên, tiêu đề, tác giả, năm, `isScan`, chủ đề, điểm, mức và lý do; hợp đồng JSON camelCase được test.
- **ac-7**: Thumbnail: `thumbnail(file_id)` trả data URL PNG (`data:image/png;base64,...`) cho PDF scan, ghi cache trong thư mục `thumbs` cạnh DB theo (file, mtime) và dùng lại lần sau; file không phải PDF scan hoặc không đọc được trả lỗi `no_thumbnail`, id lạ trả `unknown_file`; không bao giờ ghi vào thư mục được quét.
- **ac-8**: Toàn bộ test Rust và giao diện, rustfmt đều sạch, kể cả test hợp đồng của Settings mới và kiểu TypeScript tương ứng.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Bảo đảm ranh giới kiến trúc và tính toàn vẹn của mã nguồn.
- Giữ vững các invariant hiện tại, tuân thủ TDD và phòng ngừa hồi quy (regression).
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/ của dự án, và không để lọt rò rỉ bảo mật.

## Giả định
- (validated) book_meta có subject, title, author, folder_hint, is_scan sau task trước. - (assumed) trọng số 0,85/0,65/0,55 cho kết quả hợp lý trên kho thật; ảnh hưởng nếu sai: nhiều mục vào hàng chờ, không mất dữ liệu; đo ở tập mẫu có nhãn do người dùng cung cấp.
- Worktree sạch trước khi bắt đầu; không có thay đổi của người dùng cần giữ ngoài các đường dẫn của task.
