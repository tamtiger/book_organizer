# Đổi tên không chọn sẵn tên đáng ngờ

- **ID:** 20261222-211902-trustworthy-rename
- **Mode:** full
- **Epic:** 20261222-211848-ui-test-roadmap
- **Status:** completed/finishing
- **Created:** 2026-12-22 21:18:48 +07:00
- **Updated:** 2026-12-22 22:00:22 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 3/3 met or waived |
| Required checks | 100% | 6/6 passed |

## Goal

Tên mới lấy từ metadata rác được đánh dấu và không chọn sẵn; thông báo đếm file đúng (F4, F19).

## Non-goals

- Không tra cứu ISBN hay nguồn ngoài.
- Không đổi cú pháp mẫu.

## Relevant paths

- `crates/core/src/rename.rs`
- `crates/core/src/service_rename.rs`
- `ui/src/screens/OrganizeScreen.tsx`
- `ui/src/screens/RenameScreen.tsx`

## Relevant specs

- `.harnix/spec/guides/common.md`

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `CHANGELOG.md` | modified | +4 / -0 |
| `Cargo.lock` | modified | +2 / -2 |
| `crates/core/Cargo.toml` | modified | +1 / -1 |
| `crates/core/src/classify.rs` | modified | +31 / -21 |
| `crates/core/src/mover/undo.rs` | modified | +4 / -2 |
| `crates/core/src/rename.rs` | modified | +29 / -0 |
| `crates/core/src/service_rename.rs` | modified | +17 / -6 |
| `crates/core/tests/rename_apply.rs` | modified | +1 / -1 |
| `crates/core/tests/rename_service.rs` | modified | +79 / -1 |
| `src-tauri/Cargo.toml` | modified | +1 / -1 |
| `src-tauri/tauri.conf.json` | modified | +1 / -1 |
| `tools/e2e/ui_rename.mjs` | added | - |
| `ui/package-lock.json` | modified | +2 / -2 |
| `ui/package.json` | modified | +1 / -1 |
| `ui/src/mockApi.ts` | modified | +1 / -1 |
| `ui/src/screens/OrganizeScreen.tsx` | modified | +1 / -1 |
| `ui/src/screens/RenameScreen.tsx` | modified | +36 / -20 |
| `ui/src/strings.ts` | modified | +4 / -0 |
| `ui/src/types.ts` | modified | +2 / -0 |
| `ui/tests/organize.test.tsx` | modified | +1 / -0 |
| `ui/tests/polish.test.tsx` | modified | +1 / -1 |
| `ui/tests/rename.test.tsx` | modified | +29 / -0 |
| `ui/tests/review-ui.test.tsx` | modified | +2 / -2 |
| `ui/tests/screens.test.tsx` | modified | - |
| `ui/tests/uifixes.test.tsx` | modified | +1 / -0 |

## Acceptance criteria

- [x] `ac-1` (met): Trong xem trước, dòng có tiêu đề mặc định của phần mềm (ví dụ "New Microsoft Excel Worksheet", "Microsoft Word - x.docx"), tiêu đề là tên tệp nháp, hoặc không chung từ nào đáng kể với tên cũ hiện lý do và không được chọn sẵn.
- [x] `ac-2` (met): Người dùng vẫn tự chọn được dòng đáng ngờ; "Chọn tất cả" trong xem trước không tự bật lại các dòng đó; thanh tổng kết nêu số dòng cần xem và lọc được riêng chúng.
- [x] `ac-3` (met): Hoàn tác một lô hoán đổi 2 file báo 2 file; "Gỡ gán" báo số file đã gỡ, không báo đã gán.

## Required checks

- [x] `chk-1` (focused): Test core: chấm độ tin cậy tên mới và đếm khi hoàn tác — pass (2026-12-22 21:59:08 +07:00)
- [x] `chk-2` (focused): Test UI: chọn sẵn, lọc dòng cần xem, thông báo — pass (2026-12-22 21:59:04 +07:00)
- [x] `chk-3` (focused): Chạy app thật: xem trước mẫu chuẩn trên tên rác — pass (2026-12-22 21:59:15 +07:00)
- [x] `chk-suite` (full): Toàn bộ test Rust — pass (2026-12-22 21:59:37 +07:00)
- [x] `chk-ui` (full): Toàn bộ test UI và kiểm tra kiểu — pass (2026-12-22 21:59:56 +07:00)
- [x] `chk-lint` (full): Clippy và định dạng — pass (2026-12-22 22:00:07 +07:00)

## Evidence

- `chk-1` — pass (2026-12-22 21:59:08 +07:00): cargo test -p bo_core --test rename --test rename_service --test rename_apply — exit 0 _(1 earlier rerun not shown; see task.json for full history)_
- `chk-2` — pass (2026-12-22 21:59:04 +07:00): npm --prefix ui run test -- tests/rename.test.tsx tests/organize.test.tsx tests/contract.test.ts — exit 0 _(1 earlier rerun not shown; see task.json for full history)_
- `chk-3` — pass (2026-12-22 21:59:15 +07:00): node tools/e2e/ui_rename.mjs — exit 0 _(1 earlier rerun not shown; see task.json for full history)_
- `chk-suite` — pass (2026-12-22 21:59:37 +07:00): cargo test — exit 0 _(1 earlier rerun not shown; see task.json for full history)_
- `chk-ui` — pass (2026-12-22 21:59:56 +07:00): bash -c npm --prefix ui run test && npm --prefix ui run build — exit 0 _(1 earlier rerun not shown; see task.json for full history)_
- `chk-lint` — pass (2026-12-22 22:00:07 +07:00): bash -c cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check — exit 0
