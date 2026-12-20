# Epic: Mở rộng quy tắc chọn bản giữ và giải thích ưu tiên

Mở rộng quy tắc chọn bản giữ và giải thích ưu tiên

- **Cập nhật:** 2026-12-20 10:41:12 +07:00

## Next task

- `20261220-105427-optimize-duplicate-groups-display` — Tối ưu hiển thị danh sách nhóm trùng (`planning`)

## Members (5 tasks)

| # | Task ID | Title | Mode | Status |
|---|---------|-------|------|--------|
| 1 | `20261220-104113-keep-config-folders-scan` | Cấu hình thư mục chưa phân loại và ưu tiên bản scan | `full` | `completed` |
| 2 | `20261220-104114-keep-preferred-folder-names` | Ưu tiên thư mục theo tên trong danh sách ưu tiên | `full` | `completed` |
| 3 | `20261220-104115-group-keep-reason-breakdown` | Hiển thị lý do và điểm ưu tiên từng bản trong nhóm trùng | `full` | `completed` |
| 4 | `20261220-104429-skip-project-folder-files` | Bỏ qua file nằm trong thư mục dự án khi quét | `full` | `completed` |
| 5 | `20261220-105427-optimize-duplicate-groups-display` | Tối ưu hiển thị danh sách nhóm trùng | `full` | `planning` |

## Task Overview & Scope

### 1. `20261220-104113-keep-config-folders-scan` — Cấu hình thư mục chưa phân loại và ưu tiên bản scan

- **Trạng thái:** `completed`
- **Mục tiêu:** Thêm cấu hình trong Cài đặt cho danh sách thư mục chưa phân loại và chiều ưu tiên bản scan; backend KeepRules áp dụng các cấu hình này khi xếp hạng bản giữ, giữ tương thích settings cũ và hợp đồng DTO Rust/TypeScript.
- **Tiêu chí nghiệm thu:** 3 tiêu chí

### 2. `20261220-104114-keep-preferred-folder-names` — Ưu tiên thư mục theo tên trong danh sách ưu tiên

- **Trạng thái:** `completed`
- **Mục tiêu:** Mở rộng thư mục ưu tiên để khớp cả theo tên thư mục thành phần (ví dụ Selfhelp) ngoài khớp đường dẫn đầy đủ; cập nhật trợ giúp Cài đặt, tài liệu và test.
- **Tiêu chí nghiệm thu:** 2 tiêu chí

### 3. `20261220-104115-group-keep-reason-breakdown` — Hiển thị lý do và điểm ưu tiên từng bản trong nhóm trùng

- **Trạng thái:** `completed`
- **Mục tiêu:** Backend trả về lý do/điểm ưu tiên cho từng bản trong nhóm trùng; màn Nhóm trùng hiển thị badge/lý do ngắn, dễ hiểu, có trợ năng ở cả hai theme và kích thước 900x600.
- **Tiêu chí nghiệm thu:** 3 tiêu chí

### 4. `20261220-104429-skip-project-folder-files` — Bỏ qua file nằm trong thư mục dự án khi quét

- **Trạng thái:** `completed`
- **Mục tiêu:** Tự nhận diện và bỏ qua các file nằm trong thư mục dự án lập trình (như MyProject, dual-read, MyRealEstateProject) và thư mục build/upload của dự án khi quét, để chúng không vào nhóm trùng hay ảnh hưởng việc chọn bản giữ.
- **Tiêu chí nghiệm thu:** 3 tiêu chí

### 5. `20261220-105427-optimize-duplicate-groups-display` — Tối ưu hiển thị danh sách nhóm trùng

- **Trạng thái:** `planning`
- **Mục tiêu:** Tối ưu màn Nhóm trùng cho danh sách lớn (hàng trăm file/nhiều nhóm): phân trang hoặc tải theo lô, tìm kiếm/lọc nhanh, rút gọn đường dẫn dài, thẻ nhóm gọn có thu gọn/mở rộng và tóm tắt rõ ràng, giữ nguyên mọi hành vi chọn giữ/bỏ và lập kế hoạch.
- **Tiêu chí nghiệm thu:** 3 tiêu chí
