# Epic: Sửa toàn bộ lỗi từ review v1 và refactor

Sửa toàn bộ lỗi từ review v1 và refactor

- **Cập nhật:** 2026-12-17 20:54:49 +07:00

## Next task

- `20261217-205454-refactor-docs` — Refactor cấu trúc và cập nhật tài liệu (`planning`)

## Members (5 tasks)

| # | Task ID | Title | Mode | Status |
|---|---------|-------|------|--------|
| 1 | `20261217-205450-core-data-safety` | Sửa an toàn dữ liệu trong core | `full` | `completed` |
| 2 | `20261217-205451-tauri-runtime` | Sửa runtime Tauri và tiến trình quét | `full` | `completed` |
| 3 | `20261217-205452-core-perf` | Tối ưu hiệu năng kho lớn | `full` | `completed` |
| 4 | `20261217-205453-ui-fixes` | Sửa giao diện và test UI | `full` | `completed` |
| 5 | `20261217-205454-refactor-docs` | Refactor cấu trúc và cập nhật tài liệu | `full` | `planning` |

## Task Overview & Scope

### 1. `20261217-205450-core-data-safety` — Sửa an toàn dữ liệu trong core

- **Trạng thái:** `completed`
- **Mục tiêu:** Sửa B1, M1, M2, M7, m1, m2, m7, m13 trong crates/core, mỗi lỗi có test hồi quy; không mất dữ liệu phân loại khi quét lỗi một phần.
- **Tiêu chí nghiệm thu:** 5 tiêu chí

### 2. `20261217-205451-tauri-runtime` — Sửa runtime Tauri và tiến trình quét

- **Trạng thái:** `completed`
- **Mục tiêu:** Sửa M3, m3, m4, m5 và gộp code lặp ở src-tauri: sự kiện quét đúng thứ tự, không treo UI, có thể hủy, tiến trình có throttle.
- **Tiêu chí nghiệm thu:** 4 tiêu chí

### 3. `20261217-205452-core-perf` — Tối ưu hiệu năng kho lớn

- **Trạng thái:** `completed`
- **Mục tiêu:** Sửa M4, M5, m6 với số đo trước/sau bằng tests/perf.rs, không đổi kết quả phân loại.
- **Tiêu chí nghiệm thu:** 3 tiêu chí

### 4. `20261217-205453-ui-fixes` — Sửa giao diện và test UI

- **Trạng thái:** `completed`
- **Mục tiêu:** Sửa B2, M6, M8, m8-m12 ở ui/ và tools/, thêm test hồi quy và kiểm tra hợp đồng types.ts với DTO Rust.
- **Tiêu chí nghiệm thu:** 6 tiêu chí

### 5. `20261217-205454-refactor-docs` — Refactor cấu trúc và cập nhật tài liệu

- **Trạng thái:** `planning`
- **Mục tiêu:** Refactor không đổi hành vi (tách module, thu hẹp pub, lưu trữ spike s1) và cập nhật README cùng docs/01..11 khớp code.
- **Tiêu chí nghiệm thu:** 1 tiêu chí

## Supporting Artifacts

- [`spec.md`](./spec.md) — Đặc tả thiết kế miền & hợp đồng kiến trúc.
