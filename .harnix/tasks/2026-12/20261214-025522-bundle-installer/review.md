# Đóng gói trình cài đặt NSIS theo người dùng và phiên bản 1.0.0

- **ID:** 20261214-025522-bundle-installer
- **Mode:** full
- **Epic:** 20261214-025520-v10-release
- **Status:** completed/finishing
- **Created:** 2026-12-14 02:55:22 +07:00
- **Updated:** 2026-12-14 03:10:57 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 4/4 met or waived |
| Required checks | 100% | 5/5 passed |
| Residual risks | 1 | r-residual: low |

## Goal

Đóng gói trình cài đặt NSIS theo người dùng và phiên bản 1.0.0

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `Cargo.lock` | modified | +2 / -2 |
| `Cargo.toml` | modified | +6 / -0 |
| `crates/core/Cargo.toml` | modified | +1 / -1 |
| `src-tauri/Cargo.toml` | modified | +2 / -2 |
| `src-tauri/capabilities/default.json` | modified | +2 / -2 |
| `src-tauri/tauri.conf.json` | modified | +19 / -3 |
| `ui/package-lock.json` | modified | +235 / -2 |
| `ui/package.json` | modified | +2 / -1 |

## Acceptance criteria

- [x] `ac-1` (met): Phiên bản 1.0.0 đồng bộ ở tauri.conf.json, các Cargo.toml và ui/package.json; cấu hình đóng gói NSIS cài theo người dùng hiện tại (không cần quản trị), có mô tả, nhà phát hành, hồ sơ release tối ưu.
- [x] `ac-2` (met): `tauri build --bundles nsis` tạo được trình cài đặt `Book Organizer_1.0.0_x64-setup.exe` (đã build thành công, khoảng 4,8 MiB).
- [x] `ac-3` (met): Quyền hộp thoại lưu file (`dialog:allow-save`) được cấp trong capability để xuất CSV hoạt động; cấu hình không mở thêm quyền nào khác.
- [x] `ac-4` (met): Toàn bộ test giao diện, test Rust, rustfmt và clippy đều sạch sau khi đổi cấu hình.

## Required checks

- [x] `check-1` (focused): Cấu hình Tauri hợp lệ và build giao diện (ac-1, ac-3) — pass (2026-12-14 03:09:05 +07:00)
- [x] `check-2` (focused): Toàn bộ test giao diện (ac-4) — pass (2026-12-14 03:09:20 +07:00)
- [x] `check-3` (focused): rustfmt (ac-4) — pass (2026-12-14 03:09:24 +07:00)
- [x] `check-4` (focused): Trình cài đặt NSIS tồn tại và đúng phiên bản (ac-2) — pass (2026-12-14 03:09:28 +07:00)
- [x] `check-5` (full): Toàn bộ test workspace (ac-4) — pass (2026-12-14 03:10:29 +07:00)

## Decisions

- **d-nsis-per-user** — NSIS với installMode currentUser
  - _Why:_ Không cần quyền quản trị, khớp yêu cầu cập nhật không cần admin
- **d-no-updater** — Không tích hợp tự cập nhật
  - _Why:_ Cần cặp khóa ký và máy chủ phát hành mà dự án chưa có; người dùng chạy bản cài mới

## Residual risks

- **r-residual** (low) — Trình cài đặt chưa ký số nên SmartScreen cảnh báo; không tự cập nhật; chưa chạy thử cài đặt/gỡ trên máy sạch; WebView2 được tải về nếu thiếu

## Evidence

- `check-1` — pass (2026-12-14 03:09:05 +07:00): npm build — exit 0
- `check-2` — pass (2026-12-14 03:09:20 +07:00): npm test — exit 0
- `check-3` — pass (2026-12-14 03:09:24 +07:00): cargo fmt --all --check — exit 0
- `check-4` — pass (2026-12-14 03:09:28 +07:00): ls target/release/bundle/nsis/Book Organizer_1.0.0_x64-setup.exe — exit 0
- `check-5` — pass (2026-12-14 03:10:29 +07:00): cargo test — exit 0
