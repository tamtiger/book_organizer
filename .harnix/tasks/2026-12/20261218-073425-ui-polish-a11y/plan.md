# Implementation Plan: Hoàn thiện giao diện: bố cục hẹp, lỗi theo màn, focus và trợ năng, tóm tắt quét, cài đặt

## Execution Slices

### Slice 1: Implementation & Verification
- [x] [check-1] Test hoàn thiện giao diện (ac-1..ac-6) (Lệnh: `npm run test -- polish`)
- [x] [check-2] Build TypeScript và vite (ac-7) (Lệnh: `npm run build`)
- [x] [check-3] Test hợp đồng giao diện (ac-7) (Lệnh: `npm run test -- contract`)
- [x] [check-4] Toàn bộ test giao diện (ac-7) (Lệnh: `npm run test`)

## Patterns to Mirror
- Mirror: `Modal.tsx` (focus), `CancelBatch.tsx`, test F7 trong `ui/tests/uifixes.test.tsx`, `ui/tests/flow.test.tsx` cho cách render App với api giả, `S` trong strings.ts cho mọi chuỗi.

## NOT Building
- Không đổi màu thành biến CSS (ui-dark-theme), không sửa Rust, không làm U13/U21/U22/U24.

## Guardrails & Invariants
- Duy trì tính tương thích ngược 100% (Backward Compatibility).
- Tuân thủ các quy ước kiến trúc và giới hạn của dự án (AGENTS.md, .harnix/spec/guides/).

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2, ac-3, ac-4, ac-5, ac-6 | check-1 | `npm run test -- polish` | focused |
| ac-7 | check-2 | `npm run build` | focused |
| ac-7 | check-3 | `npm run test -- contract` | focused |
| ac-7 | check-4 | `npm run test` | full |

## Premortem
- Rủi ro lớn nhất: logic sai ở biên không có test; mỗi tiêu chí có test tập trung riêng và có bộ test suite chạy lại toàn bộ.
