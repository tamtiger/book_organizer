# Implementation Plan: Giao diện đổi tên hàng loạt

## Execution Slices

### Slice 1: Implementation & Verification
- [x] [check-1] Test giao diện màn hình Đổi tên (ac-2..ac-6) (Lệnh: `npx vitest run tests/rename.test.tsx`)
- [x] [check-2] Test tầng Core Tauri và lọc query (ac-1) (Lệnh: `cargo test -p bo_app --test core`)
- [x] [check-3] rustfmt (ac-7) (Lệnh: `cargo fmt --all --check`)
- [x] [check-4] Build giao diện (ac-7) (Lệnh: `npm run build`)
- [x] [check-5] Toàn bộ test giao diện (ac-7) (Lệnh: `npm test`)
- [x] [check-6] Toàn bộ test workspace (ac-7) (Lệnh: `cargo test`)

## Patterns to Mirror
- `ui/src/screens/OrganizeScreen.tsx` và `ui/tests/organize.test.tsx`: chọn, phân trang, xác nhận, hoàn tác; `ui/tests/fakes.ts`: makeApi.

## NOT Building
- Không kéo thả sắp xếp quy tắc, không xem trước dạng cây thư mục, không sửa từng tên bằng tay (chỉ bỏ chọn).

## Guardrails & Invariants
- Duy trì tính tương thích ngược 100% (Backward Compatibility).
- Tuân thủ các quy ước kiến trúc và giới hạn của dự án (AGENTS.md, .harnix/spec/guides/).

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-2, ac-3, ac-4, ac-5, ac-6 | check-1 | `npx vitest run tests/rename.test.tsx` | focused |
| ac-1 | check-2 | `cargo test -p bo_app --test core` | focused |
| ac-7 | check-3 | `cargo fmt --all --check` | focused |
| ac-7 | check-4 | `npm run build` | focused |
| ac-7 | check-5 | `npm test` | focused |
| ac-7 | check-6 | `cargo test` | full |

## Premortem
- Rủi ro lớn nhất: logic sai ở biên không có test; mỗi tiêu chí có test tập trung riêng và có bộ test suite chạy lại toàn bộ.
