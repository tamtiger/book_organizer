# Mở lại app vẫn còn thư mục và nhóm trùng

- **ID:** 20261222-211903-restore-session
- **Mode:** full
- **Epic:** 20261222-211848-ui-test-roadmap
- **Status:** completed/finishing
- **Created:** 2026-12-22 21:18:48 +07:00
- **Updated:** 2026-12-22 22:05:36 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 3/3 met or waived |
| Required checks | 100% | 6/6 passed |

## Goal

Danh sách thư mục đã quét và nhóm trùng được nạp lại từ cơ sở dữ liệu khi mở app (F12).

## Non-goals

- Không tự quét lại khi mở app.

## Relevant paths

- `crates/core/src/service_roots.rs`
- `ui/src/App.tsx`
- `ui/src/screens/ScanScreen.tsx`

## Relevant specs

- `.harnix/spec/guides/common.md`

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `CHANGELOG.md` | modified | +3 / -0 |
| `Cargo.lock` | modified | +2 / -2 |
| `crates/core/Cargo.toml` | modified | +1 / -1 |
| `crates/core/src/service/mod.rs` | modified | +1 / -0 |
| `crates/core/src/service_new.rs` | modified | +8 / -0 |
| `src-tauri/Cargo.toml` | modified | +1 / -1 |
| `src-tauri/src/core.rs` | modified | +11 / -4 |
| `src-tauri/src/lib.rs` | modified | +8 / -2 |
| `src-tauri/tauri.conf.json` | modified | +1 / -1 |
| `tools/e2e/ui_harness.mjs` | modified | +30 / -17 |
| `tools/e2e/ui_restore.mjs` | added | - |
| `ui/package-lock.json` | modified | +2 / -2 |
| `ui/package.json` | modified | +1 / -1 |
| `ui/src/App.tsx` | modified | +9 / -1 |
| `ui/src/api.ts` | modified | +3 / -0 |
| `ui/src/mockApi.ts` | modified | +6 / -1 |
| `ui/src/screens/ScanScreen.tsx` | modified | +22 / -0 |
| `ui/src/strings.ts` | modified | +1 / -0 |
| `ui/src/types.ts` | modified | +6 / -0 |
| `ui/tests/fakes.ts` | modified | +1 / -0 |
| `ui/tests/roots.test.tsx` | modified | +47 / -2 |
| `ui/tests/screens.test.tsx` | modified | +1 / -0 |

## Acceptance criteria

- [x] `ac-1` (met): Sau khi quét, đóng rồi mở lại app: màn Quét liệt kê đúng các thư mục của lần quét gần nhất và bấm "Bắt đầu quét" được ngay.
- [x] `ac-2` (met): Mở lại app: màn Nhóm trùng hiện đúng số nhóm như trước khi đóng, lựa chọn mặc định theo quy tắc giữ.
- [x] `ac-3` (met): Thư mục đang không truy cập được vẫn hiện trong danh sách kèm nhãn và không làm lỗi việc nạp.

## Required checks

- [x] `chk-1` (focused): Test UI: nạp thư mục và nhóm khi khởi động — pass (2026-12-22 22:03:00 +07:00)
- [x] `chk-2` (focused): Test core: thư mục của lần quét gần nhất — pass (2026-12-22 22:03:13 +07:00)
- [x] `chk-3` (focused): Chạy app thật: quét, đóng, mở lại — pass (2026-12-22 22:03:35 +07:00)
- [x] `chk-suite` (full): Toàn bộ test Rust — pass (2026-12-22 22:04:41 +07:00)
- [x] `chk-ui` (full): Toàn bộ test UI và kiểm tra kiểu — pass (2026-12-22 22:05:01 +07:00)
- [x] `chk-lint` (full): Clippy và định dạng — pass (2026-12-22 22:05:12 +07:00)

## Evidence

- `chk-1` — pass (2026-12-22 22:03:00 +07:00): npm --prefix ui run test -- tests/roots.test.tsx tests/screens.test.tsx tests/flow.test.tsx — exit 0
- `chk-2` — pass (2026-12-22 22:03:13 +07:00): cargo test -p bo_core --test new_books --test service — exit 0
- `chk-3` — pass (2026-12-22 22:03:35 +07:00): node tools/e2e/ui_restore.mjs — exit 0
- `chk-suite` — pass (2026-12-22 22:04:41 +07:00): cargo test — exit 0
- `chk-ui` — pass (2026-12-22 22:05:01 +07:00): bash -c npm --prefix ui run test && npm --prefix ui run build — exit 0
- `chk-lint` — pass (2026-12-22 22:05:12 +07:00): bash -c cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check — exit 0
