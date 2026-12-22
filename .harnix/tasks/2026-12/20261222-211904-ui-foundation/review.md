# Nền UI mới và bảng xem trước di chuyển

- **ID:** 20261222-211904-ui-foundation
- **Mode:** full
- **Epic:** 20261222-211848-ui-test-roadmap
- **Status:** completed/finishing
- **Created:** 2026-12-22 21:18:48 +07:00
- **Updated:** 2026-12-22 22:14:39 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 6/6 met or waived |
| Required checks | 100% | 6/6 passed |

## Goal

Token thiết kế, thành phần dùng chung và bảng phân trang theo hướng mockup; bảng di chuyển đọc được và bỏ chọn được (F7, F8, F17, F21).

## Non-goals

- Không đổi bố cục riêng của màn Phân loại và Trùng lặp (task sau).
- Không thêm thư viện UI.

## Relevant paths

- `crates/core/src/mover`
- `ui/src/App.tsx`
- `ui/src/screens/MovePanel.tsx`
- `ui/src/styles.css`
- `ui/src/ui`

## Relevant specs

- `.harnix/spec/guides/common.md`

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `CHANGELOG.md` | modified | +7 / -0 |
| `Cargo.lock` | modified | +2 / -2 |
| `crates/core/Cargo.toml` | modified | +1 / -1 |
| `crates/core/src/mover/apply.rs` | modified | +16 / -0 |
| `crates/core/src/mover/undo.rs` | modified | +25 / -0 |
| `crates/core/src/store.rs` | modified | +14 / -1 |
| `crates/core/tests/mover.rs` | modified | +27 / -0 |
| `src-tauri/Cargo.toml` | modified | +1 / -1 |
| `src-tauri/tauri.conf.json` | modified | +1 / -1 |
| `tools/e2e/ui_harness.mjs` | modified | +1 / -1 |
| `tools/e2e/ui_layout.mjs` | added | - |
| `ui/package-lock.json` | modified | +2 / -2 |
| `ui/package.json` | modified | +1 / -1 |
| `ui/src/App.tsx` | modified | +17 / -15 |
| `ui/src/format.ts` | modified | +11 / -0 |
| `ui/src/screens/MovePanel.tsx` | modified | +71 / -45 |
| `ui/src/screens/PlanScreen.tsx` | modified | +10 / -20 |
| `ui/src/screens/RenameScreen.tsx` | modified | +27 / -37 |
| `ui/src/strings.ts` | modified | +11 / -5 |
| `ui/src/styles.css` | modified | +9 / -1 |
| `ui/src/ui/DataTable.tsx` | added | - |
| `ui/src/ui/Pager.tsx` | added | - |
| `ui/tests/datatable.test.tsx` | added | - |
| `ui/tests/organize.test.tsx` | modified | +34 / -1 |
| `ui/tests/uifixes.test.tsx` | modified | +13 / -15 |

## Acceptance criteria

- [x] `ac-1` (met): Màu, khoảng cách, bo góc, cỡ chữ lấy từ biến trong `styles.css`; không còn mã màu viết cứng ngoài khối khai báo biến.
- [x] `ac-2` (met): Ở cửa sổ 900 và 1180 px, cả giao diện tối và sáng, các màn Quét, Đổi tên, xem trước Di chuyển, Kế hoạch, Lịch sử và Cài đặt không cuộn ngang, và điều hướng nhóm thành Chuẩn bị, Dọn dẹp, Hệ thống (màn Phân loại và Trùng lặp thuộc hai task sau).
- [x] `ac-3` (met): Bảng xem trước di chuyển: mỗi dòng hiện tên, thư mục đang ở và thư mục đích đọc được trên tối đa 3 dòng chữ; lọc được dòng bị chặn kèm lý do.
- [x] `ac-4` (met): Bỏ chọn một dòng trong xem trước thì file đó không bị di chuyển.
- [x] `ac-5` (met): Hoàn tác di chuyển xóa các thư mục rỗng do chính lô đó tạo và không xóa thư mục nào khác.
- [x] `ac-6` (met): Đổi tên và Kế hoạch dùng cùng thành phần bảng; chọn dòng được giữ khi chuyển trang.

## Required checks

- [x] `chk-1` (focused): Test UI: bảng dùng chung, bỏ chọn, phân trang — pass (2026-12-22 22:11:48 +07:00)
- [x] `chk-2` (focused): Test core: dọn thư mục rỗng khi hoàn tác — pass (2026-12-22 22:12:01 +07:00)
- [x] `chk-3` (focused): Chạy app thật: đo cuộn ngang, chiều cao dòng, chụp ảnh tối và sáng — pass (2026-12-22 22:12:30 +07:00)
- [x] `chk-suite` (full): Toàn bộ test Rust — pass (2026-12-22 22:13:35 +07:00)
- [x] `chk-ui` (full): Toàn bộ test UI và kiểm tra kiểu — pass (2026-12-22 22:13:55 +07:00)
- [x] `chk-lint` (full): Clippy và định dạng — pass (2026-12-22 22:14:06 +07:00)

## Evidence

- `chk-1` — pass (2026-12-22 22:11:48 +07:00): npm --prefix ui run test -- tests/uifixes.test.tsx tests/rename.test.tsx tests/screens.test.tsx tests/selection.test.ts tests/theme.test.tsx — exit 0
- `chk-2` — pass (2026-12-22 22:12:01 +07:00): cargo test -p bo_core --test mover --test move_service — exit 0
- `chk-3` — pass (2026-12-22 22:12:30 +07:00): node tools/e2e/ui_layout.mjs — exit 0
- `chk-suite` — pass (2026-12-22 22:13:35 +07:00): cargo test — exit 0
- `chk-ui` — pass (2026-12-22 22:13:55 +07:00): bash -c npm --prefix ui run test && npm --prefix ui run build — exit 0
- `chk-lint` — pass (2026-12-22 22:14:06 +07:00): bash -c cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check — exit 0
