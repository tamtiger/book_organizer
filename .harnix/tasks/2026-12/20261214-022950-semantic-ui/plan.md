# Implementation Plan: Giao diện nhóm gợi ý và độ chính xác

## Execution Slices

### Slice 1: Implementation & Verification
- [x] [check-1] Test giao diện nhóm tự động (ac-1..ac-3) (Lệnh: `npx vitest run tests/clusters.test.tsx`)
- [x] [check-2] Build giao diện (ac-4) (Lệnh: `npm run build`)
- [x] [check-3] Toàn bộ test giao diện (ac-4) (Lệnh: `npm test`)
- [x] [check-4] rustfmt (ac-4) (Lệnh: `cargo fmt --all --check`)
- [x] [check-5] Toàn bộ test workspace (ac-4) (Lệnh: `cargo test`)

## Patterns to Mirror
- `ui/tests/rename.test.tsx`, `ui/tests/organize.test.tsx`: dựng App với makeApi.

## NOT Building
- Không gộp/tách nhóm bằng tay, không kéo thả sách giữa nhóm.

## Guardrails & Invariants
- Duy trì tính tương thích ngược 100% (Backward Compatibility).
- Tuân thủ các quy ước kiến trúc và giới hạn của dự án (AGENTS.md, .harnix/spec/guides/).

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2, ac-3 | check-1 | `npx vitest run tests/clusters.test.tsx` | focused |
| ac-4 | check-2 | `npm run build` | focused |
| ac-4 | check-3 | `npm test` | focused |
| ac-4 | check-4 | `cargo fmt --all --check` | focused |
| ac-4 | check-5 | `cargo test` | full |

## Premortem
- Rủi ro lớn nhất: logic sai ở biên không có test; mỗi tiêu chí có test tập trung riêng và có bộ test suite chạy lại toàn bộ.
