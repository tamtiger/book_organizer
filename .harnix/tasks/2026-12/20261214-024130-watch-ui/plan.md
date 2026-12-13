# Implementation Plan: Giao diện sách mới, theo dõi, xuất CSV và cài đặt

## Execution Slices

### Slice 1: Implementation & Verification
- [x] [check-1] Test giao diện sách mới, xuất CSV, theo dõi (ac-1..ac-4) (Lệnh: `npx vitest run tests/newbooks.test.tsx`)
- [x] [check-2] Build giao diện (ac-5) (Lệnh: `npm run build`)
- [x] [check-3] Toàn bộ test giao diện (ac-5) (Lệnh: `npm test`)
- [x] [check-4] rustfmt (ac-5) (Lệnh: `cargo fmt --all --check`)
- [x] [check-5] Toàn bộ test workspace (ac-5) (Lệnh: `cargo test`)

## Patterns to Mirror
- `ui/tests/clusters.test.tsx`, `ui/tests/rename.test.tsx`: dựng App với makeApi.

## NOT Building
- Không có thông báo hệ thống khi có sách mới; số sách mới chỉ hiện trong màn Phân loại.

## Guardrails & Invariants
- Duy trì tính tương thích ngược 100% (Backward Compatibility).
- Tuân thủ các quy ước kiến trúc và giới hạn của dự án (AGENTS.md, .harnix/spec/guides/).

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2, ac-3, ac-4 | check-1 | `npx vitest run tests/newbooks.test.tsx` | focused |
| ac-5 | check-2 | `npm run build` | focused |
| ac-5 | check-3 | `npm test` | focused |
| ac-5 | check-4 | `cargo fmt --all --check` | focused |
| ac-5 | check-5 | `cargo test` | full |

## Premortem
- Rủi ro lớn nhất: logic sai ở biên không có test; mỗi tiêu chí có test tập trung riêng và có bộ test suite chạy lại toàn bộ.
