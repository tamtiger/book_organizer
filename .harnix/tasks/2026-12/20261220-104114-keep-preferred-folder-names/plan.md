# Implementation Plan: Ưu tiên thư mục theo tên trong danh sách ưu tiên

## Execution Slices

- [x] [check-keep] Slice 1: Viết test thất bại cho khớp tên thư mục (khác hoa thường, khớp trọn tên, không khớp tiền tố, ưu tiên đứng trên thư mục đã phân loại) rồi mở rộng `preferred_index` trong `crates/core/src/keep.rs`.
- [x] [check-settings-ui] Slice 2: Cập nhật nhãn/trợ giúp Cài đặt trong `ui/src/strings.ts` và `ui/src/screens/SettingsScreen.tsx`; thêm test UI xác nhận hướng dẫn hiển thị.
- [x] [check-docs] Slice 3: Cập nhật `docs/04-duplicate-detection.md` mô tả khớp đường dẫn hoặc tên thư mục.
- [x] [check-suite] Slice 4: Chạy toàn bộ test Rust workspace và xác nhận không hồi quy.

## Patterns to Mirror
- `crates/core/src/keep.rs` và `crates/core/tests/keep.rs`: hàm `preferred_index`, test hành vi xếp hạng.
- `ui/src/screens/SettingsScreen.tsx`, `ui/tests/settings.test.tsx`: mẫu hiển thị cấu hình ưu tiên và test UI.

## NOT Building
- Không thêm bộ lọc/weight mới cho preferredRoots; không thay đổi Settings DTO hay mock API.
- Không xử lý nhận diện thư mục dự án hay giải thích lý do từng bản (thuộc task khác).

## Guardrails & Invariants
- Đường dẫn ưu tiên đầy đủ vẫn khớp theo tiền tố như trước, kể cả đường dẫn có dấu `/` hoặc cuối `\`.
- Tên thư mục ưu tiên khớp chính xác một thành phần thư mục (không khớp tên file, không khớp một phần tên).
- Không làm thay đổi các test hiện có của `keep.rs`, `dedupe`, `similar`, `service`.

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2 | check-keep | `cargo test -p bo_core --test keep` | focused |
| ac-2 | check-settings-ui | `npm run test -- settings contract` | focused |
| ac-2 | check-docs | `python tools/check_docs.py` | focused |
| ac-1, ac-2 | check-suite | `cargo test` | full |
