# Hiển thị lý do và điểm ưu tiên từng bản trong nhóm trùng

- **ID:** 20261220-104115-group-keep-reason-breakdown
- **Mode:** full
- **Epic:** 20261220-104112-keep-rules-config-ui
- **Status:** completed/finishing
- **Created:** 2026-12-20 10:41:15 +07:00
- **Updated:** 2026-12-20 11:09:26 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 3/3 met or waived |
| Required checks | 100% | 5/5 passed |
| Residual risks | 1 | r-ui-space: low |

## Goal

Backend trả về lý do/điểm ưu tiên cho từng bản trong nhóm trùng; màn Nhóm trùng hiển thị badge/lý do ngắn, dễ hiểu, có trợ năng ở cả hai theme và kích thước 900x600.

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `crates/core/src/keep.rs` | modified | +118 / -0 |
| `crates/core/src/service/dto.rs` | modified | +12 / -0 |
| `crates/core/src/service/map.rs` | modified | +26 / -1 |
| `crates/core/src/service/mod.rs` | modified | +1 / -1 |
| `crates/core/tests/contract.rs` | modified | +9 / -2 |
| `crates/core/tests/keep.rs` | modified | +38 / -1 |
| `crates/core/tests/service.rs` | modified | +12 / -0 |
| `ui/src/mockApi.ts` | modified | +6 / -0 |
| `ui/src/screens/GroupsScreen.tsx` | modified | +11 / -0 |
| `ui/src/styles.css` | modified | +1 / -0 |
| `ui/src/types.ts` | modified | +10 / -0 |
| `ui/tests/flow.test.tsx` | modified | +6 / -0 |
| `ui/tests/newbooks.test.tsx` | modified | +1 / -0 |
| `ui/tests/polish.test.tsx` | modified | +1 / -1 |
| `ui/tests/review-ui.test.tsx` | modified | +6 / -0 |
| `ui/tests/screens.test.tsx` | modified | +16 / -0 |
| `ui/tests/selection.test.ts` | modified | +1 / -0 |
| `ui/tests/uifixes.test.tsx` | modified | +6 / -0 |

## Acceptance criteria

- [x] `ac-1` (met): Backend trả về cho từng bản trong nhóm trùng thông tin giải thích/điểm ưu tiên theo các tiêu chí chọn bản giữ (thư mục ưu tiên, thư mục đã phân loại, định dạng, tên file, metadata, dung lượng, ngày, đường dẫn); hợp đồng DTO Rust và TypeScript khớp và tương thích ngược.
- [x] `ac-2` (met): Màn Nhóm trùng hiển thị badge/lý do ngắn cho từng bản (ít nhất phân biệt bản được giữ và các bản còn lại) đúng dữ liệu backend, có tooltip/aria giải thích đầy đủ, ổn ở cả theme sáng/tối và kích thước 900x600 không tràn ngang.
- [x] `ac-3` (met): Toàn bộ test Rust, test giao diện, build TypeScript/Vite và bộ ảnh chụp kiểm chứng các màn hình chính ở 1280x800 và 900x600, cả hai theme đều pass.

## Required checks

- [x] `check-suite` (full): Toàn bộ test Rust workspace — pass (2026-12-20 11:09:00 +07:00)
- [x] `check-core` (focused): Test quy tắc giữ bản và nhóm trùng ở Rust — pass (2026-12-20 11:06:55 +07:00)
- [x] `check-ui-tests` (focused): Test man Nhom trung, hop dong DTO va cac man lien quan — pass (2026-12-20 11:07:12 +07:00)
- [x] `check-ui-build` (focused): Build TypeScript va Vite — pass (2026-12-20 11:07:18 +07:00)
- [x] `check-capture` (focused): Chạy UI và chụp ảnh kiểm chứng màn Nhóm trùng và các màn chính ở 2 theme, 2 kích thước — pass (2026-12-20 11:07:52 +07:00)

## Decisions

- **d-breakdown-dto** — Backend tính và trả về giải thích/điểm ưu tiên cho từng bản trong nhóm trùng; UI chỉ hiển thị, không tự suy đoán quy tắc
  - _Why:_ Một nguồn sự thật duy nhất cho quy tắc chọn bản giữ; tránh lặp logic giữa Rust và TypeScript

## Residual risks

- **r-ui-space** (low) — Badge/lý do trên từng dòng có thể gây rối hoặc tràn ở cửa sổ 900x600; cần ảnh chụp kiểm chứng

## Evidence

- `check-core` — pass (2026-12-20 11:06:55 +07:00): cargo test -p bo_core --test keep --test dedupe --test service — exit 0
- `check-ui-tests` — pass (2026-12-20 11:07:12 +07:00): npm test -- groups contract screens — exit 0
- `check-ui-build` — pass (2026-12-20 11:07:18 +07:00): npm build — exit 0
- `check-capture` — pass (2026-12-20 11:07:52 +07:00): node .harnix/tmp/ui-check/capture.mjs — exit 0
- `check-suite` — pass (2026-12-20 11:09:00 +07:00): cargo test — exit 0
