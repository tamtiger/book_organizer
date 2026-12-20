# Implementation Plan: Cấu hình thư mục chưa phân loại và ưu tiên bản scan

## Execution Slices

- [x] [check-keep] Slice 1: Thêm `DEFAULT_UNCATEGORIZED_FOLDERS`, trường `uncategorized_folders`/`prefer_scan_names` vào `KeepRules` và `Settings`, serialize/deserialize tương thích, validate/normalize trong service; viết test Rust cho keep rules, settings round-trip và JSON cũ.
- [x] [check-settings-ui] Slice 2: Cập nhật `SettingsDto` TypeScript, mock API, `strings.ts`, form Cài đặt (textarea danh sách thư mục chưa phân loại + checkbox ưu tiên bản scan) và test UI/hợp đồng.
- [x] [check-ui-build] Slice 3: Chạy `tsc --noEmit` và Vite build sau thay đổi kiểu DTO/UI.
- [x] [check-suite] Slice 4: Chạy toàn bộ test Rust workspace và xác nhận không hồi quy.

## Patterns to Mirror
- `crates/core/src/keep.rs` và `crates/core/tests/keep.rs`: quy tắc xếp hạng bản giữ thuần, test theo hành vi.
- `crates/core/src/settings.rs` và `crates/core/tests/service.rs`: mẫu trường cài đặt, validate, round-trip và thông báo lỗi `bad_settings`.
- `ui/src/screens/SettingsScreen.tsx`, `ui/tests/settings.test.tsx`: mẫu form cài đặt và test UI.
- `crates/core/tests/contract.rs`, `ui/tests/contract.test.ts`: hợp đồng DTO Rust/TypeScript.

## NOT Building
- Không thêm cấu hình danh sách thư mục dự án hay ưu tiên theo tên thư mục (đã có task riêng trong epic).
- Không thêm màn hình mới hoặc thay đổi schema bảng SQLite; Settings vẫn lưu JSON dưới khóa `app`.

## Guardrails & Invariants
- Dữ liệu Settings cũ thiếu trường mới phải load với mặc định, không rơi về `Settings::default()` mất các giá trị đã lưu.
- `KeepRules::default()` phải tương thích hành vi hiện tại và các test hiện có.
- Validate chặn danh sách quá dài, mục rỗng, tên quá dài hoặc chứa dấu phân cách đường dẫn; không lưu giá trị sai.
- Không in đường dẫn tuyệt đối/secret trong lỗi hay log.

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2, ac-3 | check-keep | `cargo test -p bo_core --test keep --test service` | focused |
| ac-1, ac-2, ac-3 | check-settings-ui | `npm run test -- settings contract` | focused |
| ac-3 | check-ui-build | `npm run build` | focused |
| ac-1, ac-2, ac-3 | check-suite | `cargo test` | full |
