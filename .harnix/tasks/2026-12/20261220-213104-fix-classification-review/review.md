# Sửa lỗi review thuật toán nhận diện

- **ID:** 20261220-213104-fix-classification-review
- **Mode:** lite
- **Follow-up of:** 20261220-205311-improve-classification-accuracy
- **Status:** completed/finishing
- **Created:** 2026-12-20 21:31:04 +07:00
- **Updated:** 2026-12-20 21:34:05 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 3/3 met or waived |
| Required checks | 100% | 5/5 passed |

## Goal

Khắc phục các lỗi review của thuật toán nhận diện: biến thể vị trí dấu, apply_template dùng chủ đề/từ khóa người dùng, placeholder title rõ hơn và đồng bộ tài liệu.

## Relevant paths

- `crates/core/src/classify.rs`
- `crates/core/src/service_classify/topics.rs`
- `crates/core/tests/classify.rs`
- `crates/core/tests/topics.rs`
- `docs/05-classification.md`

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `crates/core/src/classify.rs` | modified | +1069 / -119 |
| `crates/core/src/embed.rs` | modified | +91 / -0 |
| `crates/core/src/scanner_roots.rs` | modified | +182 / -1 |
| `crates/core/src/service/mod.rs` | modified | +2 / -2 |
| `crates/core/src/service_classify/ctx.rs` | modified | +243 / -31 |
| `crates/core/src/service_classify/exclusions.rs` | added | - |
| `crates/core/src/service_classify/mod.rs` | modified | +53 / -2 |
| `crates/core/src/service_classify/suggest.rs` | modified | +16 / -3 |
| `crates/core/src/service_classify/topics.rs` | modified | +339 / -21 |
| `crates/core/src/service_semantic.rs` | modified | +6 / -8 |
| `crates/core/src/store.rs` | modified | +33 / -1 |
| `crates/core/tests/apply_hardening.rs` | modified | +5 / -5 |
| `crates/core/tests/classify.rs` | modified | +218 / -8 |
| `crates/core/tests/migration.rs` | modified | +130 / -0 |
| `crates/core/tests/move_service.rs` | modified | +7 / -3 |
| `crates/core/tests/rename_service.rs` | modified | +3 / -2 |
| `crates/core/tests/scan_hardening.rs` | modified | +42 / -1 |
| `crates/core/tests/semantic.rs` | modified | +51 / -9 |
| `crates/core/tests/suggestions.rs` | modified | +9 / -4 |
| `crates/core/tests/topics.rs` | modified | +433 / -34 |
| `docs/03-architecture.md` | modified | +4 / -2 |
| `docs/05-classification.md` | modified | +23 / -4 |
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

- [x] `ac-1` (met): Khớp từ khóa chấp nhận biến thể vị trí dấu hợp lệ (hóa/hoá, khỏe/khoẻ, thủy/thuỷ) nhưng vẫn phân biệt dấu khác nghĩa (thơ/thở/thọ, toán/toàn, đảng/đang).
- [x] `ac-2` (met): apply_template dùng toàn bộ chủ đề và từ khóa hiện có trong DB (gồm chủ đề người dùng và từ khóa tự thêm) khi tự gán, không chỉ bộ mẫu; vẫn idempotent và giữ nguyên assignment/thẻ/loại trừ hiện có.
- [x] `ac-3` (met): effective_title chuẩn hóa NFC và nhận thêm biến thể placeholder; docs/05 mô tả đúng top-3 có zero-padding, leave-one-out với chủ đề 3 ví dụ và quy tắc tin cậy từ khóa thư mục.

## Required checks

- [x] `check-suite` (full): Toàn bộ test của dự án phải xanh — pass (2026-12-20 21:33:44 +07:00)
- [x] `check-classify` (focused): Kiểm tra khớp dấu, apply_template và placeholder — pass (2026-12-20 21:32:39 +07:00)
- [x] `check-docs` (focused): Kiểm tra tài liệu — pass (2026-12-20 21:32:42 +07:00)
- [x] `check-fmt` (focused): Định dạng Rust — pass (2026-12-20 21:32:43 +07:00)
- [x] `check-lint` (full): Clippy toàn workspace — pass (2026-12-20 21:33:50 +07:00)

## Decisions

- **d1** — So khớp dấu dùng khóa gồm chữ cái gốc + tập dấu NFD đã sắp xếp, nên hóa/hoá, khỏe/khoẻ, thủy/thuỷ khớp nhau nhưng thơ/thở/thọ và toán/toàn vẫn tách.
  - _Why:_ Tránh hồi quy với cách đặt dấu cũ/mới hợp lệ trong tiếng Việt mà vẫn chặn nhầm nghĩa.

## Evidence

- `check-classify` — pass (2026-12-20 21:32:39 +07:00): cargo test -p bo_core --test classify --test semantic --test topics — exit 0
- `check-docs` — pass (2026-12-20 21:32:42 +07:00): python tools/check_docs.py — exit 0
- `check-fmt` — pass (2026-12-20 21:32:43 +07:00): cargo fmt --check — exit 0
- `check-suite` — pass (2026-12-20 21:33:44 +07:00): cargo test — exit 0
- `check-lint` — pass (2026-12-20 21:33:50 +07:00): cargo clippy --workspace --all-targets — exit 0
