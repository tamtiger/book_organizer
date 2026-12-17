# Sửa sự kiện quét và lựa chọn giao diện

- **ID:** 20261217-224404-shell-followups
- **Mode:** full
- **Epic:** 20261217-224402-review-v1-followups
- **Status:** completed/finishing
- **Created:** 2026-12-17 22:44:04 +07:00
- **Updated:** 2026-12-18 00:09:44 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 3/3 met or waived |
| Required checks | 100% | 5/5 passed |

## Goal

Sửa F3 (khe hở sự kiện quét), F7 (mergeSelection) và dịch trạng thái lô mới ở UI, mỗi mục có test hồi quy.

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `CHANGELOG.md` | modified | +3 / -0 |
| `src-tauri/src/core.rs` | modified | +18 / -4 |
| `src-tauri/tests/core.rs` | modified | +60 / -0 |
| `ui/src/App.tsx` | modified | +11 / -8 |
| `ui/src/screens/HistoryScreen.tsx` | modified | +1 / -1 |
| `ui/src/screens/ScanScreen.tsx` | modified | +10 / -2 |
| `ui/src/screens/SettingsScreen.tsx` | modified | +17 / -4 |
| `ui/src/strings.ts` | modified | +1 / -0 |
| `ui/src/types.ts` | modified | +1 / -0 |
| `ui/tests/screens.test.tsx` | modified | +11 / -0 |
| `ui/tests/uifixes.test.tsx` | modified | +72 / -0 |

## Acceptance criteria

- [x] `ac-1` (met): F3: giữa lúc một lần quét kết thúc, một scan_start từ luồng khác không thể chen vào trước khi sự kiện kết thúc của lần cũ được phát: thứ tự quan sát luôn là mọi sự kiện của lần 1, rồi Finished/Failed của lần 1, rồi mới tới sự kiện của lần 2; apply gọi ngay trong lúc nhận Finished vẫn không bị từ chối scan_running (giữ hành vi M3).
- [x] `ac-2` (met): F7: chỉ lượt quét do watcher kết thúc mới giữ dấu chọn xóa cũ của người dùng; quét thủ công và đổi luật giữ file áp lại lựa chọn mặc định cho mọi nhóm.
- [x] `ac-3` (met): Lịch sử hiển thị trạng thái lô cancelled bằng nhãn tiếng Việt trong strings.ts, cho phép hoàn tác lô cancelled, và chỉ hiện cảnh báo dở dang cho lô interrupted.

## Required checks

- [x] `check-suite` (full): Toàn bộ test dự án — pass (2026-12-18 00:09:30 +07:00)
- [x] `chk-tauri` (focused): Test lớp Tauri — pass (2026-12-18 00:08:56 +07:00)
- [x] `chk-ui` (focused): Test UI vitest — pass (2026-12-18 00:09:09 +07:00)
- [x] `chk-build` (full): tsc và vite build — pass (2026-12-18 00:09:32 +07:00)
- [x] `chk-lint` (full): Clippy sạch — pass (2026-12-18 00:09:35 +07:00)

## Evidence

- `chk-tauri` — pass (2026-12-18 00:08:56 +07:00): cargo test -p bo_app — exit 0
- `chk-ui` — pass (2026-12-18 00:09:09 +07:00): npm test — exit 0
- `check-suite` — pass (2026-12-18 00:09:30 +07:00): cargo test — exit 0
- `chk-build` — pass (2026-12-18 00:09:32 +07:00): npm build — exit 0
- `chk-lint` — pass (2026-12-18 00:09:35 +07:00): cargo clippy --workspace --all-targets -- -D warnings — exit 0
