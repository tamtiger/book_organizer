# Sửa phát hiện review 2: lối thoát màn kết quả Kế hoạch và chỉ xóa dòng khi NotFound

- **ID:** 20261219-202555-review2-fixes
- **Mode:** lite
- **Epic:** 20261219-195846-review-explore-fixes
- **Status:** completed/finishing
- **Created:** 2026-12-19 20:25:55 +07:00
- **Updated:** 2026-12-19 20:27:45 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 3/3 met or waived |
| Required checks | 100% | 6/6 passed |

## Goal

Sửa lỗi cao và mục 3 của review thứ hai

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
| `crates/core/src/scanner_roots.rs` | modified | +144 / -32 |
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
| `ui/src/screens/PlanScreen.tsx` | modified | +39 / -5 |
| `ui/src/screens/RenameScreen.tsx` | modified | +7 / -2 |
| `ui/src/screens/RootsPanel.tsx` | added | - |
| `ui/src/screens/SettingsScreen.tsx` | modified | +5 / -1 |
| `ui/src/screens/SimilarScreen.tsx` | modified | +6 / -1 |
| `ui/src/strings.ts` | modified | +15 / -1 |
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

- [x] `ac-1` (met): Màn kết quả của Kế hoạch có nút "Kế hoạch mới" đưa về lập kế hoạch từ dấu chọn hiện tại, không còn kẹt ở màn kết quả.
- [x] `ac-2` (met): keep_filtered chỉ bỏ dòng ngoài bộ lọc khi file thật sự NotFound; lỗi đọc khác giữ dòng và dữ liệu người dùng.
- [x] `ac-3` (met): Toàn bộ test Rust, clippy, rustfmt và test giao diện vẫn sạch.

## Required checks

- [x] `check-suite` (full): Toàn bộ test của dự án phải xanh — pass (2026-12-19 20:27:22 +07:00)
- [x] `check-ui` (focused): Test giao diện: lối thoát màn kết quả — pass (2026-12-19 20:26:22 +07:00)
- [x] `check-ui-full` (full): Toàn bộ test giao diện — pass (2026-12-19 20:27:38 +07:00)
- [x] `check-core` (focused): Test lõi: giữ dòng khi lỗi đọc không phải NotFound — pass (2026-12-19 20:26:27 +07:00)
- [x] `check-clippy` (focused): clippy — pass (2026-12-19 20:26:33 +07:00)
- [x] `check-fmt` (focused): rustfmt — pass (2026-12-19 20:26:35 +07:00)

## Evidence

- `check-ui` — pass (2026-12-19 20:26:22 +07:00): npm test -- review-ui — exit 0
- `check-core` — pass (2026-12-19 20:26:27 +07:00): cargo test -p bo_core --test review_fixes — exit 0
- `check-clippy` — pass (2026-12-19 20:26:33 +07:00): cargo clippy --workspace --all-targets -- -D warnings — exit 0
- `check-fmt` — pass (2026-12-19 20:26:35 +07:00): cargo fmt --all --check — exit 0
- `check-suite` — pass (2026-12-19 20:27:22 +07:00): cargo test — exit 0
- `check-ui-full` — pass (2026-12-19 20:27:38 +07:00): npm test — exit 0
