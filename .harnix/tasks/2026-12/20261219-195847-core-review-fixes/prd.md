# PRD: Sửa lõi: giữ dữ liệu khi lọc đuôi, gộp gốc, so khớp Unicode, gốc offline

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Sửa lõi: giữ dữ liệu khi lọc đuôi, gộp gốc, so khớp Unicode, gốc offline

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**:
  - Sửa lõi: giữ dữ liệu khi lọc đuôi, gộp gốc, so khớp Unicode, gốc offline
- **Out-of-Scope (Non-Goals)**:
  - (Chưa có non-goals bổ sung)

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: R1: quét lại với bộ lọc đuôi hẹp hơn KHÔNG xóa dòng `files` có `assignments`, `book_meta` hoặc ghi chú: dòng đó được giữ và đánh `status = 'filtered'`, loại khỏi nhóm trùng, nghi trùng, kế hoạch, xem trước, thống kê thu hồi và `scan_errors`. Bật lại đuôi rồi quét lại đưa dòng về `ok` với chủ đề, ghi chú còn nguyên. Dòng ngoài bộ lọc không có dữ liệu người dùng vẫn bị dọn như cũ; DB cũ đã quét mọi đuôi (txt, docx có chủ đề) nâng cấp không mất dữ liệu. File trên đĩa không bị đụng tới.
- **ac-2**: R2: `absorb_old_roots` không xóa dòng của gốc cũ khi một thư mục con của nó đọc lỗi trong lần quét gốc cha: dòng không ghép được hoặc nằm dưới thư mục `protected` được giữ nguyên cùng `assignments`/`book_meta`; chỉ dòng đã ghép được mới chuyển dữ liệu rồi xóa. Có test tái hiện: gốc cũ có chủ đề, quét gốc cha với thư mục con đọc lỗi.
- **ac-3**: R3: đường dẫn gốc so khớp bằng MỘT quy tắc gập hoa thường Unicode duy nhất ở `upsert_root`, `mark_offline` và ghép trong `absorb_old_roots` (không còn `COLLATE NOCASE` chỉ ASCII lệch với `to_lowercase`): gõ lại `d:\đại học` cho gốc đã lưu `D:\Đại học` không tạo dòng gốc thứ hai, không mất `assignments`, `mark_offline` tìm đúng dòng. Có test với tiếng Việt có chữ Đ.
- **ac-4**: R6: `watch_tick` truyền cả gốc offline cho dịch vụ để `roots.online` được cập nhật ở lần quét của watcher; có `Service::forget_root(root_id)` và lệnh Tauri `forget_root` chỉ xóa dòng DB của gốc đang offline (từ chối gốc online bằng mã lỗi, không đụng file trên đĩa); sau khi quên, nhóm trùng không còn bản ma của gốc đó; `types.ts`, `api.ts`, `mockApi.ts` đồng bộ và test hợp đồng xanh.
- **ac-5**: R8: `dest_system_dir` áp dụng cho cả `preview_move_to`/`apply_move_to` (đích chính xác); nhận diện tên ngắn 8.3, đuôi dấu chấm và chia sẻ quản trị (`\\localhost\c$\Windows`); test không phụ thuộc môi trường máy (tiêm danh sách thư mục hệ thống hoặc đặt biến môi trường trong test, dùng thư mục tạm riêng).
- **ac-6**: R9: hoàn tác lô `interrupted`/`cancelled` cho trạng thái cuối nhất quán: lô di chuyển và lô xóa không còn op `done` thành `nothing_done` (không còn `interrupted` hay `undone` sai nghĩa); không mất khả năng hoàn tác lần hai khi còn op `done`.
- **ac-7**: R10: việc băm bản giữ trong `has_surviving_copy` kiểm `ctl` nên Hủy có hiệu lực giữa chừng (dừng, không xóa gì thêm); kiểm bản bị xóa vẫn bằng size và mtime là rủi ro đã biết, ghi trong quyết định.
- **ac-8**: R11: `Service::scan_errors` chỉ trả lỗi của gốc còn quét và của lần quét cuối cùng; số lỗi trong `ScanResultDto` khớp danh sách (lỗi băm được liệt kê hoặc đếm riêng rõ ràng) nên không còn "N lỗi" mà danh sách rỗng.
- **ac-9**: R12 (lõi): test `scanning_many_same_size_files_is_not_quadratic` không còn phụ thuộc so sánh thời gian đồng hồ (kiểm số thao tác hoặc ngưỡng rất rộng trên quy mô nhỏ hơn); `bo-cli` quét dùng cùng bộ lọc đuôi mặc định như GUI hoặc có cờ rõ ràng để tắt.
- **ac-10**: R13: `twin()` (`mover/plan.rs`) hoạt động cho đích ở gốc ổ đĩa (`D:\`): khóa dựng đúng, phát hiện bản sinh đôi NFC; có test.
- **ac-11**: Không hồi quy: test Rust toàn workspace, clippy, rustfmt, kiểm tra tài liệu và test hợp đồng giao diện đều sạch.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Bảo đảm ranh giới kiến trúc và tính toàn vẹn của mã nguồn.
- Giữ vững các invariant hiện tại, tuân thủ TDD và phòng ngừa hồi quy (regression).
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/ của dự án, và không để lọt rò rỉ bảo mật.

## Giả định
- `files.status` là TEXT tự do nên thêm giá trị `filtered` không cần migration; mọi truy vấn đọc `status` phải được rà.
- Worktree sạch trước khi bắt đầu; không có thay đổi của người dùng cần giữ ngoài các đường dẫn của task.
