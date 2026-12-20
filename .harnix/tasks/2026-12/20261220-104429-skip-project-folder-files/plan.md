# Implementation Plan: Bỏ qua file nằm trong thư mục dự án khi quét

## Execution Slices

- [x] [check-scan] Slice 1: Thêm trường Settings `skipProjectFolders`/`projectFolders`, validate/normalize/serialize; thêm `ScanOptions` và logic phát hiện dấu hiệu dự án trong scanner, bộ đếm `skipped_project_dirs`, mapping `ScanResultDto`; viết test scanner và settings trước khi sửa code.
- [x] [check-settings-ui] Slice 2: Cập nhật `SettingsDto` TypeScript, mock API, `strings.ts`, form Cài đặt (checkbox bỏ qua thư mục dự án + textarea danh sách tên), `ScanResultDto` TypeScript/ScanSummary; cập nhật fixture test và thêm test UI.
- [x] [check-ui-build] Slice 3: Build TypeScript và Vite.
- [x] [check-docs] Slice 4: Cập nhật tài liệu mô tả quét bỏ qua thư mục dự án và kiểm tra `tools/check_docs.py`.
- [x] [check-suite] Slice 5: Chạy toàn bộ test Rust workspace.

## Patterns to Mirror
- `crates/core/src/scanner.rs`, `crates/core/tests/scanner.rs`: vòng lặp walk, `DEFAULT_EXCLUDED_NAMES`, test quét bằng tempdir.
- `crates/core/src/settings.rs`, `crates/core/tests/service.rs`: trường cài đặt, validate/normalize, round-trip.
- `crates/core/tests/contract.rs`, `ui/src/types.ts`, `ui/tests/contract.test.ts`: hợp đồng DTO.
- `ui/src/screens/SettingsScreen.tsx`, `ui/tests/settings.test.tsx`: form Cài đặt và test UI.

## NOT Building
- Không thêm logic bỏ qua thư mục theo đường dẫn đầy đủ hay theo tên tác giả; chỉ theo dấu hiệu dự án và tên thư mục trong danh sách.
- Không thay đổi cơ chế `excludes` hiện có hay CLI `bo-cli` (mặc định `ScanOptions::default` giữ không bật tự nhận diện).

## Guardrails & Invariants
- `ScanOptions::default()` giữ `skip_project_folders = false` để các test/CLI hiện tại không đổi hành vi ngoài ý muốn; service bật theo Settings mặc định true.
- Không làm mất hành vi bảo vệ dữ liệu khi lỗi đọc thư mục; chỉ bỏ qua khi nhận diện dự án rõ ràng.
- Giữ nguyên `files_seen`, `errors`, `reparse`, `cloud_only`; chỉ thêm bộ đếm mới.
- Cập nhật mọi fixture `ScanResultDto`/`SettingsDto` trong UI để `tsc --noEmit` pass.

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2, ac-3 | check-scan | `cargo test -p bo_core --test scanner --test scan_hardening --test service` | focused |
| ac-2, ac-3 | check-settings-ui | `npm run test -- settings contract` | focused |
| ac-3 | check-ui-build | `npm run build` | focused |
| ac-3 | check-docs | `python tools/check_docs.py` | focused |
| ac-1, ac-2, ac-3 | check-suite | `cargo test` | full |
