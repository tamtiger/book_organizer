# Cấu hình thư mục chưa phân loại và ưu tiên bản scan

- **ID:** 20261220-104113-keep-config-folders-scan
- **Mode:** full
- **Epic:** 20261220-104112-keep-rules-config-ui
- **Status:** completed/finishing
- **Created:** 2026-12-20 10:41:13 +07:00
- **Updated:** 2026-12-20 10:59:45 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 3/3 met or waived |
| Required checks | 100% | 4/4 passed |
| Residual risks | 1 | r-settings-migration: medium |

## Goal

Thêm cấu hình trong Cài đặt cho danh sách thư mục chưa phân loại và chiều ưu tiên bản scan; backend KeepRules áp dụng các cấu hình này khi xếp hạng bản giữ, giữ tương thích settings cũ và hợp đồng DTO Rust/TypeScript.

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `crates/core/src/keep.rs` | modified | +46 / -22 |
| `crates/core/src/service/mod.rs` | modified | +5 / -0 |
| `crates/core/src/settings.rs` | modified | +45 / -1 |
| `crates/core/tests/contract.rs` | modified | +7 / -1 |
| `crates/core/tests/keep.rs` | modified | +30 / -0 |
| `crates/core/tests/service.rs` | modified | +6 / -0 |
| `docs/04-duplicate-detection.md` | modified | +2 / -0 |
| `ui/src/mockApi.ts` | modified | +3 / -2 |
| `ui/src/screens/SettingsScreen.tsx` | modified | +22 / -1 |
| `ui/src/strings.ts` | modified | +4 / -0 |
| `ui/src/types.ts` | modified | +4 / -0 |
| `ui/tests/fakes.ts` | modified | +2 / -0 |
| `ui/tests/organize.test.tsx` | modified | +1 / -1 |
| `ui/tests/review-ui.test.tsx` | modified | +2 / -2 |
| `ui/tests/screens.test.tsx` | modified | +1 / -1 |
| `ui/tests/settings.test.tsx` | modified | +16 / -2 |
| `ui/tests/uifixes.test.tsx` | modified | +1 / -1 |

## Acceptance criteria

- [x] `ac-1` (met): Cài đặt có danh sách thư mục chưa phân loại do người dùng cấu hình (mặc định gồm Other, Downloads, Inbox, Chưa phân loại, Tải về...), lưu/đọc qua API và validate; khi xếp hạng bản giữ, file không nằm trong các thư mục này được ưu tiên hơn file nằm trực tiếp trong thư mục chưa phân loại.
- [x] `ac-2` (met): Cài đặt có lựa chọn chiều ưu tiên tên file scan (mặc định ưu tiên bản có dấu hiệu scan như hiện tại, có thể chọn ưu tiên bản không scan); backend xếp hạng theo lựa chọn và lý do giữ phản ánh đúng chiều đã chọn.
- [x] `ac-3` (met): Tương thích ngược: settings cũ chưa có trường mới vẫn load với mặc định; DTO Rust và TypeScript khớp hợp đồng; test Rust, test giao diện và build đều pass.

## Required checks

- [x] `check-suite` (full): Toàn bộ test Rust workspace — pass (2026-12-20 10:59:03 +07:00)
- [x] `check-keep` (focused): Test quy tắc giữ bản, settings và service Rust — pass (2026-12-20 10:57:03 +07:00)
- [x] `check-settings-ui` (focused): Test giao dien Cai dat va hop dong DTO — pass (2026-12-20 10:57:48 +07:00)
- [x] `check-ui-build` (focused): Build TypeScript va Vite — pass (2026-12-20 10:57:58 +07:00)

## Decisions

- **d-settings-fields** — Thêm trường cài đặt mới (danh sách thư mục chưa phân loại và chiều ưu tiên bản scan) với giá trị mặc định tương thích dữ liệu cũ
  - _Why:_ Cho người dùng tự điều chỉnh heuristic mà không sửa code; serde default giữ settings cũ load được

## Residual risks

- **r-settings-migration** (medium) — Settings cũ thiếu trường mới hoặc giá trị lạ có thể làm load rơi về mặc định; cần test round-trip và validate

## Evidence

- `check-keep` — pass (2026-12-20 10:57:03 +07:00): cargo test -p bo_core --test keep --test service — exit 0
- `check-settings-ui` — pass (2026-12-20 10:57:48 +07:00): npm test -- settings contract — exit 0
- `check-ui-build` — pass (2026-12-20 10:57:58 +07:00): npm build — exit 0
- `check-suite` — pass (2026-12-20 10:59:03 +07:00): cargo test — exit 0
