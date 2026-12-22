# Phân loại trung thực: gợi ý thay vì tự gán

- **ID:** 20261222-211901-honest-classification
- **Mode:** full
- **Epic:** 20261222-211848-ui-test-roadmap
- **Status:** completed/finishing
- **Created:** 2026-12-22 21:18:48 +07:00
- **Updated:** 2026-12-22 21:50:35 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 6/6 met or waived |
| Required checks | 100% | 7/7 passed |

## Goal

Bộ chủ đề mẫu không còn tự coi gợi ý là lựa chọn của người dùng; độ tin cậy và độ chính xác phản ánh đúng nguồn gán (F2, F3, F9).

## Non-goals

- Không thêm mô hình ngôn ngữ hay dịch vụ ngoài.
- Không tự xóa gán đã có của người dùng.

## Relevant paths

- `crates/core/src/classify.rs`
- `crates/core/src/service_classify`
- `crates/core/src/service_semantic.rs`
- `crates/core/src/store.rs`
- `docs/05-classification.md`
- `docs/11-user-guide.md`
- `ui/src`

## Relevant specs

- `.harnix/spec/guides/common.md`

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `CHANGELOG.md` | modified | +6 / -0 |
| `Cargo.lock` | modified | +2 / -2 |
| `crates/core/Cargo.toml` | modified | +1 / -1 |
| `crates/core/src/classify.rs` | modified | +35 / -5 |
| `crates/core/src/service/mod.rs` | modified | +2 / -1 |
| `crates/core/src/service_classify/ctx.rs` | modified | +14 / -4 |
| `crates/core/src/service_classify/mod.rs` | modified | +10 / -1 |
| `crates/core/src/service_classify/suggest.rs` | modified | +109 / -3 |
| `crates/core/src/service_classify/topics.rs` | modified | +5 / -107 |
| `crates/core/src/service_semantic.rs` | modified | +1 / -1 |
| `crates/core/src/store.rs` | modified | +23 / -1 |
| `crates/core/tests/classify.rs` | modified | +64 / -0 |
| `crates/core/tests/migration.rs` | modified | +36 / -0 |
| `crates/core/tests/suggestions.rs` | modified | +80 / -2 |
| `crates/core/tests/topics.rs` | modified | +25 / -13 |
| `docs/05-classification.md` | modified | +3 / -1 |
| `docs/11-user-guide.md` | modified | +2 / -2 |
| `src-tauri/Cargo.toml` | modified | +1 / -1 |
| `src-tauri/src/core.rs` | modified | +10 / -2 |
| `src-tauri/src/lib.rs` | modified | +14 / -2 |
| `src-tauri/tauri.conf.json` | modified | +1 / -1 |
| `src-tauri/tests/core.rs` | modified | +1 / -1 |
| `tools/e2e/ui_classify.mjs` | added | - |
| `ui/package-lock.json` | modified | +2 / -2 |
| `ui/package.json` | modified | +1 / -1 |
| `ui/src/api.ts` | modified | +5 / -1 |
| `ui/src/mockApi.ts` | modified | +42 / -18 |
| `ui/src/screens/OrganizeScreen.tsx` | modified | +32 / -20 |
| `ui/src/strings.ts` | modified | +10 / -4 |
| `ui/src/types.ts` | modified | +7 / -0 |
| `ui/tests/fakes.ts` | modified | +3 / -1 |
| `ui/tests/mockapi.test.ts` | modified | +6 / -2 |
| `ui/tests/newbooks.test.tsx` | modified | +1 / -1 |
| `ui/tests/organize.test.tsx` | modified | +32 / -14 |
| `ui/tests/polish.test.tsx` | modified | +1 / -1 |
| `ui/tests/rename.test.tsx` | modified | +1 / -1 |
| `ui/tests/review-ui.test.tsx` | modified | +1 / -1 |
| `ui/tests/screens.test.tsx` | modified | +3 / -1 |
| `ui/tests/uifixes.test.tsx` | modified | +13 / -23 |

