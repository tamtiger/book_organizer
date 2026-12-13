# Implementation Plan: Đóng gói trình cài đặt NSIS theo người dùng và phiên bản 1.0.0

## Execution Slices

### Slice 1: Implementation & Verification
- [x] [check-1] Cấu hình Tauri hợp lệ và build giao diện (ac-1, ac-3) (Lệnh: `npm run build`)
- [x] [check-2] Toàn bộ test giao diện (ac-4) (Lệnh: `npm test`)
- [x] [check-3] rustfmt (ac-4) (Lệnh: `cargo fmt --all --check`)
- [x] [check-4] Trình cài đặt NSIS tồn tại và đúng phiên bản (ac-2) (Lệnh: `ls "target/release/bundle/nsis/Book Organizer_1.0.0_x64-setup.exe"`)
- [x] [check-5] Toàn bộ test workspace (ac-4) (Lệnh: `cargo test`)

## Patterns to Mirror
- `src-tauri/tauri.conf.json`: cấu hình bundle.

## NOT Building
- Không ký số (chưa có chứng chỉ), không tự cập nhật, không trình cài đặt MSI.

## Guardrails & Invariants
- Duy trì tính tương thích ngược 100% (Backward Compatibility).
- Tuân thủ các quy ước kiến trúc và giới hạn của dự án (AGENTS.md, .harnix/spec/guides/).

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-3 | check-1 | `npm run build` | focused |
| ac-4 | check-2 | `npm test` | focused |
| ac-4 | check-3 | `cargo fmt --all --check` | focused |
| ac-2 | check-4 | `ls "target/release/bundle/nsis/Book Organizer_1.0.0_x64-setup.exe"` | focused |
| ac-4 | check-5 | `cargo test` | full |

## Premortem
- Rủi ro lớn nhất: logic sai ở biên không có test; mỗi tiêu chí có test tập trung riêng và có bộ test suite chạy lại toàn bộ.
