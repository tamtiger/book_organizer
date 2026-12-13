# Theo dõi thư mục tự động và cài đặt theo dõi

- **ID:** 20261214-024128-app-watch
- **Mode:** full
- **Epic:** 20261214-024126-v05-watch
- **Status:** completed/finishing
- **Created:** 2026-12-14 02:41:28 +07:00
- **Updated:** 2026-12-14 02:48:23 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 5/5 met or waived |
| Required checks | 100% | 5/5 passed |
| Residual risks | 1 | r-residual: low |

## Goal

Theo dõi thư mục tự động và cài đặt theo dõi

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `crates/core/src/service.rs` | modified | +1 / -1 |
| `crates/core/src/service_new.rs` | modified | +15 / -1 |
| `crates/core/src/settings.rs` | modified | +6 / -0 |
| `crates/core/tests/contract.rs` | modified | +1 / -1 |
| `src-tauri/src/core.rs` | modified | +63 / -0 |
| `src-tauri/src/lib.rs` | modified | +28 / -1 |
| `src-tauri/tests/core.rs` | modified | +104 / -0 |

## Acceptance criteria

- [x] `ac-1` (met): Cài đặt `watchMinutes` (0 = tắt, hoặc 5–1440 phút) có kiểm tra hợp lệ và báo lỗi tiếng Việt; mặc định tắt.
- [x] `ac-2` (met): `watch_tick` quét lại thư mục và mẫu loại trừ của lần quét gần nhất khi đến kỳ: tắt thì không làm gì, chưa quét lần nào thì không có gì để lặp, chưa đến kỳ thì bỏ qua, kỳ tính lại từ lần bắt đầu quét; sách mới xuất hiện trong danh sách sách mới và file bị loại trừ thì không.
- [x] `ac-3` (met): Thư mục không truy cập được (ổ rời rút ra) được bỏ qua mà không lỗi và thử lại ở lần sau; đang quét hoặc đang áp dụng/hoàn tác thì báo bận và không làm gián đoạn.
- [x] `ac-4` (met): Tiến trình nền chạy mỗi phút khi ứng dụng mở và phát cùng sự kiện quét như quét tay; lệnh `mark_new_reviewed` xóa danh sách sách mới.
- [x] `ac-5` (met): Toàn bộ test Rust, rustfmt và clippy đều sạch.

## Required checks

- [x] `check-1` (focused): Test Core Tauri: theo dõi, cài đặt, đánh dấu đã xem (ac-1..ac-4) — pass (2026-12-14 02:47:44 +07:00)
- [x] `check-2` (focused): Test nhớ thư mục và loại trừ (ac-2) — pass (2026-12-14 02:47:47 +07:00)
- [x] `check-3` (focused): rustfmt (ac-5) — pass (2026-12-14 02:47:41 +07:00)
- [x] `check-4` (focused): clippy (ac-5) — pass (2026-12-14 02:47:51 +07:00)
- [x] `check-5` (full): Toàn bộ test workspace (ac-5) — pass (2026-12-14 02:48:01 +07:00)

## Decisions

- **d-poll-watch** — Theo dõi bằng quét định kỳ thay vì sự kiện hệ thống tập tin
  - _Why:_ Hoạt động ổn với ổ rời, thư mục pCloud và chia sẻ mạng, không thêm thư viện; quét lại chỉ xử lý file đổi nên rẻ
- **d-first-tick-delay** — Lần quét tự động đầu tiên sau một chu kỳ kể từ khi mở app
  - _Why:_ Không quét nặng ngay khi vừa mở app
- **d-skip-offline** — Bỏ qua thư mục không truy cập được thay vì báo lỗi
  - _Why:_ Ổ rời thường vắng mặt; quét thư mục còn lại không xóa dữ liệu của thư mục vắng

## Residual risks

- **r-residual** (low) — Chưa kiểm khi ổ rời cắm lại giữa lúc quét; quét nền dùng chung sự kiện quét tay nên màn Quét có thể hiện tiến trình dù người dùng không bấm; chưa có thông báo hệ thống

## Evidence

- `check-1` — pass (2026-12-14 02:47:44 +07:00): cargo test -p bo_app --test core — exit 0 _(1 earlier rerun not shown; see task.json for full history)_
- `check-2` — pass (2026-12-14 02:47:47 +07:00): cargo test -p bo_core --test new_books — exit 0 _(1 earlier rerun not shown; see task.json for full history)_
- `check-3` — pass (2026-12-14 02:47:41 +07:00): cargo fmt --all --check — exit 0 _(1 earlier rerun not shown; see task.json for full history)_
- `check-4` — pass (2026-12-14 02:47:51 +07:00): cargo clippy --workspace --all-targets -j 2 -- -D warnings — exit 0 _(1 earlier rerun not shown; see task.json for full history)_
- `check-5` — pass (2026-12-14 02:48:01 +07:00): cargo test — exit 0 _(1 earlier rerun not shown; see task.json for full history)_
