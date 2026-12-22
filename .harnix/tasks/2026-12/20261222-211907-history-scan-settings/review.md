# Lịch sử, tiến độ quét và Cài đặt dễ hiểu

- **ID:** 20261222-211907-history-scan-settings
- **Mode:** full
- **Epic:** 20261222-211848-ui-test-roadmap
- **Status:** completed/finishing
- **Created:** 2026-12-22 21:18:48 +07:00
- **Updated:** 2026-12-22 22:47:48 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 5/5 met or waived |
| Required checks | 100% | 6/6 passed |

## Goal

Lịch sử ghi đúng loại lô và xem được file; quét có tiến độ và chặn đường dẫn sai; Cài đặt nhập được thư mục ưu tiên (F10, F18, F20).

## Non-goals

- Không làm tạm dừng quét.

## Relevant paths

- `crates/core/src/service`
- `src-tauri/src`
- `ui/src/screens/HistoryScreen.tsx`
- `ui/src/screens/ScanScreen.tsx`
- `ui/src/screens/SettingsScreen.tsx`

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
| `crates/core/src/bookmeta.rs` | modified | +5 / -0 |
| `crates/core/src/hasher.rs` | modified | +8 / -2 |
| `crates/core/src/scanner.rs` | modified | +5 / -0 |
| `crates/core/src/service/dto.rs` | modified | +14 / -2 |
| `crates/core/src/service/mod.rs` | modified | +85 / -9 |
| `crates/core/tests/contract.rs` | modified | +4 / -2 |
| `crates/core/tests/rename_apply.rs` | modified | +1 / -1 |
| `crates/core/tests/service.rs` | modified | +79 / -0 |
| `src-tauri/Cargo.toml` | modified | +1 / -1 |
| `src-tauri/src/core.rs` | modified | +13 / -5 |
| `src-tauri/src/lib.rs` | modified | +16 / -4 |
| `src-tauri/tauri.conf.json` | modified | +1 / -1 |
| `src-tauri/tests/core.rs` | modified | +2 / -0 |
| `tools/e2e/ui_history.mjs` | added | - |
| `ui/package-lock.json` | modified | +2 / -2 |
| `ui/package.json` | modified | +1 / -1 |
| `ui/src/api.ts` | modified | +5 / -0 |
| `ui/src/mockApi.ts` | modified | +5 / -1 |
| `ui/src/screens/HistoryScreen.tsx` | modified | +44 / -4 |
| `ui/src/screens/ScanScreen.tsx` | modified | +19 / -5 |
| `ui/src/screens/SettingsScreen.tsx` | modified | +20 / -2 |
| `ui/src/strings.ts` | modified | +15 / -2 |
| `ui/src/types.ts` | modified | +11 / -1 |
| `ui/tests/fakes.ts` | modified | +2 / -0 |
| `ui/tests/flow.test.tsx` | modified | +1 / -0 |
| `ui/tests/polish.test.tsx` | modified | +2 / -1 |
| `ui/tests/screens.test.tsx` | modified | +44 / -3 |
| `ui/tests/settings.test.tsx` | modified | +15 / -0 |
| `ui/tests/uifixes.test.tsx` | modified | +1 / -0 |

## Acceptance criteria

- [x] `ac-1` (met): Lô đổi tên hiện là "Đổi tên", lô di chuyển là "Di chuyển", kể cả lô đã có trong cơ sở dữ liệu cũ.
- [x] `ac-2` (met): Mở một lô thấy danh sách file kèm đường dẫn trước, sau và trạng thái; hoàn tác lô hỏi xác nhận.
- [x] `ac-3` (met): Trong khi đọc metadata và băm, màn Quét hiện số đã làm trên tổng số và phần trăm, cập nhật ít nhất mỗi 2 giây.
- [x] `ac-4` (met): Thêm đường dẫn không tồn tại hoặc là file thì bị báo ngay và không vào danh sách.
- [x] `ac-5` (met): Thư mục ưu tiên nhập được bằng gõ đường dẫn hoặc tên thư mục, hoặc chọn bằng hộp thoại.

## Required checks

- [x] `chk-1` (focused): Test core: loại lô, chi tiết lô, tiến độ — pass (2026-12-22 22:43:54 +07:00)
- [x] `chk-2` (focused): Test UI Lịch sử, Quét, Cài đặt — pass (2026-12-22 22:44:14 +07:00)
- [x] `chk-3` (focused): Chạy app thật: lịch sử, tiến độ, đường dẫn sai, thư mục ưu tiên — pass (2026-12-22 22:44:59 +07:00)
- [x] `chk-suite` (full): Toàn bộ test Rust — pass (2026-12-22 22:46:27 +07:00)
- [x] `chk-ui` (full): Toàn bộ test UI và kiểm tra kiểu — pass (2026-12-22 22:46:49 +07:00)
- [x] `chk-lint` (full): Clippy và định dạng — pass (2026-12-22 22:47:03 +07:00)

## Evidence

- `chk-1` — pass (2026-12-22 22:43:54 +07:00): cargo test -p bo_core --test service --test store --test scanner — exit 0
- `chk-2` — pass (2026-12-22 22:44:14 +07:00): npm --prefix ui run test -- tests/screens.test.tsx tests/settings.test.tsx tests/roots.test.tsx tests/contract.test.ts — exit 0
- `chk-3` — pass (2026-12-22 22:44:59 +07:00): node tools/e2e/ui_history.mjs — exit 0
- `chk-suite` — pass (2026-12-22 22:46:27 +07:00): cargo test — exit 0
- `chk-ui` — pass (2026-12-22 22:46:49 +07:00): bash -c npm --prefix ui run test && npm --prefix ui run build — exit 0
- `chk-lint` — pass (2026-12-22 22:47:03 +07:00): bash -c cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check — exit 0
