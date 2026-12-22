# Sửa lỗi phát hiện khi review epic

- **ID:** 20261222-230013-review-fixes
- **Mode:** lite
- **Epic:** 20261222-211848-ui-test-roadmap
- **Status:** completed/finishing
- **Created:** 2026-12-22 23:00:13 +07:00
- **Updated:** 2026-12-22 23:08:18 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 4/4 met or waived |
| Required checks | 100% | 5/5 passed |

## Goal

Sửa các lỗi review toàn epic tìm ra, mỗi lỗi có test hồi quy.

## Non-goals

- Không đổi hành vi giữ lựa chọn khi đổi bộ lọc.

## Relevant paths

- `crates/core/src`
- `crates/core/tests`
- `ui/src`
- `ui/tests`

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `CHANGELOG.md` | modified | +6 / -0 |
| `crates/core/src/bookmeta.rs` | modified | +1 / -1 |
| `crates/core/src/mover/undo.rs` | modified | +2 / -2 |
| `crates/core/src/service/mod.rs` | modified | +5 / -1 |
| `crates/core/src/service_classify/topics/assign.rs` | modified | +7 / -0 |
| `crates/core/tests/service.rs` | modified | +2 / -0 |
| `crates/core/tests/suggestions.rs` | modified | +48 / -0 |
| `tools/e2e/ui_layout.mjs` | modified | +12 / -1 |
| `ui/src/screens/ScanScreen.tsx` | modified | +2 / -1 |
| `ui/src/styles.css` | modified | +1 / -1 |
| `ui/tests/screens.test.tsx` | modified | +16 / -0 |

## Acceptance criteria

- [x] `ac-1` (met): Hoàn tác "gán gợi ý" không xóa thẻ mà người dùng đã tự gắn lại sau đó.
- [x] `ac-2` (met): Lịch sử và hộp thoại hoàn tác đếm đúng số file của lô đổi tên có hoán đổi (không tính tên tạm).
- [x] `ac-3` (met): Chữ gõ thêm ở ô thư mục trong lúc đang kiểm đường dẫn không bị xóa.
- [x] `ac-4` (met): Tên file rất dài không làm màn Đổi tên cuộn ngang ở 900 và 1180 px.

## Required checks

- [x] `chk-1` (focused): Test core — pass (2026-12-22 23:06:06 +07:00)
- [x] `chk-suite` (full): Toàn bộ test Rust — pass (2026-12-22 23:06:56 +07:00)
- [x] `chk-ui` (focused): Test UI và kiểu — pass (2026-12-22 23:06:25 +07:00)
- [x] `chk-lint` (focused): Clippy và định dạng — pass (2026-12-22 23:06:36 +07:00)
- [x] `chk-e2e` (full): Chạy mọi kịch bản app thật — pass (2026-12-22 23:08:08 +07:00)

## Evidence

- `chk-1` — pass (2026-12-22 23:06:06 +07:00): cargo test -p bo_core --test suggestions --test rename_apply --test service — exit 0
- `chk-ui` — pass (2026-12-22 23:06:25 +07:00): bash -c npm --prefix ui run test && npm --prefix ui run build — exit 0
- `chk-lint` — pass (2026-12-22 23:06:36 +07:00): bash -c cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check — exit 0
- `chk-suite` — pass (2026-12-22 23:06:56 +07:00): cargo test — exit 0
- skipped (2026-12-22 23:07:09 +07:00): Task contract revised at persisted replan: Kiểm lại toàn bộ trên app thật sau khi sửa
- skipped (2026-12-22 23:07:10 +07:00): Task contract revised at persisted replan: Phát hiện khi chạy thử trên thư viện thật
- `chk-e2e` — pass (2026-12-22 23:08:08 +07:00): node tools/e2e/ui_all.mjs — exit 0
