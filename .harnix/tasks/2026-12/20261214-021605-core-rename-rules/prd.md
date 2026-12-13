# PRD: Bộ quy tắc đổi tên thuần và bộ quy tắc đã lưu

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Bộ quy tắc đổi tên thuần và bộ quy tắc đã lưu

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**:
  - Bộ quy tắc đổi tên thuần và bộ quy tắc đã lưu
- **Out-of-Scope (Non-Goals)**:
  - (Chưa có non-goals bổ sung)

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: Kiểm tra quy tắc (`rename::validate`): trường mẫu không tồn tại, ngoặc `[`/`{` không cân hoặc lồng nhau, regex sai hay vượt giới hạn kích thước, số bước hoặc độ rộng đánh số ngoài khoảng trả lỗi `bad_rule` bằng tiếng Việt, nêu rõ phần sai; quy tắc hợp lệ được đọc/ghi JSON có trường `type`.
- **ac-2**: Mẫu từ metadata: `{title}`, `{author}`, `{year}`, `{isbn}`, `{topic}`, `{name}` (và bí danh `{tieu_de}`, `{tac_gia}`, `{nam}`, `{chu_de}`); `[...]` là phần tùy chọn bị bỏ nguyên khối khi một trường trong đó rỗng (mẫu mặc định `{title}[ - {author}][ ({year})]` cho `Clean Code - Robert Martin (2008)`, thiếu tác giả thì `Clean Code (2008)`); trường bắt buộc ngoài `[...]` bị thiếu thì kết quả báo `missing` và không tạo tên; `\` thoát ký tự kế tiếp.
- **ac-3**: Quy tắc làm sạch, hoa thường, tìm/thay và đánh số hoạt động đúng và áp lần lượt theo thứ tự: gạch dưới thành cách, bỏ dấu `(1)`/`- Copy`/`[website]`, gộp khoảng trắng, trim kể cả dấu chấm cuối; chế độ lower/upper/title/sentence xử lý đúng chữ Việt có dấu; tìm/thay chữ thường hoặc regex có nhóm bắt `$1`, tùy chọn phân biệt hoa thường; đánh số tiền tố/hậu tố với start, step, độ rộng, dấu phân cách theo thứ tự chọn; phần mở rộng luôn giữ nguyên.
- **ac-4**: Tên kết quả được làm sạch: ký tự cấm Windows thành `_`, bỏ dấu chấm và cách ở cuối, tên rỗng sau xử lý báo `missing`, tên dài bị cắt ở ranh giới ký tự (không cắt giữa chữ có dấu) theo giới hạn cho trước mà vẫn giữ phần mở rộng.
- **ac-5**: Bộ quy tắc đã lưu: migration v7 thêm bảng `rename_rulesets`; `save_ruleset` (cùng tên, không phân biệt hoa thường, thì cập nhật), `rulesets`, `delete_ruleset`; bộ quy tắc không hợp lệ bị từ chối `bad_rule` và không được lưu; tên rỗng là `bad_ruleset_name`; id lạ khi xóa là `unknown_ruleset`.
- **ac-6**: Xem trước đổi tên (`rename_preview`) trả cho từng file tên cũ, tên mới, trạng thái (`changed`, `unchanged`, `missing_data`, `blocked`), lý do và cờ hậu tố do trùng tên; dữ liệu từ metadata và chủ đề đã gán; đánh số theo thứ tự đường dẫn; không đụng tới file nào; tên trùng nhau hoặc trùng file có sẵn được thêm hậu tố ` (2)` như di chuyển; hợp đồng JSON camelCase được test.
- **ac-7**: Toàn bộ test Rust và giao diện, rustfmt và clippy đều sạch.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Bảo đảm ranh giới kiến trúc và tính toàn vẹn của mã nguồn.
- Giữ vững các invariant hiện tại, tuân thủ TDD và phòng ngừa hồi quy (regression).
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/ của dự án, và không để lọt rò rỉ bảo mật.

## Giả định
- (validated) crate regex đã có trong Cargo.lock. - (assumed) chữ Việt viết hoa đầu từ bằng to_uppercase của Unicode là đủ cho chế độ title; ảnh hưởng nếu sai: tên hơi khác kỳ vọng, người dùng thấy trong xem trước.
- Worktree sạch trước khi bắt đầu; không có thay đổi của người dùng cần giữ ngoài các đường dẫn của task.

## Giả định
- (validated) crate regex đã có trong Cargo.lock. - (assumed) chữ Việt viết hoa đầu từ bằng to_uppercase của Unicode là đủ cho chế độ title; ảnh hưởng nếu sai: tên hơi khác kỳ vọng, người dùng thấy trong xem trước.
- Worktree sạch trước khi bắt đầu; không có thay đổi của người dùng cần giữ ngoài các đường dẫn của task.
