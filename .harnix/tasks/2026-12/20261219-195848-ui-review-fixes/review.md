# Sửa giao diện: khóa sau apply lỗi, giữ trạng thái màn, nút Hoàn tác, test ổn định

- **ID:** 20261219-195848-ui-review-fixes
- **Mode:** full
- **Epic:** 20261219-195846-review-explore-fixes
- **Status:** completed/finishing
- **Created:** 2026-12-19 19:58:48 +07:00
- **Updated:** 2026-12-19 20:22:31 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 6/6 met or waived |
| Required checks | 100% | 5/5 passed |

## Goal

Sửa giao diện: khóa sau apply lỗi, giữ trạng thái màn, nút Hoàn tác, test ổn định

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `CHANGELOG.md` | modified | +10 / -0 |
| `crates/core/src/bin/bo-cli.rs` | modified | +9 / -1 |
| `crates/core/src/executor.rs` | modified | +40 / -6 |
| `crates/core/src/hasher.rs` | modified | +23 / -0 |
| `crates/core/src/lib.rs` | modified | +2 / -0 |
| `crates/core/src/mover/names.rs` | modified | +10 / -0 |
| `crates/core/src/mover/plan.rs` | modified | +1 / -1 |
| `crates/core/src/mover/undo.rs` | modified | +3 / -0 |
| `crates/core/src/scanner.rs` | modified | +5 / -23 |
| `crates/core/src/scanner_roots.rs` | modified | +140 / -32 |
| `crates/core/src/service/mod.rs` | modified | +10 / -2 |
| `crates/core/src/service_move.rs` | modified | +12 / -33 |
| `crates/core/src/service_new.rs` | modified | +1 / -1 |
| `crates/core/src/service_roots.rs` | added | - |
| `crates/core/src/sysdirs.rs` | added | - |
| `crates/core/tests/review_apply_fixes.rs` | added | - |
| `crates/core/tests/review_fixes.rs` | added | - |
| `crates/core/tests/scan_hardening.rs` | modified | +27 / -11 |
| `src-tauri/src/core.rs` | modified | +20 / -7 |
| `src-tauri/src/lib.rs` | modified | +15 / -3 |
| `src-tauri/tests/core.rs` | modified | +50 / -0 |
| `ui/src/App.tsx` | modified | +7 / -4 |
| `ui/src/api.ts` | modified | +7 / -0 |
| `ui/src/mockApi.ts` | modified | +12 / -0 |
| `ui/src/screens/ClusterPanel.tsx` | modified | +6 / -1 |
| `ui/src/screens/MovePanel.tsx` | modified | +1 / -1 |
| `ui/src/screens/OrganizeScreen.tsx` | modified | +12 / -1 |
| `ui/src/screens/PlanScreen.tsx` | modified | +23 / -5 |
| `ui/src/screens/RenameScreen.tsx` | modified | +7 / -2 |
| `ui/src/screens/RootsPanel.tsx` | added | - |
| `ui/src/screens/SettingsScreen.tsx` | modified | +5 / -1 |
| `ui/src/screens/SimilarScreen.tsx` | modified | +6 / -1 |
| `ui/src/strings.ts` | modified | +14 / -1 |
| `ui/src/types.ts` | modified | +8 / -0 |
| `ui/src/useStale.ts` | added | - |
| `ui/tests/fakes.ts` | modified | +2 / -0 |
| `ui/tests/polish.test.tsx` | modified | +2 / -2 |
| `ui/tests/review-ui.test.tsx` | added | - |
| `ui/tests/roots.test.tsx` | added | - |
| `ui/tests/screens.test.tsx` | modified | +2 / -0 |
| `ui/tests/similar.test.tsx` | modified | +4 / -1 |
| `ui/tests/theme.test.tsx` | modified | +2 / -2 |

## Acceptance criteria

