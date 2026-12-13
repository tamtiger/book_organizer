# Implementation Plan: Giao diện nghi trùng, so sánh và cài đặt quy tắc

## Execution Slices

### Slice 1: Implementation & Verification
- [x] [check-1] Test giao diện tập trung: màn hình Nghi trùng, Cài đặt, điều hướng (ac-1..ac-4) (Lệnh: `npm test -- tests/similar.test.tsx tests/settings.test.tsx tests/screens.test.tsx`)
- [x] [check-2] Test Rust lệnh reveal an toàn và dịch vụ (ac-5) (Lệnh: `cargo test -p bo_app --test core`)
- [x] [check-3] Toàn bộ test workspace (Lệnh: `cargo test`)
- [x] [check-4] Toàn bộ test giao diện và build tsc/vite (Lệnh: `npm test`)
- [x] [check-5] Build giao diện (kiểm kiểu strict) (Lệnh: `npm run build`)
- [x] [check-6] Smoke: ứng dụng khởi động với giao diện mới (Lệnh: `python -B tools/e2e/smoke_app.py`)

## Patterns to Mirror
- `ui/src/screens/GroupsScreen.tsx`, `ui/src/api.ts`, `ui/tests/screens.test.tsx`: cách viết màn hình, Api interface và fakeApi trong test; `src-tauri/src/lib.rs`, `core.rs`: lệnh Tauri và Core.

## NOT Building
- Không có thao tác xóa trong nhóm nghi trùng; không đọc metadata; không đổi lõi quét; không tạo trình cài đặt.

## Guardrails & Invariants
- Duy trì tính tương thích ngược 100% (Backward Compatibility).
- Tuân thủ các quy ước kiến trúc và giới hạn của dự án (AGENTS.md, .harnix/spec/guides/).

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2, ac-3, ac-4 | check-1 | `npm test -- tests/similar.test.tsx tests/settings.test.tsx tests/screens.test.tsx` | focused |
| ac-5 | check-2 | `cargo test -p bo_app --test core` | focused |
| ac-6 | check-3 | `cargo test` | full |
| ac-6 | check-4 | `npm test` | full |
| ac-6 | check-5 | `npm run build` | focused |
| ac-6 | check-6 | `python -B tools/e2e/smoke_app.py` | focused |

## Premortem
- Rủi ro lớn nhất: logic sai ở biên không có test; mỗi tiêu chí có test tập trung riêng và có bộ test suite chạy lại toàn bộ.
