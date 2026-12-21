# Tự động dọn bản build cũ trước khi build bản mới

- **ID:** 20261221-072043-auto-clean-old-builds-on-build
- **Mode:** lite
- **Status:** completed/finishing
- **Created:** 2026-12-21 07:20:43 +07:00
- **Updated:** 2026-12-21 07:22:28 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 3/3 met or waived |
| Required checks | 100% | 3/3 passed |

## Goal

Mỗi lần build release mới, script tự động dọn các bản build cũ trong target/ (gồm bundle/installer cũ) trước khi build, giữ dependency cache, có test và tài liệu.

## Relevant paths

- `CHANGELOG.md`
- `README.md`
- `src-tauri/tauri.conf.json`
- `tools/clean_build.py`
- `tools/tests/test_clean_build.py`

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `CHANGELOG.md` | modified | +1 / -1 |
| `README.md` | modified | +2 / -2 |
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
| `src-tauri/tauri.conf.json` | modified | +1 / -1 |
| `src-tauri/tests/core.rs` | modified | +7 / -2 |
| `tools/clean_build.py` | modified | +8 / -2 |
| `tools/tests/test_clean_build.py` | modified | +18 / -1 |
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

- [x] `ac-1` (met): Chạy build release qua Tauri tự động gọi tools/clean_build.py --apply để dọn artifact cũ của bo_core/bo_app, incremental và bundle cũ trước khi build bản mới; không xóa dependency ngoài phạm vi và không đụng gì ngoài target/ của repo.
- [x] `ac-2` (met): clean_build.py dọn thêm target/release/bundle cũ (nếu có) một cách an toàn; test xác nhận dry-run không xóa gì, apply chỉ xóa trong target và giữ file khác.
- [x] `ac-3` (met): README/CHANGELOG hướng dẫn build tự dọn; test tools, check tài liệu và kiểm tra cấu hình Tauri đều pass.

## Required checks

- [x] `check-suite` (full): Toàn bộ test của dự án phải xanh — pass (2026-12-21 07:22:13 +07:00)
- [x] `check-tools` (focused): Test công cụ dọn build và cấu hình hook build — pass (2026-12-21 07:21:43 +07:00)
- [x] `check-docs` (focused): Kiểm tra tài liệu — pass (2026-12-21 07:21:45 +07:00)

## Decisions

- **d1** — Tự động chạy tools/clean_build.py --apply trong beforeBuildCommand của Tauri trước npm build; mở rộng clean_build.py dọn thêm target/debug/bundle và target/release/bundle, giữ dependency cache.
  - _Why:_ Mỗi lần build release sẽ luôn sạch artifact/installer cũ mà không cần nhớ chạy tay, vẫn giữ dependency lớn để build nhanh và chỉ xóa trong target/ của repo.

## Evidence

- `check-tools` — pass (2026-12-21 07:21:43 +07:00): python -m pytest tools/tests -q — exit 0
- `check-docs` — pass (2026-12-21 07:21:45 +07:00): python tools/check_docs.py — exit 0
- `check-suite` — pass (2026-12-21 07:22:13 +07:00): cargo test — exit 0