## Acceptance criteria

- [x] `ac-1` (met): Bấm "Dùng bộ chủ đề mẫu" chỉ tạo chủ đề; không sách nào được gán cho tới khi người dùng chọn "Gán gợi ý", xem số sách sẽ gán và xác nhận.
- [x] `ac-2` (met): Lần gán gợi ý hàng loạt có nút hoàn tác, đưa đúng các sách đó về chưa gán và không đụng gán tay.
- [x] `ac-3` (met): Mỗi sách đã gán hiện nguồn "Tự gán" hoặc "Bạn gán"; sách tự gán không hiện "100%" và không ghi "bạn đã chọn chủ đề này".
- [x] `ac-4` (met): Độ chính xác chỉ tính trên sách gán tay; chưa có sách gán tay thì màn hình nói chưa đủ dữ liệu.
- [x] `ac-5` (met): Mở cơ sở dữ liệu cũ: các gán `template` được giữ và hiện là "Tự gán", gán `manual` không đổi.
- [x] `ac-6` (met): Với bộ ca sai đã ghi ở phụ lục A của báo cáo (dựng lại bằng tiêu đề và tên thư mục giả), số ca bị gợi ý sai ở mức cao hoặc trung bình giảm ít nhất một nửa và các test phân loại hiện có vẫn đạt.

## Required checks

- [x] `chk-1` (focused): Test core: bộ mẫu không tự gán, hoàn tác, nguồn gán, độ chính xác, migration — pass (2026-12-22 21:47:41 +07:00)
- [x] `chk-2` (focused): Test core: ca gợi ý sai — pass (2026-12-22 21:47:46 +07:00)
- [x] `chk-3` (focused): Test UI và hợp đồng DTO cho nguồn gán — pass (2026-12-22 21:47:56 +07:00)
- [x] `chk-4` (focused): Chạy app thật: bộ mẫu rồi gán gợi ý rồi hoàn tác — pass (2026-12-22 21:48:20 +07:00)
- [x] `chk-suite` (full): Toàn bộ test Rust — pass (2026-12-22 21:49:26 +07:00)
- [x] `chk-ui` (full): Toàn bộ test UI và kiểm tra kiểu — pass (2026-12-22 21:49:47 +07:00)
- [x] `chk-lint` (full): Clippy và định dạng — pass (2026-12-22 21:49:58 +07:00)

## Decisions

- **dec-bulk-is-auto** — Gán gợi ý hàng loạt (gồm nút nhận mức cao cũ) ghi là Tự gán, chỉ nhận mức cao và trung bình; chỉ sách tự chọn mới dạy chỉ mục tương tự và tính độ chính xác.
  - _Why:_ Nhận hàng loạt không chứng tỏ người dùng đã xét từng cuốn; tính vào sẽ thổi phồng độ chính xác.

## Evidence

- `chk-1` — pass (2026-12-22 21:47:41 +07:00): cargo test -p bo_core --test topics --test suggestions --test migration --test semantic — exit 0
- `chk-2` — pass (2026-12-22 21:47:46 +07:00): cargo test -p bo_core --test classify — exit 0
- `chk-3` — pass (2026-12-22 21:47:56 +07:00): npm --prefix ui run test -- tests/organize.test.tsx tests/clusters.test.tsx tests/contract.test.ts — exit 0
- `chk-4` — pass (2026-12-22 21:48:20 +07:00): node tools/e2e/ui_classify.mjs — exit 0
- `chk-suite` — pass (2026-12-22 21:49:26 +07:00): cargo test — exit 0
- `chk-ui` — pass (2026-12-22 21:49:47 +07:00): bash -c npm --prefix ui run test && npm --prefix ui run build — exit 0
- `chk-lint` — pass (2026-12-22 21:49:58 +07:00): bash -c cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check — exit 0
