# Epic: Sửa lỗi và cải tiến sau khi dùng thử thực tế, thêm dark theme mặc định

Sửa lỗi và cải tiến sau khi dùng thử thực tế, thêm dark theme mặc định

- **Cập nhật:** 2026-12-18 07:34:21 +07:00

## Next task

- `20261218-073423-core-apply-hardening` — Cứng hóa áp dụng: kiểm bản giữ bằng băm, đổi tên NFC, chủ đề trùng, trạng thái lô, tên dài (`planning`)

## Members (5 tasks)

| # | Task ID | Title | Mode | Status |
|---|---------|-------|------|--------|
| 1 | `20261218-073422-core-scan-hardening` | Cứng hóa quét: lọc đuôi file, gộp thư mục gốc chồng nhau, thư mục offline, tốc độ quét | `full` | `completed` |
| 2 | `20261218-073423-core-apply-hardening` | Cứng hóa áp dụng: kiểm bản giữ bằng băm, đổi tên NFC, chủ đề trùng, trạng thái lô, tên dài | `full` | `planning` |
| 3 | `20261218-073424-ui-flow-fixes` | Luồng nhóm trùng và kế hoạch trên giao diện: đổi bản giữ, tải lại sau áp dụng, giữ lựa chọn | `full` | `planning` |
| 4 | `20261218-073425-ui-polish-a11y` | Hoàn thiện giao diện: bố cục hẹp, lỗi theo màn, focus và trợ năng, tóm tắt quét, cài đặt | `full` | `planning` |
| 5 | `20261218-073426-ui-dark-theme` | Dark theme mặc định với công tắc Tối, Sáng, Theo hệ thống | `full` | `planning` |

## Task Overview & Scope

### 1. `20261218-073422-core-scan-hardening` — Cứng hóa quét: lọc đuôi file, gộp thư mục gốc chồng nhau, thư mục offline, tốc độ quét

- **Trạng thái:** `completed`
- **Mục tiêu:** Sửa L10, L2, L1, L9, B5 trong lõi quét theo spec.md của epic: lọc đuôi file, gộp thư mục gốc chồng nhau, quét nhanh khi nhiều file cùng dung lượng, thư mục gốc offline không chặn cả lần quét, file lỗi quét xem được.
- **Tiêu chí nghiệm thu:** 7 tiêu chí

### 2. `20261218-073423-core-apply-hardening` — Cứng hóa áp dụng: kiểm bản giữ bằng băm, đổi tên NFC, chủ đề trùng, trạng thái lô, tên dài

- **Trạng thái:** `planning`
- **Mục tiêu:** Sửa L3, L4, L5, L6, L7, L8, L11, L12 trong lõi áp dụng theo spec.md của epic: xác minh bản giữ bằng băm, tên trùng sau NFC, chủ đề trùng, trạng thái lô chính xác, đổi tên đường dẫn dài, chặn thư mục hệ thống.
- **Tiêu chí nghiệm thu:** 1 tiêu chí

### 3. `20261218-073424-ui-flow-fixes` — Luồng nhóm trùng và kế hoạch trên giao diện: đổi bản giữ, tải lại sau áp dụng, giữ lựa chọn

- **Trạng thái:** `planning`
- **Mục tiêu:** Sửa U01, U02, U03, U11, U17, U25, U26 trên giao diện theo spec.md của epic: lọc Nghi trùng, đổi bản giữ, tải lại sau áp dụng, giữ lựa chọn và trạng thái khi đổi màn.
- **Tiêu chí nghiệm thu:** 1 tiêu chí

### 4. `20261218-073425-ui-polish-a11y` — Hoàn thiện giao diện: bố cục hẹp, lỗi theo màn, focus và trợ năng, tóm tắt quét, cài đặt

- **Trạng thái:** `planning`
- **Mục tiêu:** Hoàn thiện giao diện theo spec.md của epic: bố cục hẹp, lỗi theo màn, focus và trợ năng, tóm tắt quét, ô lọc đuôi file, nhãn trạng thái lô mới, các lỗi UX nhỏ.
- **Tiêu chí nghiệm thu:** 1 tiêu chí

### 5. `20261218-073426-ui-dark-theme` — Dark theme mặc định với công tắc Tối, Sáng, Theo hệ thống

- **Trạng thái:** `planning`
- **Mục tiêu:** Thêm dark theme mặc định bằng biến CSS, công tắc Tối, Sáng, Theo hệ thống trong Cài đặt, không nháy sáng khi khởi động, test và ảnh chụp cả hai theme theo spec.md của epic.
- **Tiêu chí nghiệm thu:** 1 tiêu chí

## Supporting Artifacts

- [`spec.md`](./spec.md) — Đặc tả thiết kế miền & hợp đồng kiến trúc.
