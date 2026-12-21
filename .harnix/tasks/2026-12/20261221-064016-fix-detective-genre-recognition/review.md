# Sửa nhận diện thể loại trinh thám

- **ID:** 20261221-064016-fix-detective-genre-recognition
- **Mode:** lite
- **Follow-up of:** 20261220-215611-subcategories-and-recognition-audit
- **Status:** completed/finishing
- **Created:** 2026-12-21 06:40:16 +07:00
- **Updated:** 2026-12-21 06:43:55 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 3/3 met or waived |
| Required checks | 100% | 5/5 passed |

## Goal

Sửa ca truyện trinh thám bị gán Truyện ngắn - Tản văn (Vết Tay Trên Trần), bổ sung tác giả/series trinh thám và migration v13 phân loại lại assignment template cũ mà giữ assignment manual.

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
| `ui/src/screens/OrganizeScreen.tsx` | modified | +200 / -31 |
| `ui/src/strings.ts` | modified | +15 / -1 |
| `ui/src/styles.css` | modified | +13 / -6 |
| `ui/src/types.ts` | modified | +33 / -0 |
| `ui/tests/fakes.ts` | modified | +6 / -1 |
| `ui/tests/mockapi.test.ts` | modified | +29 / -0 |
| `ui/tests/newbooks.test.tsx` | modified | +1 / -0 |
| `ui/tests/organize.test.tsx` | modified | +91 / -3 |
| `ui/tests/polish.test.tsx` | modified | +1 / -0 |
| `ui/tests/rename.test.tsx` | modified | +1 / -0 |
| `ui/tests/review-ui.test.tsx` | modified | +1 / -0 |
| `ui/tests/screens.test.tsx` | modified | +6 / -1 |
| `ui/tests/theme.test.tsx` | modified | +1 / -1 |
| `ui/tests/uifixes.test.tsx` | modified | +1 / -0 |

## Acceptance criteria

- [x] `ac-1` (met): Vết Tay Trên Trần (Phạm Cao Củng, subject Tập truyện ngắn, folder Thám tử Kỳ Phát) được nhận diện Trinh thám thay vì Truyện ngắn - Tản văn; tác giả/series trinh thám (Phạm Cao Củng, Maurice Leblanc/Arsène Lupin, Tần Minh) khớp Trinh thám.
- [x] `ac-2` (met): Migration v13 phân loại lại assignment source=template theo thuật toán/từ khóa mới (Vết Tay chuyển Trinh thám), giữ nguyên assignment source=manual; idempotent, không đụng đĩa.
- [x] `ac-3` (met): docs/03, docs/05, docs/11 cập nhật schema 13/migration và các check liên quan đều pass.

## Required checks

- [x] `check-suite` (full): Toàn bộ test của dự án phải xanh — pass (2026-12-21 06:43:33 +07:00)
- [x] `check-classify` (focused): Kiểm tra nhận diện trinh thám và migration v13 — pass (2026-12-21 06:42:12 +07:00)
- [x] `check-docs` (focused): Kiểm tra tài liệu — pass (2026-12-21 06:42:14 +07:00)
- [x] `check-fmt` (focused): Định dạng Rust — pass (2026-12-21 06:42:16 +07:00)
- [x] `check-lint` (full): Clippy toàn workspace — pass (2026-12-21 06:43:43 +07:00)

## Decisions

- **d1** — Thêm từ khóa tác giả/series trinh thám (Phạm Cao Củng, Thám tử Kỳ Phát, Maurice Leblanc/Arsène Lupin, Tần Minh) vào Trinh thám và migration v13 phân loại lại assignment source=template, giữ nguyên manual.
  - _Why:_ Truyện trinh thám ngắn có subject Tập truyện ngắn bị hút vào Truyện ngắn - Tản văn; tín hiệu tác giả + folder thám tử thắng subject, và assignment cũ do bộ mẫu cần được sửa mà không đụng assignment người dùng tự gán.

## Evidence

- `check-classify` — pass (2026-12-21 06:42:12 +07:00): cargo test -p bo_core --test classify --test topics --test migration — exit 0
- `check-docs` — pass (2026-12-21 06:42:14 +07:00): python tools/check_docs.py — exit 0
- `check-fmt` — pass (2026-12-21 06:42:16 +07:00): cargo fmt --check — exit 0
- `check-suite` — pass (2026-12-21 06:43:33 +07:00): cargo test — exit 0
- `check-lint` — pass (2026-12-21 06:43:43 +07:00): cargo clippy --workspace --all-targets — exit 0
