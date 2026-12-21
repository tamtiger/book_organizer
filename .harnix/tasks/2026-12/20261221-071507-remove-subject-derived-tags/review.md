# Gỡ thẻ phụ sinh từ subject và chỉ gắn thẻ từ tiêu đề

- **ID:** 20261221-071507-remove-subject-derived-tags
- **Mode:** lite
- **Follow-up of:** 20261221-064414-compact-organize-ui-open-buttons
- **Status:** completed/finishing
- **Created:** 2026-12-21 07:15:07 +07:00
- **Updated:** 2026-12-21 07:18:58 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 3/3 met or waived |
| Required checks | 100% | 5/5 passed |

## Goal

Không sinh thẻ phụ tự động từ subject/mô tả (nguyên nhân Vết Tay Trên Trần còn thẻ Truyện ngắn - Tản văn), dọn thẻ cũ sinh từ subject bằng migration v14 mà vẫn giữ thẻ không phải auto cũ.

## Relevant paths

- `crates/core/src/service_classify/topics.rs`
- `crates/core/src/store.rs`
- `crates/core/tests/migration.rs`
- `crates/core/tests/topics.rs`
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
| `crates/core/src/service_classify/topics.rs` | modified | +703 / -21 |
| `crates/core/src/service_semantic.rs` | modified | +6 / -8 |
| `crates/core/src/store.rs` | modified | +51 / -1 |
| `crates/core/tests/apply_hardening.rs` | modified | +5 / -5 |
| `crates/core/tests/classify.rs` | modified | +356 / -10 |
| `crates/core/tests/migration.rs` | modified | +355 / -0 |
| `crates/core/tests/move_service.rs` | modified | +7 / -3 |
| `crates/core/tests/rename_service.rs` | modified | +3 / -2 |
| `crates/core/tests/scan_hardening.rs` | modified | +42 / -1 |
| `crates/core/tests/semantic.rs` | modified | +55 / -9 |
| `crates/core/tests/suggestions.rs` | modified | +9 / -4 |
| `crates/core/tests/topics.rs` | modified | +517 / -37 |
| `docs/03-architecture.md` | modified | +7 / -2 |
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

- [x] `ac-1` (met): Thẻ phụ tự sinh chỉ đến từ khớp trực tiếp tiêu đề (title), không sinh từ subject/mô tả; apply_template và các bước phân loại lại không thêm thẻ Truyện ngắn - Tản văn cho Vết Tay Trên Trần chỉ vì subject Tập truyện ngắn.
- [x] `ac-2` (met): Migration v14 gỡ các thẻ phụ cũ sinh chỉ từ subject trên assignment source=template (Vết Tay mất thẻ Truyện ngắn - Tản văn), giữ thẻ không thuộc tập auto cũ; idempotent, không đụng đĩa.
- [x] `ac-3` (met): docs/03, docs/05 cập nhật schema 14/migration và các check liên quan đều pass.

## Required checks

- [x] `check-suite` (full): Toàn bộ test của dự án phải xanh — pass (2026-12-21 07:18:36 +07:00)
- [x] `check-classify` (focused): Kiểm tra chính sách thẻ và migration v14 — pass (2026-12-21 07:17:29 +07:00)
- [x] `check-docs` (focused): Kiểm tra tài liệu — pass (2026-12-21 07:17:32 +07:00)
- [x] `check-fmt` (focused): Định dạng Rust — pass (2026-12-21 07:17:33 +07:00)
- [x] `check-lint` (full): Clippy toàn workspace — pass (2026-12-21 07:18:43 +07:00)

## Evidence

- `check-classify` — pass (2026-12-21 07:17:29 +07:00): cargo test -p bo_core --test classify --test topics --test migration — exit 0
- `check-docs` — pass (2026-12-21 07:17:32 +07:00): python tools/check_docs.py — exit 0
- `check-fmt` — pass (2026-12-21 07:17:33 +07:00): cargo fmt --check — exit 0
- `check-suite` — pass (2026-12-21 07:18:36 +07:00): cargo test — exit 0
- `check-lint` — pass (2026-12-21 07:18:43 +07:00): cargo clippy --workspace --all-targets — exit 0
