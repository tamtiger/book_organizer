# Thêm nút mở file và mở thư mục trong nhóm trùng

- **ID:** 20261220-123539-open-file-folder-buttons
- **Mode:** full
- **Status:** completed/finishing
- **Created:** 2026-12-20 12:35:39 +07:00
- **Updated:** 2026-12-20 12:46:43 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 3/3 met or waived |
| Required checks | 100% | 5/5 passed |
| Residual risks | 1 | r-association: low |

## Goal

Cho phép người dùng mở trực tiếp từng bản trong nhóm trùng bằng ứng dụng mặc định của Windows và mở thư mục chứa file trong Explorer để kiểm tra trước khi xóa, với backend an toàn chỉ mở file đã quét và còn tồn tại.

## Non-goals

- Không thay đổi thuật toán nhóm trùng hay chọn bản giữ
- Không thêm thư viện UI hoặc dependency mới ngoài windows-sys đã có trong workspace
- Không mở thư mục/file ngoài danh sách đã quét hoặc chứa dấu nháy

## Relevant paths

- `crates/core/src/service/mod.rs`
- `src-tauri/Cargo.toml`
- `src-tauri/src/core.rs`
- `src-tauri/src/lib.rs`
- `src-tauri/tests/core.rs`
- `ui/src/api.ts`
- `ui/src/mockApi.ts`
- `ui/src/screens/GroupsScreen.tsx`
- `ui/src/strings.ts`
- `ui/src/styles.css`
- `ui/tests/fakes.ts`
- `ui/tests/screens.test.tsx`

## Relevant specs

- `.harnix/spec/guides/common.md`

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `Cargo.lock` | modified | +1 / -0 |
| `src-tauri/Cargo.toml` | modified | +1 / -0 |
| `src-tauri/src/core.rs` | modified | +39 / -0 |
| `src-tauri/src/lib.rs` | modified | +6 / -0 |
| `src-tauri/tests/core.rs` | modified | +61 / -0 |
| `ui/src/api.ts` | modified | +3 / -0 |
| `ui/src/mockApi.ts` | modified | +1 / -0 |
| `ui/src/screens/GroupsScreen.tsx` | modified | +30 / -0 |
| `ui/src/strings.ts` | modified | +2 / -0 |
| `ui/src/styles.css` | modified | +2 / -0 |
| `ui/tests/fakes.ts` | modified | +1 / -0 |
| `ui/tests/screens.test.tsx` | modified | +19 / -1 |

## Acceptance criteria

- [x] `ac-1` (met): Mỗi bản trong nhóm trùng có nút Mở file (mở bằng ứng dụng mặc định Windows) và nút Mở thư mục (mở Explorer chọn file); thao tác gọi đúng đường dẫn của bản đó, lỗi hiển thị qua banner lỗi chung, không ảnh hưởng checkbox/chọn bản giữ hay nút áp dụng trang.
- [x] `ac-2` (met): Backend Tauri có lệnh open_file chỉ mở file đã có trong chỉ mục và còn tồn tại (qua kiểm tra reveal_target), dùng ShellExecuteW trực tiếp không qua shell; UI Api có openFile, mock/fake cập nhật; có test Rust cho trường hợp hợp lệ, không có trong chỉ mục, file đã mất và chặn dấu nháy.
- [x] `ac-3` (met): Toàn bộ test Rust, test giao diện, build TypeScript/Vite và ảnh chụp 1280x800/900x600 cả hai theme đều pass, không tràn ngang và giữ trợ năng.

## Required checks

- [x] `check-core` (focused): Test Tauri Core cho open_file và reveal — pass (2026-12-20 12:39:37 +07:00)
- [x] `check-ui-tests` (focused): Test giao diện nút mở file/folder và hợp đồng — pass (2026-12-20 12:39:55 +07:00)
- [x] `check-ui-build` (focused): Build TypeScript và Vite — pass (2026-12-20 12:40:00 +07:00)
- [x] `check-capture` (focused): Chụp ảnh kiểm chứng giao diện — pass (2026-12-20 12:40:36 +07:00)
- [x] `check-suite` (full): Toàn bộ test Rust workspace — pass (2026-12-20 12:41:52 +07:00)

## Decisions

- **d-open-shellexecute** — Mở file bằng ShellExecuteW trực tiếp từ Rust (windows-sys), kiểm tra đường dẫn qua reveal_target trước; mở thư mục dùng lệnh reveal sẵn có của Explorer
  - _Why:_ Không đi qua shell nên tránh injection; dùng lại kiểm tra file đã quét/còn tồn tại và test injectable launch

## Residual risks

- **r-association** (low) — File không có ứng dụng liên kết trong Windows sẽ báo lỗi open_failed; UI hiển thị banner lỗi chung

## Evidence

- `check-core` — pass (2026-12-20 12:39:37 +07:00): cargo test -p bo_app --test core — exit 0
- `check-ui-tests` — pass (2026-12-20 12:39:55 +07:00): npm test -- groups screens contract — exit 0
- `check-ui-build` — pass (2026-12-20 12:40:00 +07:00): npm build — exit 0
- `check-capture` — pass (2026-12-20 12:40:36 +07:00): node .harnix/tmp/ui-check/capture.mjs — exit 0
- `check-suite` — pass (2026-12-20 12:41:52 +07:00): cargo test — exit 0
