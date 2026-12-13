# PRD: Lõi nghi trùng, blocking và quy tắc giữ bản

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Lõi nghi trùng, blocking và quy tắc giữ bản

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**:
  - Lõi nghi trùng, blocking và quy tắc giữ bản
- **Out-of-Scope (Non-Goals)**:
  - (Chưa có non-goals bổ sung)

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: Chuẩn hóa tên (`normalize::normalize_name`): NFC rồi bỏ dấu tiếng Việt (đ→d), hạ chữ thường, bỏ phần mở rộng, bỏ hậu tố sao chép (`(1)`, `- Copy`, `copy of`), bỏ từ rác (`final`), đổi ký tự phân cách thành khoảng trắng và gộp khoảng trắng; giữ riêng các token phiên bản (năm 1900-2099, `2nd/3rd/4th edition`, `ed 4`, `v2`, `vol 3`, `tap 2`) trong `version_tokens` đã sắp xếp, không lẫn vào `tokens` cơ sở; hai tên chỉ khác dấu/hoa thường/phân cách cho cùng `key`.
- **ac-2**: Nhóm nghi trùng (`similar::similar_groups`): chỉ gom các file vật lý khác nhau (không hardlink, không rỗng, không lỗi); cụm mà mọi thành viên cùng `hash_full` không được báo (đó là trùng chắc chắn); loại nhóm theo thứ tự ưu tiên `version` (token phiên bản khác nhau), `format` (cùng khóa tên, khác phần mở rộng), `size` (tên giống và dung lượng chênh ≤ ngưỡng %), `name` (tên giống, nội dung khác); hai tên không liên quan không vào cùng nhóm; mỗi nhóm có lý do tiếng Việt và điểm tương đồng.
- **ac-3**: Blocking theo tiền tố token hiếm nhất (prefix filtering, không bỏ sót cặp có Dice từ ngưỡng trở lên); khối vượt giới hạn bị bỏ qua và đếm trong skipped_blocks; 50.000 tên tổng hợp: số cặp so sánh dưới 1% của n(n-1)/2 và dưới 20 giây trong bản debug.
- **ac-4**: Quy tắc giữ bản (`keep::rank`): sắp theo thứ tự (1) thư mục ưu tiên, (2) thứ tự định dạng cấu hình (mặc định epub > pdf > mobi > khác), (3) điểm metadata (chưa có dữ liệu nên coi là bằng nhau, chừa chỗ cho v0.3), (4) dung lượng lớn hơn khi cùng định dạng, (5) ngày tạo cũ hơn, nhưng không dùng ngày tạo khi nó bất thường (ngày tạo mới hơn ngày sửa quá 1 ngày, dấu hiệu bản sao chép) mà dùng ngày sửa, rồi đường dẫn ngắn, rồi thứ tự chữ cái; luôn trả lý do cho tiêu chí quyết định; `exact_groups` dùng cùng quy tắc và với cấu hình mặc định giữ nguyên hành vi v0.1.
- **ac-5**: Lưu trữ: migration v3 thêm bảng `settings` (khóa/giá trị), `dismissals` (khóa nhóm đã bỏ qua) và cột `files.ctime` (cho phép NULL); DB v2 có dữ liệu nâng lên v3 không mất dòng nào; scanner ghi `ctime` (nano giây) cho file mới quét.
- **ac-6**: Dịch vụ: `Service::similar_groups`, `settings`, `save_settings`, `dismiss_similar` trả DTO camelCase đã được test hợp đồng; cài đặt (thư mục ưu tiên, thứ tự định dạng, ngưỡng tên, ngưỡng dung lượng %, giới hạn khối) được lưu và đọc lại, giá trị không hợp lệ bị từ chối bằng mã lỗi `bad_settings`; nhóm đã bỏ qua không xuất hiện lại; nhóm nghi trùng không bao giờ xóa được: `apply` với `group_id` của nhóm nghi trùng trả `unknown_group` và không file nào bị đụng tới.
- **ac-7**: Toàn bộ bộ test của workspace, clippy và rustfmt đều sạch sau thay đổi (không làm hỏng test v0.1).

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Bảo đảm ranh giới kiến trúc và tính toàn vẹn của mã nguồn.
- Giữ vững các invariant hiện tại, tuân thủ TDD và phòng ngừa hồi quy (regression).
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/ của dự án, và không để lọt rò rỉ bảo mật.

## Giả định
- (validated) Schema hiện là v2 và scanner chưa lưu ctime. - (assumed) Dice 0.85 là ngưỡng thận trọng hợp lý, cấu hình được; ảnh hưởng nếu sai: nhiều/ít gợi ý hơn, không mất dữ liệu.
- Worktree sạch trước khi bắt đầu; không có thay đổi của người dùng cần giữ ngoài các đường dẫn của task.
