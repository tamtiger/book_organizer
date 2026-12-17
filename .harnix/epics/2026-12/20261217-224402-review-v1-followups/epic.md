# Epic: Sửa các vấn đề còn lại sau review epic v1

Sửa các vấn đề còn lại sau review epic v1

- **Cập nhật:** 2026-12-17 22:44:02 +07:00

## Next task

- `20261217-224404-shell-followups` — Sửa sự kiện quét và lựa chọn giao diện (`planning`)

## Members (3 tasks)

| # | Task ID | Title | Mode | Status |
|---|---------|-------|------|--------|
| 1 | `20261217-224403-core-followups` | Sửa các lỗi còn lại trong core | `full` | `completed` |
| 2 | `20261217-224404-shell-followups` | Sửa sự kiện quét và lựa chọn giao diện | `full` | `planning` |
| 3 | `20261217-230350-build-cleanup` | Giảm rác build và thêm công cụ dọn target | `lite` | `completed` |

## Task Overview & Scope

### 1. `20261217-224403-core-followups` — Sửa các lỗi còn lại trong core

- **Trạng thái:** `completed`
- **Mục tiêu:** Sửa R21 (hasher O(n²)), R22 (both_exist), R23 (digest đổi tên bền), F2, F4, F5, F6 trong crates/core, mỗi mục có test hồi quy.
- **Tiêu chí nghiệm thu:** 6 tiêu chí

### 2. `20261217-224404-shell-followups` — Sửa sự kiện quét và lựa chọn giao diện

- **Trạng thái:** `planning`
- **Mục tiêu:** Sửa F3 (khe hở sự kiện quét), F7 (mergeSelection) và dịch trạng thái lô mới ở UI, mỗi mục có test hồi quy.
- **Tiêu chí nghiệm thu:** 1 tiêu chí

### 3. `20261217-230350-build-cleanup` — Giảm rác build và thêm công cụ dọn target

- **Trạng thái:** `completed`
- **Mục tiêu:** Giảm dung lượng target/ (debuginfo của crate nội bộ, bản test cũ chất đống) và có công cụ dọn an toàn, đã đo trước/sau.
- **Tiêu chí nghiệm thu:** 3 tiêu chí

## Supporting Artifacts

- [`spec.md`](./spec.md) — Đặc tả thiết kế miền & hợp đồng kiến trúc.
