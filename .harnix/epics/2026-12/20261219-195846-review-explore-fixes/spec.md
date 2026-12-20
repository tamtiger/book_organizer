# Phạm vi epic: sửa toàn bộ 13 phát hiện của review epic explore-v1-improvements

Nguồn: `.harnix/tmp/epic-review.md` (review độc lập `a7a54cc..9c6b87e`, kết luận `ready-with-fixes`). Mã trong spec này là số thứ tự phát hiện (R1–R13) trong báo cáo đó.

Quy ước cho mọi member:
- Mỗi mục phải được đối chiếu lại với code trước khi `ready`. R2 và R3 reviewer chỉ kết luận bằng đọc mã: viết test tái hiện (RED) trước; nếu không tái hiện được thì ghi vào quyết định và giữ test bất biến, không sửa mù.
- Test trước (RED) cho mọi thay đổi hành vi.
- Cuối mỗi member: cập nhật `CHANGELOG.md` (mục "Chưa phát hành") trước khi commit và nhắc người dùng. Commit từng member CHỈ khi người dùng cho phép cho epic này.
- Member lõi dùng `cargo test` làm check-suite; member giao diện dùng `npm run test` (cwd `ui`).

## 1. core-review-fixes (crates/core, src-tauri)
- R1 (cao): bộ lọc đuôi file không được xóa dữ liệu người dùng. Dòng `files` nằm ngoài bộ lọc nhưng có `assignments`, `book_meta` hoặc ghi chú thì được GIỮ và đánh `status = 'filtered'` (loại khỏi nhóm trùng, nghi trùng, kế hoạch, thống kê), thay vì `DELETE` cascade. Bật lại định dạng rồi quét lại thì dòng trở về `ok` với chủ đề và ghi chú còn nguyên. Dòng ngoài bộ lọc không có dữ liệu người dùng vẫn bị dọn như cũ. Cảnh báo `scanNote` trong Cài đặt nói rõ hành vi.
- R2: `absorb_old_roots` không xóa dòng gốc cũ khi một thư mục con của nó đọc lỗi: kiểm từng dòng (đường dẫn nằm dưới bất kỳ thư mục `protected`), dòng không ghép được thì giữ nguyên. Test tái hiện: gốc cũ `D:\Lib\x` có chủ đề, quét `D:\Lib` với thư mục con đọc lỗi.
- R3: một quy tắc gập hoa thường duy nhất cho đường dẫn (so khớp trong Rust bằng Unicode, hoặc đăng ký collation Unicode cho kết nối) áp cho `upsert_root`, `mark_offline` và ghép trong `absorb_old_roots`. Test với tên tiếng Việt có chữ Đ (`D:\Đại học` và `d:\đại học`).
- R6: `watch_tick` truyền cả gốc offline để dịch vụ tự phân loại và cập nhật `roots.online`; thêm đường dọn gốc không còn tồn tại (`Service::forget_root` và lệnh Tauri `forget_root`, chỉ xóa dòng DB của gốc, không đụng file trên đĩa, có xác nhận ở UI do member 2 làm).
- R8: `dest_system_dir` áp dụng cả `preview_move_to`/`apply_move_to` (đích chính xác); chuẩn hóa tên 8.3, đuôi chấm, chia sẻ quản trị khi so khớp; test không phụ thuộc môi trường (tiêm danh sách thư mục hệ thống hoặc đặt biến môi trường trong test, dùng thư mục tạm riêng).
- R9: hoàn tác lô `interrupted`/`cancelled` cho trạng thái cuối nhất quán: lô di chuyển và lô xóa không còn op `done` thì thành `nothing_done` (không phải `interrupted` hay `undone`).
- R10: băm bản giữ kiểm `ctl` để nút Hủy phản hồi; bản bị xóa kiểm nội dung (băm) thay cho size và mtime khi có thể mà không làm chậm đáng kể (đo trước và sau); nếu quá tốn thì ghi lại là chấp nhận rủi ro đã biết.
- R11: `scan_errors` chỉ trả lỗi của lần quét cuối cùng và của gốc còn quét; số lỗi trong `ScanResultDto` khớp danh sách (lỗi băm cũng liệt kê được hoặc đếm riêng).
- R12 (phần lõi): `scanning_many_same_size_files_is_not_quadratic` thay so sánh thời gian bằng kiểm số thao tác hoặc giảm quy mô và nới ngưỡng, không còn phụ thuộc thời gian đồng hồ; `bo-cli` dùng cùng bộ lọc đuôi mặc định như GUI (hoặc có cờ rõ ràng).
- R13: `twin()` đúng cho đích ở gốc ổ đĩa (`D:\`), có test.

## 2. ui-review-fixes (ui/)
- R4: `apply` bị từ chối trước khi chạy (`scan_running`, `busy`, `bad_*`) không khóa danh sách và không buộc quét lại; chỉ khóa khi có thể đã đổi file. Test dùng `makeApi` trả `scan_running` ở `apply` (mock hiện không bao giờ trả).
- R5: `dataVersion` và `planVersion` không remount màn đang chạy hay màn có kết quả: màn ẩn được đánh dấu "bẩn" và chỉ tải lại khi mở; không tăng `planVersion` khi màn Kế hoạch đang có `result`; không gọi `similar_groups` cho màn không ai nhìn. Đang áp dụng ở Phân loại hoặc Đổi tên rồi lưu Cài đặt không làm mất kết quả, nút Hoàn tác, nút Hủy lô.
- R7: ẩn nút Hoàn tác khi kết quả có `done = 0` (PlanScreen, MovePanel và các màn tương tự).
- R6 (phần UI): trong Cài đặt hoặc nơi hiển thị gốc offline có nút "Quên thư mục này" (xác nhận bằng Modal, gọi `forget_root` của member 1); nhóm trùng không còn hiện bản ma của gốc đã quên.
- R12 (phần UI): test `unsubscribes the system listener on unmount` bọc bằng `waitFor`.
- Giao diện đọc trạng thái `filtered` (nếu DTO có lộ ra) và chuỗi cảnh báo mới ở `strings.ts`.

## Quyết định mặc định (người dùng có thể đổi trước khi duyệt)
- R1: giữ dòng và đánh `status = 'filtered'` thay vì xóa. Lý do: không mất dữ liệu người dùng, bật lại khôi phục được. Đánh đổi: DB giữ thêm dòng; mọi truy vấn nhóm, nghi trùng, kế hoạch, thống kê phải loại `filtered`.
- Thứ tự chạy: core-review-fixes rồi ui-review-fixes (UI cần lệnh `forget_root` và DTO từ lõi).
- 2 member vì khác check (cargo và npm) và khác thứ tự phụ thuộc.

## Ngoài phạm vi
- L6 (apply đồng thời) vẫn chưa tái hiện được.
- Các việc cần máy thật: R24 xóa vĩnh viễn trên Windows, pCloud, đóng gói NSIS trên máy sạch, xác nhận `theme-init.js` nạp được qua CSP trong bản build Tauri, hộp thoại `window.prompt/confirm` ở Phân loại và Đổi tên.
