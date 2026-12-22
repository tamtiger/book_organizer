# Gộp màn Trùng lặp và giảm báo sai

- **ID:** 20261222-211906-duplicates-screen
- **Mode:** full
- **Epic:** 20261222-211848-ui-test-roadmap
- **Status:** completed/finishing
- **Created:** 2026-12-22 21:18:48 +07:00
- **Updated:** 2026-12-22 22:36:26 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 6/6 met or waived |
| Required checks | 100% | 6/6 passed |

## Goal

Một màn Trùng lặp gồm giống hệt, nghi trùng và kế hoạch; nhận ra bộ nhiều tập, phân trang, khôi phục nhóm đã bỏ qua (F5, F6, F13, F15, F16).

## Non-goals

- Không tự xóa file nghi trùng.
- Không so nội dung bên trong sách.

## Relevant paths

- `crates/core/src/service`
- `crates/core/src/similar.rs`
- `ui/src/App.tsx`
- `ui/src/screens`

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
| `crates/core/src/normalize.rs` | modified | +23 / -1 |
| `crates/core/src/service/dto.rs` | modified | +4 / -0 |
| `crates/core/src/service/map.rs` | modified | +8 / -0 |
| `crates/core/src/service/mod.rs` | modified | +15 / -3 |
| `crates/core/src/similar.rs` | modified | +34 / -5 |
| `crates/core/tests/contract.rs` | modified | +5 / -1 |
| `crates/core/tests/similar.rs` | modified | +137 / -0 |
| `src-tauri/Cargo.toml` | modified | +1 / -1 |
| `src-tauri/src/core.rs` | modified | +4 / -0 |
| `src-tauri/src/lib.rs` | modified | +6 / -0 |
| `src-tauri/tauri.conf.json` | modified | +1 / -1 |
| `tools/e2e/ui_duplicates.mjs` | added | - |
| `tools/e2e/ui_harness.mjs` | modified | +8 / -2 |
| `tools/e2e/ui_layout.mjs` | modified | +3 / -4 |
| `tools/e2e/ui_restore.mjs` | modified | +1 / -1 |
| `ui/package-lock.json` | modified | +2 / -2 |
| `ui/package.json` | modified | +1 / -1 |
| `ui/src/App.tsx` | modified | +27 / -2 |
| `ui/src/api.ts` | modified | +2 / -0 |
| `ui/src/mockApi.ts` | modified | +8 / -2 |
| `ui/src/screens/GroupsScreen.tsx` | modified | +4 / -1 |
| `ui/src/screens/SimilarScreen.tsx` | modified | +39 / -15 |
| `ui/src/selection.ts` | modified | +2 / -1 |
| `ui/src/strings.ts` | modified | +6 / -0 |
| `ui/src/types.ts` | modified | +2 / -0 |
| `ui/tests/fakes.ts` | modified | +2 / -1 |
| `ui/tests/flow.test.tsx` | modified | +29 / -12 |
| `ui/tests/newbooks.test.tsx` | modified | +5 / -3 |
| `ui/tests/polish.test.tsx` | modified | +1 / -1 |
| `ui/tests/review-ui.test.tsx` | modified | +14 / -7 |
| `ui/tests/roots.test.tsx` | modified | +6 / -3 |
| `ui/tests/screens.test.tsx` | modified | +21 / -3 |
| `ui/tests/selection.test.ts` | modified | +1 / -1 |
| `ui/tests/similar.test.tsx` | modified | +31 / -1 |
| `ui/tests/uifixes.test.tsx` | modified | +19 / -9 |

## Acceptance criteria

- [x] `ac-1` (met): Các tập hoặc phần khác số của cùng một bộ không còn thành nhóm trùng; trên bộ 50 ca ở phụ lục B (dựng lại bằng tên giả), số báo sai giảm từ 11 xuống không quá 3 và không mất ca hợp lý nào.
- [x] `ac-2` (met): Nghi trùng phân trang 20 nhóm; số nhóm trong DOM không quá 20.
- [x] `ac-3` (met): Nhóm đã bấm "Không phải trùng" xem lại được trong tab "Đã bỏ qua" và khôi phục được.
- [x] `ac-4` (met): Nhóm giống hệt có tên khác số tập hoặc phần hiện cảnh báo và không chọn sẵn bản nào để bỏ.
- [x] `ac-5` (met): Nhãn "Bạn đã chọn giữ bản này" chỉ hiện khi người dùng thật sự chọn.
- [x] `ac-6` (met): Từ một màn Trùng lặp: chọn bản giữ, xem kế hoạch, áp dụng có xác nhận, hoàn tác được trong Lịch sử.

## Required checks

- [x] `chk-1` (focused): Test core: gom nhóm, bỏ qua và khôi phục, cảnh báo tên khác phần — pass (2026-12-22 22:33:03 +07:00)
- [x] `chk-2` (focused): Test UI màn Trùng lặp — pass (2026-12-22 22:33:22 +07:00)
- [x] `chk-3` (focused): Chạy app thật: phân trang, bỏ qua rồi khôi phục, áp dụng rồi hoàn tác — pass (2026-12-22 22:34:00 +07:00)
- [x] `chk-suite` (full): Toàn bộ test Rust — pass (2026-12-22 22:35:25 +07:00)
- [x] `chk-ui` (full): Toàn bộ test UI và kiểm tra kiểu — pass (2026-12-22 22:35:45 +07:00)
- [x] `chk-lint` (full): Clippy và định dạng — pass (2026-12-22 22:35:57 +07:00)

## Evidence

- `chk-1` — pass (2026-12-22 22:33:03 +07:00): cargo test -p bo_core --test similar --test dedupe --test keep --test service — exit 0
- `chk-2` — pass (2026-12-22 22:33:22 +07:00): npm --prefix ui run test -- tests/similar.test.tsx tests/screens.test.tsx tests/flow.test.tsx — exit 0
- `chk-3` — pass (2026-12-22 22:34:00 +07:00): node tools/e2e/ui_duplicates.mjs — exit 0
- `chk-suite` — pass (2026-12-22 22:35:25 +07:00): cargo test — exit 0
- `chk-ui` — pass (2026-12-22 22:35:45 +07:00): bash -c npm --prefix ui run test && npm --prefix ui run build — exit 0
- `chk-lint` — pass (2026-12-22 22:35:57 +07:00): bash -c cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check — exit 0
