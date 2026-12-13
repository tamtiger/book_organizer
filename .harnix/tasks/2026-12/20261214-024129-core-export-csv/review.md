# Xuất CSV danh sách gợi ý và nhóm trùng

- **ID:** 20261214-024129-core-export-csv
- **Mode:** full
- **Epic:** 20261214-024126-v05-watch
- **Status:** completed/finishing
- **Created:** 2026-12-14 02:41:29 +07:00
- **Updated:** 2026-12-14 02:51:24 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 5/5 met or waived |
| Required checks | 100% | 5/5 passed |
| Residual risks | 1 | r-residual: low |

## Goal

Xuất CSV danh sách gợi ý và nhóm trùng

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `crates/core/src/csv.rs` | added | - |
| `crates/core/src/lib.rs` | modified | +2 / -0 |
| `crates/core/src/service.rs` | modified | +1 / -0 |
| `crates/core/src/service_export.rs` | added | - |
| `crates/core/tests/export.rs` | added | - |
| `src-tauri/src/core.rs` | modified | +14 / -4 |
| `src-tauri/src/lib.rs` | modified | +18 / -3 |
| `src-tauri/tests/core.rs` | modified | +29 / -0 |

## Acceptance criteria

- [x] `ac-1` (met): Trình ghi CSV chuẩn RFC 4180: trích dẫn ô có dấu phẩy, nháy kép, xuống dòng; xuống dòng CRLF; có BOM UTF-8 cho Excel; ô bắt đầu bằng = + - @ hoặc ký tự điều khiển được thêm dấu nháy đơn để không chạy như công thức.
- [x] `ac-2` (met): `export_csv` loại `books` xuất danh sách sách (đường dẫn, tiêu đề, tác giả, năm, scan, sách mới, chủ đề, mức, độ tin cậy, lý do) theo bộ lọc, đủ mọi trang; loại `duplicates` xuất mọi thành viên các nhóm trùng, đánh dấu bản giữ và lý do.
- [x] `ac-3` (met): Đích xuất được kiểm tra: phải là đường dẫn đầy đủ, đuôi .csv, thư mục cha tồn tại, không phải thư mục; file đã có chỉ bị ghi đè khi `overwrite`; ghi qua file tạm rồi đổi tên để không để lại file dở; loại xuất lạ bị từ chối.
- [x] `ac-4` (met): Lệnh Tauri `export_csv` hoạt động.
- [x] `ac-5` (met): Toàn bộ test Rust, rustfmt và clippy đều sạch.

## Required checks

- [x] `check-1` (focused): Test CSV và xuất (ac-1..ac-3) — pass (2026-12-14 02:50:11 +07:00)
- [x] `check-2` (focused): Test lệnh Tauri (ac-4) — pass (2026-12-14 02:50:14 +07:00)
- [x] `check-3` (focused): rustfmt (ac-5) — pass (2026-12-14 02:50:17 +07:00)
- [x] `check-4` (focused): clippy (ac-5) — pass (2026-12-14 02:50:27 +07:00)
- [x] `check-5` (full): Toàn bộ test workspace (ac-5) — pass (2026-12-14 02:51:03 +07:00)

## Decisions

- **d-csv-bom** — Có BOM UTF-8 và CRLF
  - _Why:_ Excel trên Windows chỉ đọc đúng tiếng Việt khi có BOM
- **d-csv-formula-guard** — Thêm dấu nháy đơn vào ô giống công thức
  - _Why:_ Tiêu đề sách do file quyết định có thể chứa công thức độc hại (CSV injection)

## Residual risks

- **r-residual** (low) — Ô tiêu đề quá dài không bị cắt; file CSV đặt cạnh thư viện sẽ bị quét như một file; chưa thử mở bằng Excel thật

## Evidence

- `check-1` — pass (2026-12-14 02:50:11 +07:00): cargo test -p bo_core --test export — exit 0
- `check-2` — pass (2026-12-14 02:50:14 +07:00): cargo test -p bo_app --test core — exit 0
- `check-3` — pass (2026-12-14 02:50:17 +07:00): cargo fmt --all --check — exit 0
- `check-4` — pass (2026-12-14 02:50:27 +07:00): cargo clippy --workspace --all-targets -j 2 -- -D warnings — exit 0
- `check-5` — pass (2026-12-14 02:51:03 +07:00): cargo test — exit 0
