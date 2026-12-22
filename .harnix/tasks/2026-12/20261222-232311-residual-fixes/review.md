# Sửa các tồn đọng sau epic: lựa chọn, nghi trùng, từ khóa và tốc độ

- **ID:** 20261222-232311-residual-fixes
- **Mode:** lite
- **Epic:** 20261222-211848-ui-test-roadmap
- **Status:** completed/finishing
- **Created:** 2026-12-22 23:23:11 +07:00
- **Updated:** 2026-12-22 23:47:58 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 5/5 met or waived |
| Required checks | 100% | 4/4 passed |

## Goal

Sửa bốn tồn đọng người dùng yêu cầu sau khi review epic.

## Non-goals

- Không đổi quy tắc chọn sẵn file để xóa ở nhóm Giống hệt.
- Không đổi schema.

## Relevant paths

- `crates/core/src`
- `crates/core/tests`
- `src-tauri/src`
- `tools/e2e`
- `ui/src`
- `ui/tests`

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `CHANGELOG.md` | modified | +5 / -0 |
| `crates/core/src/classify.rs` | modified | +44 / -2 |
| `crates/core/src/mover/plan.rs` | modified | +47 / -30 |
| `crates/core/src/normalize.rs` | modified | +18 / -0 |
| `crates/core/src/service/mod.rs` | modified | +1 / -1 |
| `crates/core/src/service_classify/mod.rs` | modified | +7 / -0 |
| `crates/core/src/service_classify/suggest.rs` | modified | +19 / -0 |
| `crates/core/src/service_rename.rs` | modified | +19 / -18 |
| `crates/core/src/similar.rs` | modified | +67 / -15 |
| `crates/core/tests/classify.rs` | modified | +9 / -0 |
| `crates/core/tests/similar.rs` | modified | +67 / -0 |
| `crates/core/tests/suggestions.rs` | modified | +19 / -0 |
| `src-tauri/src/core.rs` | modified | +10 / -5 |
| `src-tauri/src/lib.rs` | modified | +11 / -5 |
| `ui/src/api.ts` | modified | +4 / -0 |
| `ui/src/mockApi.ts` | modified | +8 / -0 |
| `ui/src/screens/OrganizeScreen.tsx` | modified | +10 / -12 |
| `ui/src/screens/RenameScreen.tsx` | modified | +1 / -6 |
| `ui/src/types.ts` | modified | +5 / -0 |
| `ui/tests/commands.test.ts` | modified | +3 / -1 |
| `ui/tests/fakes.ts` | modified | +7 / -2 |
| `ui/tests/organize.test.tsx` | modified | +22 / -2 |
| `ui/tests/rename.test.tsx` | modified | +2 / -1 |
| `ui/tests/screens.test.tsx` | modified | +1 / -0 |

## Acceptance criteria

- [x] `ac-1` (met): Đổi bộ lọc, chủ đề hoặc tab ở Phân loại thì bỏ chọn hết; "Chọn tất cả" trả về sau khi đã đổi bộ lọc bị bỏ qua.
- [x] `ac-2` (met): Hai tên mà mỗi bên có từ riêng (như thực đơn cho hai bệnh khác nhau) không bị gom vào Nghi trùng.
- [x] `ac-3` (met): Từ khóa một âm tiết có dấu khớp lại tên không dấu khi nằm trong cụm quen thuộc ("Toan cao cap"), còn "Toan Tap", "Tra Loi", "Do Dang" vẫn không khớp.
- [x] `ac-4` (met): Hai tên chỉ khác ở số thừa một bên ("Harry Potter 3 tap 1" và "Harry Potter tap 1") được gom để xem; khác tập vẫn không gom; chọn sẵn ở nhóm Giống hệt không đổi.
- [x] `ac-5` (met): "Chọn tất cả" và xem trước đổi tên trên thư viện thật nhanh hơn rõ rệt so với 5,4 giây và 2,9 giây đo trước khi sửa.

## Required checks

- [x] `chk-suite` (full): Toàn bộ test Rust — pass (2026-12-22 23:46:22 +07:00)
- [x] `chk-ui` (focused): Test UI và kiểu — pass (2026-12-22 23:45:22 +07:00)
- [x] `chk-e2e` (full): Mọi kịch bản app thật — pass (2026-12-22 23:47:42 +07:00)
- [x] `chk-lint` (focused): Clippy và định dạng — pass (2026-12-22 23:45:03 +07:00)

## Evidence

- `chk-ui` — pass (2026-12-22 23:45:22 +07:00): bash -c npm --prefix ui run test && npm --prefix ui run build — exit 0 _(1 earlier rerun not shown; see task.json for full history)_
- `chk-lint` — pass (2026-12-22 23:45:03 +07:00): bash -c cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check — exit 0 _(1 earlier rerun not shown; see task.json for full history)_
- `chk-suite` — pass (2026-12-22 23:46:22 +07:00): cargo test — exit 0 _(1 earlier rerun not shown; see task.json for full history)_
- `chk-e2e` — pass (2026-12-22 23:47:42 +07:00): node tools/e2e/ui_all.mjs — exit 0 _(1 earlier rerun not shown; see task.json for full history)_
