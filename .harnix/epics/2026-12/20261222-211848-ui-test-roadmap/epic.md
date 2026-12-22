# Epic: Lộ trình sau test UI: an toàn, đúng dữ liệu, UI mới, refactor

Xử lý các phát hiện F1-F21 (trừ F11 đã loại) và phương án trong `.harnix/tmp/ui-test-report/report.md`.

- **Cập nhật:** 2026-12-22 21:18:48 +07:00

## Non-goals

- OCR, tra ISBN, AI cloud, tạm dừng quét.

## Next task

Không còn task nào chưa hoàn tất.

## Members (11 tasks)

| # | Task ID | Title | Mode | Status |
|---|---------|-------|------|--------|
| 1 | `20261222-211900-confirm-destructive-actions` | Hỏi xác nhận trước mọi thao tác xóa | `full` | `completed` |
| 2 | `20261222-211901-honest-classification` | Phân loại trung thực: gợi ý thay vì tự gán | `full` | `completed` |
| 3 | `20261222-211902-trustworthy-rename` | Đổi tên không chọn sẵn tên đáng ngờ | `full` | `completed` |
| 4 | `20261222-211903-restore-session` | Mở lại app vẫn còn thư mục và nhóm trùng | `full` | `completed` |
| 5 | `20261222-211904-ui-foundation` | Nền UI mới và bảng xem trước di chuyển | `full` | `completed` |
| 6 | `20261222-211905-classify-screen` | Màn Phân loại mới theo hướng A | `full` | `completed` |
| 7 | `20261222-211906-duplicates-screen` | Gộp màn Trùng lặp và giảm báo sai | `full` | `completed` |
| 8 | `20261222-211907-history-scan-settings` | Lịch sử, tiến độ quét và Cài đặt dễ hiểu | `full` | `completed` |
| 9 | `20261222-211908-core-refactor` | Tách module core và bớt lặp ở lớp lệnh | `full` | `completed` |
| 10 | `20261222-230013-review-fixes` | Sửa lỗi phát hiện khi review epic | `lite` | `completed` |
| 11 | `20261222-232311-residual-fixes` | Sửa các tồn đọng sau epic: lựa chọn, nghi trùng, từ khóa và tốc độ | `lite` | `completed` |

## Task Overview & Scope

### 1. `20261222-211900-confirm-destructive-actions` — Hỏi xác nhận trước mọi thao tác xóa

- **Trạng thái:** `completed`
- **Mục tiêu:** Xóa chủ đề, bỏ thư mục khỏi phân loại và xóa bộ quy tắc chỉ chạy sau khi người dùng đồng ý; đổi tên chủ đề dùng hộp thoại của app (phát hiện F1).
- **Tiêu chí nghiệm thu:** 5 tiêu chí

### 2. `20261222-211901-honest-classification` — Phân loại trung thực: gợi ý thay vì tự gán

- **Trạng thái:** `completed`
- **Mục tiêu:** Bộ chủ đề mẫu không còn tự coi gợi ý là lựa chọn của người dùng; độ tin cậy và độ chính xác phản ánh đúng nguồn gán (F2, F3, F9).
- **Tiêu chí nghiệm thu:** 6 tiêu chí

### 3. `20261222-211902-trustworthy-rename` — Đổi tên không chọn sẵn tên đáng ngờ

- **Trạng thái:** `completed`
- **Mục tiêu:** Tên mới lấy từ metadata rác được đánh dấu và không chọn sẵn; thông báo đếm file đúng (F4, F19).
- **Tiêu chí nghiệm thu:** 3 tiêu chí

### 4. `20261222-211903-restore-session` — Mở lại app vẫn còn thư mục và nhóm trùng

- **Trạng thái:** `completed`
- **Mục tiêu:** Danh sách thư mục đã quét và nhóm trùng được nạp lại từ cơ sở dữ liệu khi mở app (F12).
- **Tiêu chí nghiệm thu:** 3 tiêu chí

### 5. `20261222-211904-ui-foundation` — Nền UI mới và bảng xem trước di chuyển

- **Trạng thái:** `completed`
- **Mục tiêu:** Token thiết kế, thành phần dùng chung và bảng phân trang theo hướng mockup; bảng di chuyển đọc được và bỏ chọn được (F7, F8, F17, F21).
- **Tiêu chí nghiệm thu:** 6 tiêu chí

### 6. `20261222-211905-classify-screen` — Màn Phân loại mới theo hướng A

- **Trạng thái:** `completed`
- **Mục tiêu:** Màn Phân loại ba cột (cây chủ đề, bảng sách, chi tiết) với nút "Đúng" để nhận gợi ý từng cuốn; tách component lớn (F7, F14).
- **Tiêu chí nghiệm thu:** 5 tiêu chí

### 7. `20261222-211906-duplicates-screen` — Gộp màn Trùng lặp và giảm báo sai

- **Trạng thái:** `completed`
- **Mục tiêu:** Một màn Trùng lặp gồm giống hệt, nghi trùng và kế hoạch; nhận ra bộ nhiều tập, phân trang, khôi phục nhóm đã bỏ qua (F5, F6, F13, F15, F16).
- **Tiêu chí nghiệm thu:** 6 tiêu chí

### 8. `20261222-211907-history-scan-settings` — Lịch sử, tiến độ quét và Cài đặt dễ hiểu

- **Trạng thái:** `completed`
- **Mục tiêu:** Lịch sử ghi đúng loại lô và xem được file; quét có tiến độ và chặn đường dẫn sai; Cài đặt nhập được thư mục ưu tiên (F10, F18, F20).
- **Tiêu chí nghiệm thu:** 5 tiêu chí

### 9. `20261222-211908-core-refactor` — Tách module core và bớt lặp ở lớp lệnh

- **Trạng thái:** `completed`
- **Mục tiêu:** Tách `topics.rs` theo trách nhiệm và giảm chỗ `mockApi.ts` lệch app thật, không đổi hành vi; chạy lại toàn bộ bảng phủ.
- **Tiêu chí nghiệm thu:** 3 tiêu chí

### 10. `20261222-230013-review-fixes` — Sửa lỗi phát hiện khi review epic

- **Trạng thái:** `completed`
- **Mục tiêu:** Sửa các lỗi review toàn epic tìm ra, mỗi lỗi có test hồi quy.
- **Tiêu chí nghiệm thu:** 4 tiêu chí

### 11. `20261222-232311-residual-fixes` — Sửa các tồn đọng sau epic: lựa chọn, nghi trùng, từ khóa và tốc độ

- **Trạng thái:** `completed`
- **Mục tiêu:** Sửa bốn tồn đọng người dùng yêu cầu sau khi review epic.
- **Tiêu chí nghiệm thu:** 5 tiêu chí
