# PRD: Sửa an toàn dữ liệu trong core

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Review v1 (xem `spec.md` của epic) tìm thấy các lỗi có thể làm mất dữ liệu người dùng trong `crates/core`: quét một phần xóa catalog (B1), undo khôi phục nhầm mục Thùng rác (M1), move liên ổ để lại bản sao không theo dõi (M2), rename áp dụng khác bản xem trước (M7), cùng các lỗi nhỏ m1, m2, m7, m13.

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**: B1, M1, M2, M7, m1, m2, m7, m13 trong `crates/core`; mỗi lỗi có test hồi quy viết trước.
- **Out-of-Scope (Non-Goals)**:
  - Hiệu năng, giao diện, Tauri, refactor cấu trúc (các member khác của epic).
  - Thay đổi cách Windows hiển thị hộp thoại xóa vĩnh viễn (M3 của review, chưa tái hiện).

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: quét lỗi một phần không xóa dòng của root đó; quét sạch vẫn dọn dòng đã biến mất.
- **ac-2**: undo/recover khôi phục đúng mục Thùng rác của chính thao tác; đường dẫn dài đi qua long-path.
- **ac-3**: move liên ổ không recycle được nguồn thì op theo dõi được và undo được.
- **ac-4**: apply rename gắn với bản xem trước, báo lệch khi dữ liệu đổi.
- **ac-5**: lỗi SQLite không bị nuốt; đích move được kiểm tra; export dọn file tạm.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Test-first: mỗi lỗi có test fail trước. Lỗi [U] không tái hiện được thì ghi lại và không sửa mù.
- Đổi schema nhật ký/DB chỉ qua migration có giữ dữ liệu cũ; không đổi hợp đồng công khai (lệnh Tauri, DTO) nếu chưa cần, nếu đổi phải tương thích ngược.
- Không xóa vĩnh viễn; không ghi đè file đích.
- Tuân thủ AGENTS.md và `.harnix/spec/guides/`.

## 5. Assumptions & Premortem
- B1: validated (đọc `scanner.rs:289-296,412-420` trong phiên review).
- M1, M2, M7, m1, m2, m7, m13: assumed (ứng viên từ review, chưa tái hiện). Nếu bước RED không tái hiện được, ghi rõ trong evidence và giữ test như một bất biến an toàn.
- Premortem: rủi ro lớn nhất là sửa M1/M2 làm đổi định dạng nhật ký, hỏng undo dữ liệu cũ. Check bắt lỗi này: `chk-recycle`, `chk-mover` và `check-suite` phải giữ test undo hiện có xanh; mọi thay đổi schema đi kèm migration có test.