- [x] `ac-1` (met): R4: khi `apply` bị từ chối trước khi chạy (mã lỗi `scan_running`, `busy` hoặc `bad_*`), giao diện KHÔNG khóa danh sách, KHÔNG đặt `needsRescan` và giữ nguyên các dấu chọn thủ công; chỉ khóa và buộc quét lại khi lỗi có thể đã làm đổi file. Test dùng `makeApi` trả `scan_running` ở `apply` rồi khẳng định ô tích vẫn bấm được và lựa chọn còn nguyên.
- [x] `ac-2` (met): R5: `dataVersion`/`planVersion` không còn remount màn đang chạy hoặc đang có kết quả: màn ẩn được đánh dấu cần tải lại và chỉ tải khi mở; không tăng `planVersion` khi màn Kế hoạch đang có `result`; màn chưa mở hoặc đang ẩn không gọi `similar_groups`. Test: lưu Cài đặt giữa lúc đang áp dụng ở Phân loại hoặc Đổi tên không làm mất kết quả, nút Hoàn tác và nút Hủy; watcher quét xong khi màn Kế hoạch có kết quả không xóa bảng kết quả.
- [x] `ac-3` (met): R7: nút Hoàn tác trong kết quả áp dụng (PlanScreen, MovePanel và màn tương tự như Đổi tên) bị ẩn khi `done = 0` (lô `nothing_done`); vẫn hiện khi có file xong.
- [x] `ac-4` (met): R6 (giao diện): Cài đặt liệt kê thư mục gốc (`listRoots`) kèm trạng thái offline; gốc offline có nút "Quên thư mục này" mở Modal xác nhận (nói rõ chỉ xóa dữ liệu trong ứng dụng, không xóa file trên đĩa), xác nhận thì gọi `forgetRoot` rồi tải lại danh sách và nhóm trùng; gốc online không có nút; lỗi `root_online` hiện cạnh điều khiển. Chuỗi nằm trong `strings.ts`.
- [x] `ac-5` (met): R12 (giao diện): test `unsubscribes the system listener on unmount` dùng `waitFor` nên không còn phụ thuộc thời điểm `useEffect`; chạy lặp 5 lần liên tiếp đều xanh.
- [x] `ac-6` (met): Không hồi quy: toàn bộ test giao diện, build Vite và test hợp đồng đều xanh.

## Required checks

- [x] `check-1` (focused): Test luồng: apply bị từ chối, giữ trạng thái màn, nút Hoàn tác (ac-1,2,3) — pass (2026-12-19 20:21:41 +07:00)
- [x] `check-2` (focused): Test Cài đặt: danh sách gốc và Quên thư mục (ac-4) — pass (2026-12-19 20:21:48 +07:00)
- [x] `check-3` (focused): Test theme ổn định (ac-5) — pass (2026-12-19 20:21:54 +07:00)
- [x] `check-4` (focused): Build Vite và kiểm kiểu (ac-6) — pass (2026-12-19 20:21:59 +07:00)
- [x] `check-5` (full): Toàn bộ test giao diện (ac-6) — pass (2026-12-19 20:22:18 +07:00)

## Decisions

- **d-dirty-screens** — Màn ẩn không remount bằng key; dùng cờ 'cần tải lại' tải khi màn được mở
  - _Why:_ Remount bằng key làm mất kết quả đang chạy; tải khi mở tránh gọi similar_groups cho màn không ai nhìn
- **d-apply-failure-class** — Lỗi apply chia hai nhóm: bị từ chối trước khi chạy (scan_running, busy, bad_*) không khóa; còn lại khóa và buộc quét lại
  - _Why:_ An toàn: lỗi không rõ vẫn khóa để tránh dùng danh sách cũ

## Evidence

- `check-1` — pass (2026-12-19 20:21:41 +07:00): npm test -- review-ui — exit 0
- `check-2` — pass (2026-12-19 20:21:48 +07:00): npm test -- roots — exit 0
- `check-3` — pass (2026-12-19 20:21:54 +07:00): npm test -- theme — exit 0
- `check-4` — pass (2026-12-19 20:21:59 +07:00): npm build — exit 0
- `check-5` — pass (2026-12-19 20:22:18 +07:00): npm test — exit 0
