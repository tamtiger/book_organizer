# PRD: Sửa giao diện: khóa sau apply lỗi, giữ trạng thái màn, nút Hoàn tác, test ổn định

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Sửa giao diện: khóa sau apply lỗi, giữ trạng thái màn, nút Hoàn tác, test ổn định

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**:
  - Sửa giao diện: khóa sau apply lỗi, giữ trạng thái màn, nút Hoàn tác, test ổn định
- **Out-of-Scope (Non-Goals)**:
  - (Chưa có non-goals bổ sung)

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: R4: khi `apply` bị từ chối trước khi chạy (mã lỗi `scan_running`, `busy` hoặc `bad_*`), giao diện KHÔNG khóa danh sách, KHÔNG đặt `needsRescan` và giữ nguyên các dấu chọn thủ công; chỉ khóa và buộc quét lại khi lỗi có thể đã làm đổi file. Test dùng `makeApi` trả `scan_running` ở `apply` rồi khẳng định ô tích vẫn bấm được và lựa chọn còn nguyên.
- **ac-2**: R5: `dataVersion`/`planVersion` không còn remount màn đang chạy hoặc đang có kết quả: màn ẩn được đánh dấu cần tải lại và chỉ tải khi mở; không tăng `planVersion` khi màn Kế hoạch đang có `result`; màn chưa mở hoặc đang ẩn không gọi `similar_groups`. Test: lưu Cài đặt giữa lúc đang áp dụng ở Phân loại hoặc Đổi tên không làm mất kết quả, nút Hoàn tác và nút Hủy; watcher quét xong khi màn Kế hoạch có kết quả không xóa bảng kết quả.
- **ac-3**: R7: nút Hoàn tác trong kết quả áp dụng (PlanScreen, MovePanel và màn tương tự như Đổi tên) bị ẩn khi `done = 0` (lô `nothing_done`); vẫn hiện khi có file xong.
- **ac-4**: R6 (giao diện): Cài đặt liệt kê thư mục gốc (`listRoots`) kèm trạng thái offline; gốc offline có nút "Quên thư mục này" mở Modal xác nhận (nói rõ chỉ xóa dữ liệu trong ứng dụng, không xóa file trên đĩa), xác nhận thì gọi `forgetRoot` rồi tải lại danh sách và nhóm trùng; gốc online không có nút; lỗi `root_online` hiện cạnh điều khiển. Chuỗi nằm trong `strings.ts`.
- **ac-5**: R12 (giao diện): test `unsubscribes the system listener on unmount` dùng `waitFor` nên không còn phụ thuộc thời điểm `useEffect`; chạy lặp 5 lần liên tiếp đều xanh.
- **ac-6**: Không hồi quy: toàn bộ test giao diện, build Vite và test hợp đồng đều xanh.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Bảo đảm ranh giới kiến trúc và tính toàn vẹn của mã nguồn.
- Giữ vững các invariant hiện tại, tuân thủ TDD và phòng ngừa hồi quy (regression).
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/ của dự án, và không để lọt rò rỉ bảo mật.

## Giả định
- `listRoots` và `forgetRoot` đã có trong `api.ts`/`mockApi.ts` từ member core; test fakes đã được cập nhật ở đó.
- Worktree sạch trước khi bắt đầu; không có thay đổi của người dùng cần giữ ngoài các đường dẫn của task.
