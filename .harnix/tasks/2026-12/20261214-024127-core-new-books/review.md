# Sách mới: đánh dấu lần đầu thấy, nhớ thư mục quét, bộ lọc sách mới

- **ID:** 20261214-024127-core-new-books
- **Mode:** full
- **Epic:** 20261214-024126-v05-watch
- **Status:** completed/finishing
- **Created:** 2026-12-14 02:41:27 +07:00
- **Updated:** 2026-12-14 02:44:44 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 5/5 met or waived |
| Required checks | 100% | 5/5 passed |
| Residual risks | 1 | r-residual: low |

## Goal

Sách mới: đánh dấu lần đầu thấy, nhớ thư mục quét, bộ lọc sách mới

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `crates/core/src/lib.rs` | modified | +1 / -0 |
| `crates/core/src/scanner.rs` | modified | +2 / -2 |
| `crates/core/src/service.rs` | modified | +3 / -0 |
| `crates/core/src/service_classify.rs` | modified | +19 / -1 |
| `crates/core/src/service_new.rs` | added | - |
| `crates/core/src/settings.rs` | modified | +16 / -0 |
| `crates/core/src/store.rs` | modified | +7 / -1 |
| `crates/core/tests/new_books.rs` | added | - |
| `crates/core/tests/suggestions.rs` | modified | +4 / -2 |

## Acceptance criteria

- [x] `ac-1` (met): Schema v8 thêm `files.first_run` (lần quét đầu tiên thấy file); migration từ phiên bản cũ không mất dữ liệu; quét ghi `first_run` khi thêm file mới và không đổi khi quét lại hay khi file bị sửa.
- [x] `ac-2` (met): Lần quét hoàn tất đầu tiên là mốc: cả thư viện sẵn có không bị coi là mới; quét bị hủy không ghi mốc hay thư mục; các sách thêm sau đó là mới cho tới khi `mark_new_reviewed` xóa danh sách.
- [x] `ac-3` (met): `suggestions` trả `isNew` cho từng sách và `newCount`, có bộ lọc `onlyNew` kết hợp được với bộ lọc chữ (newCount theo bộ lọc chữ và quét, không theo mức hay chủ đề).
- [x] `ac-4` (met): Thư mục của lần quét hoàn tất gần nhất được nhớ (`last_scan_roots`) để theo dõi tự động lặp lại.
- [x] `ac-5` (met): Toàn bộ test Rust, rustfmt và clippy đều sạch.

## Required checks

- [x] `check-1` (focused): Test sách mới (ac-1..ac-4) — pass (2026-12-14 02:44:06 +07:00)
- [x] `check-2` (focused): Test migration (ac-1) — pass (2026-12-14 02:44:09 +07:00)
- [x] `check-3` (focused): rustfmt (ac-5) — pass (2026-12-14 02:44:12 +07:00)
- [x] `check-4` (focused): clippy (ac-5) — pass (2026-12-14 02:44:15 +07:00)
- [x] `check-5` (full): Toàn bộ test workspace (ac-5) — pass (2026-12-14 02:44:25 +07:00)

## Decisions

- **d-baseline-scan** — Lần quét hoàn tất đầu tiên là mốc, không coi cả thư viện là mới
  - _Why:_ Nếu không, lần đầu mở app sẽ báo hàng nghìn sách mới vô nghĩa
- **d-first-run-col** — Lưu `first_run` trên bảng files thay vì bảng riêng
  - _Why:_ Một cột, không cần join; file chuyển do app giữ nguyên hàng nên không thành mới

## Residual risks

- **r-residual** (low) — Sách người dùng tự chuyển thư mục ngoài app sẽ hiện là sách mới; cột first_run NULL với file cũ nên không bao giờ mới

## Evidence

- `check-1` — pass (2026-12-14 02:44:06 +07:00): cargo test -p bo_core --test new_books — exit 0 _(1 earlier rerun not shown; see task.json for full history)_
- `check-2` — pass (2026-12-14 02:44:09 +07:00): cargo test -p bo_core --test migration — exit 0 _(1 earlier rerun not shown; see task.json for full history)_
- `check-3` — pass (2026-12-14 02:44:12 +07:00): cargo fmt --all --check — exit 0 _(1 earlier rerun not shown; see task.json for full history)_
- `check-4` — pass (2026-12-14 02:44:15 +07:00): cargo clippy --workspace --all-targets -j 2 -- -D warnings — exit 0 _(1 earlier rerun not shown; see task.json for full history)_
- `check-5` — pass (2026-12-14 02:44:25 +07:00): cargo test — exit 0
