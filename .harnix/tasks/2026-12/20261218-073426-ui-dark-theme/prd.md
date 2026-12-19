# PRD: Dark theme mặc định với công tắc Tối, Sáng, Theo hệ thống

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Thêm dark theme mặc định bằng biến CSS, công tắc Tối, Sáng, Theo hệ thống trong Cài đặt, không nháy sáng khi khởi động, test và ảnh chụp cả hai theme theo spec.md của epic.

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**:
  - Dark theme mặc định với công tắc Tối, Sáng, Theo hệ thống
- **Out-of-Scope (Non-Goals)**:
  - (Chưa có non-goals bổ sung)

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: Dark là mặc định và không nháy sáng: `ui/index.html` có script nội tuyến chạy trước khi React dựng, đọc lựa chọn từ `localStorage` (khóa `bo-theme`: `dark`, `light`, `system`; mặc định `dark` khi chưa có hoặc giá trị lạ) và đặt `data-theme` lẫn `color-scheme` trên `<html>`; `ui/src/theme.ts` có hàm thuần `resolveTheme(pref, prefersDark)` dùng cùng quy tắc và `applyTheme`; `main.tsx` gọi `applyTheme` trước `bootApp`.
- **ac-2**: Cài đặt có công tắc Tối, Sáng, Theo hệ thống (mặc định Tối): đổi có hiệu lực ngay, được lưu vào `localStorage` và khôi phục khi mở lại; "Theo hệ thống" theo `prefers-color-scheme` và tự cập nhật khi hệ thống đổi (sự kiện `change` của `matchMedia`); chuỗi nằm trong `strings.ts`.
- **ac-3**: Toàn bộ màu đi qua biến CSS: `styles.css` định nghĩa token cho nền, chữ, chữ phụ, viền, nút, nút chính, focus ring, lỗi, cảnh báo, thành công, huy hiệu, modal và lớp phủ ở khối `:root[data-theme="dark"]` và `:root[data-theme="light"]`; ngoài hai khối token không còn màu hard-code (hex, rgb, rgba) trong `styles.css` và không có màu nội tuyến trong `.tsx`; `color-scheme` được đặt đúng nên ô nhập, select, thanh cuộn gốc cũng theo theme.
- **ac-4**: Tương phản WCAG AA ở cả hai theme: test tính tỉ lệ tương phản từ giá trị token và khẳng định tối thiểu 4,5:1 cho các cặp chữ trên nền (chữ thường, chữ phụ, chữ nút chính, lỗi, cảnh báo, thành công, huy hiệu, liên kết/focus ring tối thiểu 3:1 so với nền).
- **ac-5**: Không hồi quy: toàn bộ test giao diện và build TypeScript sạch; giao diện Sáng giữ diện mạo gần như hiện tại.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Bảo đảm ranh giới kiến trúc và tính toàn vẹn của mã nguồn.
- Giữ vững các invariant hiện tại, tuân thủ TDD và phòng ngừa hồi quy (regression).
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/ của dự án, và không để lọt rò rỉ bảo mật.

## Giả định
- Test mới nằm trong `ui/tests/theme.test.tsx` (tên chứa `theme`).
- Worktree sạch trước khi bắt đầu; không có thay đổi của người dùng cần giữ ngoài các đường dẫn của task.
