# Ưu tiên thư mục theo tên trong danh sách ưu tiên

- **ID:** 20261220-104114-keep-preferred-folder-names
- **Mode:** full
- **Epic:** 20261220-104112-keep-rules-config-ui
- **Status:** completed/finishing
- **Created:** 2026-12-20 10:41:14 +07:00
- **Updated:** 2026-12-20 11:02:50 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 2/2 met or waived |
| Required checks | 100% | 4/4 passed |
| Residual risks | 1 | r-folder-name-match: low |

## Goal

Mở rộng thư mục ưu tiên để khớp cả theo tên thư mục thành phần (ví dụ Selfhelp) ngoài khớp đường dẫn đầy đủ; cập nhật trợ giúp Cài đặt, tài liệu và test.

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `crates/core/src/keep.rs` | modified | +10 / -1 |
| `crates/core/tests/keep.rs` | modified | +51 / -0 |
| `docs/04-duplicate-detection.md` | modified | +1 / -1 |
| `ui/src/screens/SettingsScreen.tsx` | modified | +1 / -0 |
| `ui/src/strings.ts` | modified | +2 / -1 |
| `ui/tests/settings.test.tsx` | modified | +5 / -0 |

## Acceptance criteria

- [x] `ac-1` (met): Danh sách thư mục ưu tiên khớp file khi đường dẫn bắt đầu bằng đường dẫn ưu tiên (như cũ) hoặc khi tên một thư mục bất kỳ trong đường dẫn trùng tên thư mục ưu tiên (không phân biệt hoa thường, khớp trọn tên thư mục); file khớp được ưu tiên hơn file không khớp.
- [x] `ac-2` (met): Không phá vỡ thứ tự ưu tiên hiện có (đường dẫn ưu tiên vẫn đứng trên thư mục đã phân loại/định dạng); validate vẫn nhận tên thư mục hợp lệ; giao diện Cài đặt giải thích rõ có thể nhập đường dẫn hoặc tên thư mục; test Rust, test giao diện và kiểm tra tài liệu pass.

## Required checks

- [x] `check-suite` (full): Toàn bộ test Rust workspace — pass (2026-12-20 11:02:36 +07:00)
- [x] `check-keep` (focused): Test quy tắc thư mục ưu tiên theo đường dẫn và theo tên thư mục — pass (2026-12-20 11:01:23 +07:00)
- [x] `check-settings-ui` (focused): Test giao dien Cai dat va hop dong DTO — pass (2026-12-20 11:01:35 +07:00)
- [x] `check-docs` (focused): Kiểm tra tài liệu sau khi cập nhật mô tả ưu tiên theo tên thư mục — pass (2026-12-20 11:01:38 +07:00)

## Residual risks

- **r-folder-name-match** (low) — Khớp theo tên thư mục có thể trúng thư mục cùng tên ngoài ý muốn (ví dụ Downloads); người dùng có thể tránh bằng đường dẫn đầy đủ

## Evidence

- `check-keep` — pass (2026-12-20 11:01:23 +07:00): cargo test -p bo_core --test keep — exit 0
- `check-settings-ui` — pass (2026-12-20 11:01:35 +07:00): npm test -- settings contract — exit 0
- `check-docs` — pass (2026-12-20 11:01:38 +07:00): python tools/check_docs.py — exit 0
- `check-suite` — pass (2026-12-20 11:02:36 +07:00): cargo test — exit 0
