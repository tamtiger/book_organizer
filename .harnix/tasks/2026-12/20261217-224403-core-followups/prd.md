# PRD: Sửa các lỗi còn lại trong core

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Sau epic `review-v1-fixes` còn các vấn đề trong `crates/core`: hasher cập nhật O(n²) (R21), recover sau sập ghi `both_exist` không undo được (R22), digest xem trước đổi tên mất khi khởi động lại (R23), thư mục lỗi làm cả root không dọn dòng cũ (F2), hủy undo/lô gán trạng thái sai (F4, F5), `trim` không nhất quán (F6). Chi tiết ở `spec.md` của epic.

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**: R21, R22, R23, F2, F4, F5, F6 trong `crates/core`, mỗi mục có test hồi quy viết trước.
- **Out-of-Scope (Non-Goals)**: UI và `src-tauri` (task `shell-followups`), R24, pCloud, đóng gói.

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1** R21 · **ac-2** R22 · **ac-3** R23 · **ac-4** F2 · **ac-5** F4 và F5 · **ac-6** F6.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Test-first; đổi schema chỉ qua migration giữ dữ liệu cũ (kể cả trạng thái lô cũ như `interrupted`, `partially_undone`).
- Không xóa file khi không chắc; không ghi đè; không xóa vĩnh viễn.
- Trạng thái lô mới (`cancelled`) là chuỗi mới ở DTO: UI cũ phải không vỡ (xử lý hiển thị ở task `shell-followups`).

## 5. Assumptions & Premortem
- R21, R22, R23, F2, F4, F5, F6: validated bằng review và tài liệu `docs/08` (R21 có số đo 9,4 giây), chưa tái hiện lại ở task này; nếu RED không tái hiện được thì giữ test bất biến và ghi rõ.
- Premortem: đổi khoá UPDATE làm hash ghi nhầm dòng, hoặc đổi trạng thái lô làm hỏng undo dữ liệu cũ. Check bắt: test hash y hệt, test đọc lô cũ, `chk-core` và `check-suite`.
