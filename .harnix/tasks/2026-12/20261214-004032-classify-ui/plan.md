# Implementation Plan: Giao diện phân loại và kế hoạch di chuyển

## Execution Slices

### Slice 1: Implementation & Verification
- [x] [check-1] Test giao diện màn hình Phân loại và lịch sử (ac-2..ac-6) (Lệnh: `npx vitest run tests/organize.test.tsx tests/screens.test.tsx`)
- [x] [check-2] Test tầng Core của Tauri (ac-1) (Lệnh: `cargo test -p bo_app --test core`)
- [x] [check-3] rustfmt (ac-7) (Lệnh: `cargo fmt --all --check`)
- [x] [check-4] Build giao diện (ac-7) (Lệnh: `npm run build`)
- [x] [check-5] Toàn bộ test giao diện (ac-7) (Lệnh: `npm test`)
- [x] [check-6] Toàn bộ test workspace (ac-7) (Lệnh: `cargo test`)

## Patterns to Mirror
- `ui/src/screens/SimilarScreen.tsx` và `ui/tests/similar.test.tsx`: cấu trúc màn hình, bộ lọc, test bằng `makeApi`; `src-tauri/src/core.rs`: bảo vệ ghi/quét; `ui/src/mockApi.ts`: bản xem trước trên trình duyệt.

## NOT Building
- Không có đổi tên hàng loạt (epic sau), không gom cụm hay embeddings (v0.4), không kéo thả, không sửa từ khóa chủ đề trong UI.

## Guardrails & Invariants
- Duy trì tính tương thích ngược 100% (Backward Compatibility).
- Tuân thủ các quy ước kiến trúc và giới hạn của dự án (AGENTS.md, .harnix/spec/guides/).

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-2, ac-3, ac-4, ac-5, ac-6 | check-1 | `npx vitest run tests/organize.test.tsx tests/screens.test.tsx` | focused |
| ac-1 | check-2 | `cargo test -p bo_app --test core` | focused |
| ac-7 | check-3 | `cargo fmt --all --check` | focused |
| ac-7 | check-4 | `npm run build` | focused |
| ac-7 | check-5 | `npm test` | focused |
| ac-7 | check-6 | `cargo test` | full |

## Premortem
- Rủi ro lớn nhất: logic sai ở biên không có test; mỗi tiêu chí có test tập trung riêng và có bộ test suite chạy lại toàn bộ.
