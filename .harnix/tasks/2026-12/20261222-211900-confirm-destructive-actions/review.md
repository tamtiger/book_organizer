# Hỏi xác nhận trước mọi thao tác xóa

- **ID:** 20261222-211900-confirm-destructive-actions
- **Mode:** full
- **Epic:** 20261222-211848-ui-test-roadmap
- **Status:** completed/finishing
- **Created:** 2026-12-22 21:18:48 +07:00
- **Updated:** 2026-12-22 21:39:03 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 5/5 met or waived |
| Required checks | 100% | 5/5 passed |
| Residual risks | 1 | risk-mock-drift: medium |

## Goal

Xóa chủ đề, bỏ thư mục khỏi phân loại và xóa bộ quy tắc chỉ chạy sau khi người dùng đồng ý; đổi tên chủ đề dùng hộp thoại của app (phát hiện F1).

## Non-goals

- Không thêm quyền dialog mới cho webview.
- Không thêm hoàn tác cho xóa chủ đề.

## Relevant paths

- `tools/e2e`
- `ui/src/Modal.tsx`
- `ui/src/screens/OrganizeScreen.tsx`
- `ui/src/screens/RenameScreen.tsx`
- `ui/tests`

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
| `crates/core/src/classify.rs` | modified | +8 / -5 |
| `crates/core/src/keep.rs` | modified | +13 / -14 |
| `crates/core/src/scanner.rs` | modified | +1 / -1 |
| `crates/core/src/service_classify/topics.rs` | modified | +13 / -18 |
| `src-tauri/Cargo.toml` | modified | +1 / -1 |
| `src-tauri/tauri.conf.json` | modified | +1 / -1 |
| `tools/e2e/ui_confirm.mjs` | added | - |
| `tools/e2e/ui_harness.mjs` | added | - |
| `ui/package-lock.json` | modified | +2 / -2 |
| `ui/package.json` | modified | +1 / -1 |
| `ui/src/ConfirmDialog.tsx` | added | - |
| `ui/src/screens/OrganizeScreen.tsx` | modified | +46 / -23 |
| `ui/src/screens/RenameScreen.tsx` | modified | +6 / -2 |
| `ui/src/strings.ts` | modified | +6 / -1 |
| `ui/src/styles.css` | modified | +1 / -0 |
| `ui/tests/confirm.test.tsx` | added | - |
| `ui/tests/organize.test.tsx` | modified | +26 / -6 |
| `ui/tests/rename.test.tsx` | modified | +4 / -2 |

## Acceptance criteria

- [x] `ac-1` (met): Bấm × ở một chủ đề mở hộp thoại nêu tên chủ đề và số sách sẽ mất gán; chọn Hủy hoặc nhấn Escape thì chủ đề và các gán còn nguyên; chỉ khi chọn Xóa thì chủ đề mới bị xóa.
- [x] `ac-2` (met): Bấm "Bỏ thư mục" mở hộp thoại nêu đường dẫn thư mục; Hủy thì không file nào bị ẩn.
- [x] `ac-3` (met): Bấm "Xóa bộ" mở hộp thoại nêu tên bộ quy tắc; Hủy thì bộ quy tắc còn nguyên.
- [x] `ac-4` (met): Đổi tên chủ đề dùng hộp thoại của app có ô nhập điền sẵn tên cũ; Hủy giữ tên cũ; mã trong `ui/src` không còn gọi `window.confirm` hay `window.prompt`.
- [x] `ac-5` (met): Trên app Tauri thật, ba thao tác xóa với lựa chọn Hủy không làm đổi dữ liệu và console không có lỗi `dialog.message not allowed`.

## Required checks

- [x] `chk-1` (focused): Test UI: hộp thoại chặn thao tác khi Hủy, cấm window.confirm/prompt — pass (2026-12-22 21:36:27 +07:00)
- [x] `chk-2` (focused): Chạy app thật qua CDP: Hủy không xóa gì — pass (2026-12-22 21:36:56 +07:00)
- [x] `chk-suite` (full): Toàn bộ test Rust — pass (2026-12-22 21:38:05 +07:00)
- [x] `chk-ui` (full): Toàn bộ test UI và kiểm tra kiểu — pass (2026-12-22 21:38:26 +07:00)
- [x] `chk-lint` (full): Clippy và định dạng — pass (2026-12-22 21:38:37 +07:00)

## Decisions

- **dec-direction-a** — Màn Phân loại theo hướng A, thêm nút "Đúng" của hướng B.
  - _Why:_ Người dùng chọn theo đề xuất ngày 2026-12-22.
- **dec-full-roadmap** — Lập kế hoạch cho cả lộ trình thành một epic 9 task, làm tuần tự.
  - _Why:_ Người dùng yêu cầu lên plan toàn bộ; mỗi task khác module, check hoặc rủi ro nên không gộp thêm.

## Residual risks

- **risk-mock-drift** (medium) — Test UI mock hộp thoại khác app thật nên xanh giả; dấu hiệu sớm: test đạt mà ui_confirm.mjs trên app thật vẫn xóa; giảm bằng chk-2 chạy app thật; dừng và lập lại kế hoạch nếu không điều khiển được app thật.

## Evidence

- `chk-1` — pass (2026-12-22 21:36:27 +07:00): npm --prefix ui run test -- tests/confirm.test.tsx tests/organize.test.tsx tests/rename.test.tsx — exit 0
- `chk-2` — pass (2026-12-22 21:36:56 +07:00): node tools/e2e/ui_confirm.mjs — exit 0
- `chk-suite` — pass (2026-12-22 21:38:05 +07:00): cargo test — exit 0
- `chk-ui` — pass (2026-12-22 21:38:26 +07:00): bash -c npm --prefix ui run test && npm --prefix ui run build — exit 0
- `chk-lint` — pass (2026-12-22 21:38:37 +07:00): bash -c cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check — exit 0
