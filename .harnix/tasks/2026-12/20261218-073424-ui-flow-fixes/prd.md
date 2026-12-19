# PRD: Luồng nhóm trùng và kế hoạch trên giao diện: đổi bản giữ, tải lại sau áp dụng, giữ lựa chọn

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Sửa U01, U02, U03, U11, U17, U25, U26 trên giao diện theo spec.md của epic: lọc Nghi trùng, đổi bản giữ, tải lại sau áp dụng, giữ lựa chọn và trạng thái khi đổi màn.

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**:
  - Luồng nhóm trùng và kế hoạch trên giao diện: đổi bản giữ, tải lại sau áp dụng, giữ lựa chọn
- **Out-of-Scope (Non-Goals)**:
  - (Chưa có non-goals bổ sung)

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: Nghi trùng: khi lọc theo một loại mà nhóm cuối của loại đó bị loại (Không phải trùng), bộ lọc tự quay về "Tất cả" và chip tương ứng có `aria-pressed=true`; không còn danh sách trống không giải thích.
- **ac-2**: Nhóm trùng: mỗi bản có nút "Giữ bản này": một thao tác đưa bản đó thành bản giữ (bỏ đánh dấu bản đó, đánh dấu các bản còn lại); bản đang giữ luôn có nhãn "Giữ"; lý do giữ hiển thị đúng với lựa chọn hiện tại (khi người dùng đổi bản giữ, lý do ghi là do người dùng chọn); ô đánh dấu bị khóa có giải thích nói rõ cách đổi.
- **ac-3**: Sau khi áp dụng hoặc hoàn tác (ở màn Kế hoạch và Lịch sử), Nhóm trùng khóa việc đánh dấu và nút xem kế hoạch cho đến khi quét lại, banner nhắc quét lại có nút "Đến màn Quét"; quét xong thì mở khóa; không còn cho đánh dấu các file đã vào Thùng rác.
- **ac-4**: Khi áp dụng báo lỗi, lựa chọn của người dùng không bị xóa; danh sách được đánh dấu cần quét lại; màn Kế hoạch không kẹt ở trạng thái đang áp dụng và hiện lỗi.
- **ac-5**: Bấm "Bắt đầu quét" hai lần liên tiếp chỉ bắt đầu một lần quét, lần bấm thứ hai không làm nút bật lại hay hiện lỗi giả khi lần quét đầu vẫn đang chạy.
- **ac-6**: Rời màn Phân loại, Đổi tên, Nghi trùng rồi quay lại giữ nguyên bộ lọc, ô tìm, lựa chọn và quy tắc đang soạn; các màn đó được làm mới (dựng lại) sau khi quét xong, áp dụng hoặc hoàn tác; rời màn Kế hoạch giữa lúc đang áp dụng không làm mất kết quả, nút Hoàn tác và nút Hủy lô; màn Kế hoạch ẩn không gọi xem trước.
- **ac-7**: Không hồi quy: toàn bộ test giao diện và build TypeScript sạch.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Bảo đảm ranh giới kiến trúc và tính toàn vẹn của mã nguồn.
- Giữ vững các invariant hiện tại, tuân thủ TDD và phòng ngừa hồi quy (regression).
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/ của dự án, và không để lọt rò rỉ bảo mật.

## Giả định
- Test mới nằm trong `ui/tests/flow.test.tsx` (tên chứa `flow` để check chọn đúng).
- Worktree sạch trước khi bắt đầu; không có thay đổi của người dùng cần giữ ngoài các đường dẫn của task.
