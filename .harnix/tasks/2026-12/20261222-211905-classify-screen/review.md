# Màn Phân loại mới theo hướng A

- **ID:** 20261222-211905-classify-screen
- **Mode:** full
- **Epic:** 20261222-211848-ui-test-roadmap
- **Status:** completed/finishing
- **Created:** 2026-12-22 21:18:48 +07:00
- **Updated:** 2026-12-22 22:21:57 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 5/5 met or waived |
| Required checks | 100% | 5/5 passed |

## Goal

Màn Phân loại ba cột (cây chủ đề, bảng sách, chi tiết) với nút "Đúng" để nhận gợi ý từng cuốn; tách component lớn (F7, F14).

## Non-goals

- Không đổi thuật toán phân loại.
- Không làm chế độ duyệt dạng thẻ (hướng B).

## Relevant paths

- `ui/src/screens/OrganizeScreen.tsx`
- `ui/src/screens/organize`
- `ui/src/ui`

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
| `src-tauri/Cargo.toml` | modified | +1 / -1 |
| `src-tauri/tauri.conf.json` | modified | +1 / -1 |
| `tools/e2e/ui_organize.mjs` | added | - |
| `ui/package-lock.json` | modified | +2 / -2 |
| `ui/package.json` | modified | +1 / -1 |
| `ui/src/screens/OrganizeScreen.tsx` | modified | +143 / -373 |
| `ui/src/screens/organize/ActionBar.tsx` | added | - |
| `ui/src/screens/organize/BookList.tsx` | added | - |
| `ui/src/screens/organize/DetailPane.tsx` | added | - |
| `ui/src/screens/organize/TopicTree.tsx` | added | - |
| `ui/src/screens/organize/topics.tsx` | added | - |
| `ui/src/screens/organize/useSuggestions.ts` | added | - |
| `ui/src/strings.ts` | modified | +5 / -2 |
| `ui/src/styles.css` | modified | +26 / -24 |
| `ui/src/useMedia.ts` | added | - |
| `ui/tests/organize.test.tsx` | modified | +48 / -9 |
| `ui/tests/polish.test.tsx` | modified | +0 / -1 |
| `ui/tests/review-ui.test.tsx` | modified | +2 / -2 |
| `ui/tests/uifixes.test.tsx` | modified | +3 / -3 |

## Acceptance criteria

- [x] `ac-1` (met): Ở 1180 px thấy đồng thời cây chủ đề thu gọn được, bảng ít nhất 8 sách và khung chi tiết; ở 900 px bảng sách vẫn thấy ngay khi mở màn, cây chủ đề mở bằng nút.
- [x] `ac-2` (met): Sách có gợi ý hiện lý do và nút "Đúng"; bấm thì sách được gán tay với chủ đề đó và chuyển sang dòng kế.
- [x] `ac-3` (met): Bảng phân trang 100 dòng: ở bất kỳ trang nào số dòng trong DOM không quá 100; lựa chọn giữ qua trang.
- [x] `ac-4` (met): Mọi thao tác hiện có (gán, ghi nhớ, gán cả thư mục, thẻ, gỡ gán, loại trừ, khôi phục, nhóm tự động, sách mới, CSV, di chuyển) vẫn làm được.
- [x] `ac-5` (met): Duyệt được danh sách, chọn và nhận gợi ý chỉ bằng bàn phím, có vòng focus nhìn thấy được.

## Required checks

- [x] `chk-1` (focused): Test UI màn Phân loại — pass (2026-12-22 22:19:06 +07:00)
- [x] `chk-2` (focused): Chạy app thật: bố cục, nhận gợi ý, phân trang, bàn phím — pass (2026-12-22 22:19:33 +07:00)
- [x] `chk-suite` (full): Toàn bộ test Rust — pass (2026-12-22 22:20:43 +07:00)
- [x] `chk-ui` (full): Toàn bộ test UI và kiểm tra kiểu — pass (2026-12-22 22:21:04 +07:00)
- [x] `chk-lint` (full): Clippy và định dạng — pass (2026-12-22 22:21:19 +07:00)

## Evidence

- `chk-1` — pass (2026-12-22 22:19:06 +07:00): npm --prefix ui run test -- tests/organize.test.tsx tests/newbooks.test.tsx tests/clusters.test.tsx tests/review-ui.test.tsx tests/polish.test.tsx — exit 0
- `chk-2` — pass (2026-12-22 22:19:33 +07:00): node tools/e2e/ui_organize.mjs — exit 0
- `chk-suite` — pass (2026-12-22 22:20:43 +07:00): cargo test — exit 0
- `chk-ui` — pass (2026-12-22 22:21:04 +07:00): bash -c npm --prefix ui run test && npm --prefix ui run build — exit 0
- `chk-lint` — pass (2026-12-22 22:21:19 +07:00): bash -c cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check — exit 0
