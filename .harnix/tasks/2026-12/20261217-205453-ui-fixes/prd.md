# PRD: Sửa giao diện và test UI

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Review v1 tìm thấy lỗi ở `ui/` và `tools/`: watcher đặt lại lựa chọn xóa của người dùng (B2), kế hoạch move cũ vẫn áp dụng (M6), hàng ẩn vẫn được đổi tên (M8), nhiều lỗi trạng thái/bất đồng bộ (m8), mock lệch backend (m9), thiếu accessibility và chuỗi hard-code (m10), test dễ flaky và smoke test dùng DB thật (m11, m12). Member `tauri-runtime` đã thêm lệnh `batch_cancel` nhưng UI chưa dùng.

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**: B2, M6, M8, m8-m12 trong `ui/src`, `ui/tests`, `tools/e2e`, `tools/fixtures`; nút Hủy lô nối `batch_cancel`; test hợp đồng types.ts ↔ DTO Rust.
- **Out-of-Scope (Non-Goals)**: thay đổi hành vi backend/DTO, đổi thiết kế giao diện, thêm màn hình mới.

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1** B2 · **ac-2** M6, M8 · **ac-3** m8 · **ac-4** nút Hủy lô · **ac-5** m9, m10 · **ac-6** m11, m12 và test hợp đồng.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Test-first (test fail rồi sửa); chuỗi hiển thị bằng tiếng Việt đặt trong `ui/src/strings.ts`.
- Không đổi chữ ký lệnh `invoke` hiện có; test hợp đồng đọc DTO Rust qua fixture do test Rust sinh ra hoặc phân tích tĩnh, không thêm dependency Rust/JS mới nếu không cần.
- Lỗi [U] không tái hiện được thì giữ test bất biến, không sửa mù.

## 5. Assumptions & Premortem
- B2, M6: validated (đọc `App.tsx:30-34`, `MovePanel.tsx:54`). Các mục m8-m12: assumed từ review.
- Premortem: sửa B2 làm nhóm mới không có lựa chọn mặc định, hoặc nút Hủy gọi lệnh khi không có lô chạy. Check bắt: test chọn lựa theo watcher/thủ công, test nút Hủy ẩn khi rảnh; `chk-ui`, `chk-build`.
