# Implementation Plan: Sửa giao diện: khóa sau apply lỗi, giữ trạng thái màn, nút Hoàn tác, test ổn định

## Execution Slices

### Slice 1: Implementation & Verification
- [x] [check-1] Test luồng: apply bị từ chối, giữ trạng thái màn, nút Hoàn tác (ac-1,2,3) (Lệnh: `npm run test -- review-ui`)
- [x] [check-2] Test Cài đặt: danh sách gốc và Quên thư mục (ac-4) (Lệnh: `npm run test -- roots`)
- [x] [check-3] Test theme ổn định (ac-5) (Lệnh: `npm run test -- theme`)
- [x] [check-4] Build Vite và kiểm kiểu (ac-6) (Lệnh: `npm run build`)
- [x] [check-5] Toàn bộ test giao diện (ac-6) (Lệnh: `npm run test`)

## Patterns to Mirror
- Mirror: `ui/tests/flow.test.tsx` (makeApi, luồng App), `ui/tests/polish.test.tsx` cho test Cài đặt; `Modal` hiện có cho xác nhận.

## NOT Building
- Không đổi Rust hay DTO (member core đã xong), không làm lại bố cục hay theme.

## Guardrails & Invariants
- Duy trì tính tương thích ngược 100% (Backward Compatibility).
- Tuân thủ các quy ước kiến trúc và giới hạn của dự án (AGENTS.md, .harnix/spec/guides/).

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2, ac-3 | check-1 | `npm run test -- review-ui` | focused |
| ac-4 | check-2 | `npm run test -- roots` | focused |
| ac-5 | check-3 | `npm run test -- theme` | focused |
| ac-6 | check-4 | `npm run build` | focused |
| ac-6 | check-5 | `npm run test` | full |

## Premortem
- Rủi ro lớn nhất: logic sai ở biên không có test; mỗi tiêu chí có test tập trung riêng và có bộ test suite chạy lại toàn bộ.
