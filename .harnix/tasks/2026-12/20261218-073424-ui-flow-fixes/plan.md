# Implementation Plan: Luồng nhóm trùng và kế hoạch trên giao diện: đổi bản giữ, tải lại sau áp dụng, giữ lựa chọn

## Execution Slices

### Slice 1: Implementation & Verification
- [x] [check-1] Test luồng giao diện mới (ac-1..ac-6) (Lệnh: `npm run test -- flow`)
- [x] [check-2] Build TypeScript và vite (ac-7) (Lệnh: `npm run build`)
- [x] [check-3] Toàn bộ test giao diện (ac-7) (Lệnh: `npm run test`)

## Patterns to Mirror
- Mirror: `mergeSelection` và test F7 trong `ui/tests/uifixes.test.tsx`, ScanScreen `manualScan` ref, `Modal.tsx` cho focus; kiểu test render App với `fakes.ts`.

## NOT Building
- Không sửa Rust, không sửa styles.css bố cục (ui-polish-a11y), không làm hoàn tác Không phải trùng, không đổi API.

## Guardrails & Invariants
- Duy trì tính tương thích ngược 100% (Backward Compatibility).
- Tuân thủ các quy ước kiến trúc và giới hạn của dự án (AGENTS.md, .harnix/spec/guides/).

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2, ac-3, ac-4, ac-5, ac-6 | check-1 | `npm run test -- flow` | focused |
| ac-7 | check-2 | `npm run build` | focused |
| ac-7 | check-3 | `npm run test` | full |

## Premortem
- Rủi ro lớn nhất: logic sai ở biên không có test; mỗi tiêu chí có test tập trung riêng và có bộ test suite chạy lại toàn bộ.
