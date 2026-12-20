# PRD: Thêm nút mở file và mở thư mục trong nhóm trùng

## 1. Context & Problem Statement
Màn Nhóm trùng chỉ có checkbox, nút Giữ bản này và thông tin lý do; người dùng muốn mở thử file bằng ứng dụng mặc định hoặc mở thư mục chứa file trong Explorer để kiểm tra trước khi quyết định xóa, đặc biệt khi hai bản có tên khác nhau (ví dụ `Tap 53` và `Tap 59`) lại được nhóm trùng theo nội dung.

## 2. Scope & Boundaries
- **In-Scope**:
  - API backend: thêm `open_file(path)` ở `Core`, dùng `reveal_target` để xác nhận file đã quét, còn tồn tại và không chứa dấu `"`, rồi mở bằng `ShellExecuteW` trực tiếp (không qua shell); thêm lệnh Tauri `open_file` và đăng ký handler.
  - UI: thêm `openFile(path)` vào `Api`/Tauri/mock/fake; thêm nút **Mở file** và **Mở thư mục** trên từng bản trong `GroupsScreen`; lỗi gọi API đi qua `onError` (banner lỗi chung).
  - Test Rust cho `open_file_with` (file hợp lệ, path lạ, file đã mất, path chứa dấu nháy) và test UI cho việc bấm nút gọi đúng path.
- **Out-of-Scope (Non-Goals)**:
  - Không thay đổi logic nhóm trùng/keep; không thay đổi hành vi `reveal` hiện có.
  - Không mở folder/file ngoài chỉ mục đã quét.
  - Không thêm dependency UI.

## 3. Anchored Acceptance Criteria
- **ac-1**: Mỗi bản trong nhóm trùng có nút Mở file (mở bằng ứng dụng mặc định Windows) và nút Mở thư mục (mở Explorer chọn file); thao tác gọi đúng đường dẫn của bản đó, lỗi hiển thị qua banner lỗi chung, không ảnh hưởng checkbox/chọn bản giữ hay nút áp dụng trang.
- **ac-2**: Backend Tauri có lệnh open_file chỉ mở file đã có trong chỉ mục và còn tồn tại (qua kiểm tra reveal_target), dùng ShellExecuteW trực tiếp không qua shell; UI Api có openFile, mock/fake cập nhật; có test Rust cho trường hợp hợp lệ, không có trong chỉ mục, file đã mất và chặn dấu nháy.
- **ac-3**: Toàn bộ test Rust, test giao diện, build TypeScript/Vite và ảnh chụp 1280x800/900x600 cả hai theme đều pass, không tràn ngang và giữ trợ năng.

## 4. Architectural & Safety Constraints
- Chỉ mở file sau khi `reveal_target` xác nhận có trong bảng `files`, tồn tại trên đĩa và path không chứa `"`.
- Không dùng `cmd /c start` hay shell; dùng `ShellExecuteW` với tham số mở file, path chuyển sang UTF-16 có kết thúc null; trả `open_failed` khi ShellExecuteW thất bại.
- Kiểm thử dùng `open_file_with` injectable để không mở tiến trình thật trong test.
- Nút mới phải có accessible name rõ ràng (`Mở file: <path>`, `Mở thư mục: <path>`), không đổi tên checkbox/nút hiện có.

## 5. Assumptions & Risks
- Giả định Windows có liên kết ứng dụng cho đuôi file (PDF/MOBI/EPUB); nếu không, `ShellExecuteW` trả lỗi và UI hiện banner `open_failed`.
- Việc nhóm `Tap 53` và `Tap 59` là do hai file có nội dung byte giống hệt nhau (BLAKE3 đầy đủ trùng); nút mở file giúp người dùng kiểm tra nội dung thực tế trước khi xóa.
