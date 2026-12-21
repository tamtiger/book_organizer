# Làm gọn UI Phân loại và thêm nút mở file/thư mục

- **ID:** 20261221-064414-compact-organize-ui-open-buttons
- **Mode:** lite
- **Follow-up of:** 20261221-064016-fix-detective-genre-recognition
- **Status:** completed/finishing
- **Created:** 2026-12-21 06:44:14 +07:00
- **Updated:** 2026-12-21 06:47:53 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 3/3 met or waived |
| Required checks | 100% | 3/3 passed |

## Goal

Làm bố cục màn Phân loại gọn gàng hơn và bổ sung nút Mở file/Mở thư mục trên từng dòng sách, có test UI và build pass.

## Relevant paths

- `crates/core/src/classify.rs`
- `crates/core/src/service_classify/topics.rs`
- `crates/core/src/store.rs`
- `crates/core/tests/classify.rs`
- `crates/core/tests/migration.rs`
- `docs/03-architecture.md`
- `docs/05-classification.md`
- `docs/11-user-guide.md`

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `crates/core/src/classify.rs` | modified | +2138 / -129 |
| `crates/core/src/embed.rs` | modified | +91 / -0 |
| `crates/core/src/scanner_roots.rs` | modified | +182 / -1 |
| `crates/core/src/service/mod.rs` | modified | +2 / -2 |
| `crates/core/src/service_classify/ctx.rs` | modified | +244 / -31 |
| `crates/core/src/service_classify/exclusions.rs` | added | - |
| `crates/core/src/service_classify/mod.rs` | modified | +53 / -2 |
| `crates/core/src/service_classify/suggest.rs` | modified | +38 / -5 |
| `crates/core/src/service_classify/topics.rs` | modified | +591 / -21 |
| `crates/core/src/service_semantic.rs` | modified | +6 / -8 |
| `crates/core/src/store.rs` | modified | +45 / -1 |
| `crates/core/tests/apply_hardening.rs` | modified | +5 / -5 |
| `crates/core/tests/classify.rs` | modified | +356 / -10 |
| `crates/core/tests/migration.rs` | modified | +304 / -0 |
| `crates/core/tests/move_service.rs` | modified | +7 / -3 |
| `crates/core/tests/rename_service.rs` | modified | +3 / -2 |
| `crates/core/tests/scan_hardening.rs` | modified | +42 / -1 |
| `crates/core/tests/semantic.rs` | modified | +55 / -9 |
| `crates/core/tests/suggestions.rs` | modified | +9 / -4 |
| `crates/core/tests/topics.rs` | modified | +496 / -37 |
| `docs/03-architecture.md` | modified | +6 / -2 |
| `docs/05-classification.md` | modified | +32 / -4 |
| `docs/11-user-guide.md` | modified | +7 / -4 |
| `src-tauri/src/core.rs` | modified | +26 / -5 |
| `src-tauri/src/lib.rs` | modified | +36 / -5 |
| `src-tauri/tests/core.rs` | modified | +7 / -2 |
| `ui/src/api.ts` | modified | +16 / -1 |
| `ui/src/mockApi.ts` | modified | +143 / -6 |
| `ui/src/screens/OrganizeScreen.tsx` | modified | +278 / -49 |
| `ui/src/strings.ts` | modified | +17 / -1 |
| `ui/src/styles.css` | modified | +52 / -28 |
| `ui/src/types.ts` | modified | +33 / -0 |
| `ui/tests/fakes.ts` | modified | +6 / -1 |
| `ui/tests/mockapi.test.ts` | modified | +29 / -0 |
| `ui/tests/newbooks.test.tsx` | modified | +1 / -0 |
| `ui/tests/organize.test.tsx` | modified | +108 / -3 |
| `ui/tests/polish.test.tsx` | modified | +1 / -0 |
| `ui/tests/rename.test.tsx` | modified | +1 / -0 |
| `ui/tests/review-ui.test.tsx` | modified | +1 / -0 |
| `ui/tests/screens.test.tsx` | modified | +6 / -1 |
| `ui/tests/theme.test.tsx` | modified | +1 / -1 |
| `ui/tests/uifixes.test.tsx` | modified | +1 / -0 |

## Acceptance criteria

- [x] `ac-1` (met): Màn Phân loại có bố cục gọn gàng hơn: thẻ sách compact, badge/lý do/đường dẫn dễ đọc, cột chủ đề gọn (nút đổi tên/xóa không chiếm chỗ), không tràn ngang ở 1280x800 và 900x600, đúng cả dark/light.
- [x] `ac-2` (met): Mỗi dòng sách có nút Mở file và Mở thư mục gọi api.openFile/api.reveal; lỗi được chuyển cho onError; có test UI kiểm tra.
- [x] `ac-3` (met): Toàn bộ test UI và build giao diện đều pass.

## Required checks

- [x] `check-suite` (full): Toàn bộ test của dự án phải xanh — pass (2026-12-21 06:47:43 +07:00)
- [x] `check-ui-suite` (focused): Toàn bộ test giao diện — pass (2026-12-21 06:47:19 +07:00)
- [x] `check-ui-build` (focused): Typecheck và build giao diện — pass (2026-12-21 06:47:21 +07:00)

## Decisions

- **d1** — Làm gọn thẻ sách màn Phân loại (header/meta/badge/actions gọn, đường dẫn 1 dòng có tooltip, lý do gọn), nút đổi tên/xóa chủ đề thành biểu tượng nhỏ và thêm nút Mở file/Mở thư mục dùng api.openFile/api.reveal sẵn có.
  - _Why:_ Giảm chiều cao thẻ và độ rối cột chủ đề khi có 121 chủ đề, đồng thời mở file/thư mục trực tiếp từ từng dòng sách như các màn Nhóm trùng/Nghi trùng.

## Evidence

- `check-ui-suite` — pass (2026-12-21 06:47:19 +07:00): npm --prefix ui run test — exit 0
- `check-ui-build` — pass (2026-12-21 06:47:21 +07:00): npm --prefix ui run build — exit 0
- `check-suite` — pass (2026-12-21 06:47:43 +07:00): cargo test — exit 0
