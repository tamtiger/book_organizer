# Giảm rác build và thêm công cụ dọn target

- **ID:** 20261217-230350-build-cleanup
- **Mode:** lite
- **Epic:** 20261217-224402-review-v1-followups
- **Status:** completed/finishing
- **Created:** 2026-12-17 23:03:50 +07:00
- **Updated:** 2026-12-17 23:08:12 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 3/3 met or waived |
| Required checks | 100% | 4/4 passed |

## Goal

Giảm dung lượng target/ (debuginfo của crate nội bộ, bản test cũ chất đống) và có công cụ dọn an toàn, đã đo trước/sau.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `Cargo.toml` | modified | +6 / -1 |
| `README.md` | modified | +4 / -1 |
| `tools/check_docs.py` | modified | +2 / -0 |
| `tools/check_profile.py` | added | - |
| `tools/clean_build.py` | added | - |
| `tools/tests/test_clean_build.py` | added | - |

## Acceptance criteria

- [x] `ac-1` (met): Hồ sơ dev/test dùng debuginfo rút gọn và một lần build sạch của bo_core và bo_app chiếm ít nhất 40% dung lượng ít hơn so với hồ sơ cũ (số đo ghi trong evidence).
- [x] `ac-2` (met): tools/clean_build.py mặc định chỉ in kế hoạch dọn và dung lượng sẽ giải phóng (dry-run); với --apply thì chạy cargo clean -p bo_core -p bo_app và xóa target/debug/incremental, không bao giờ xóa gì ngoài thư mục target của repo; có test tự động cho dry-run, apply và chốt an toàn đường dẫn.
- [x] `ac-3` (met): README.md có mục dọn dung lượng build mô tả công cụ và lý do target phình; tools/check_docs.py chạy exit 0.

## Required checks

- [x] `check-suite` (full): Toàn bộ test dự án — pass (2026-12-17 23:07:54 +07:00)
- [x] `chk-clean` (focused): Test công cụ dọn build — pass (2026-12-17 23:07:21 +07:00)
- [x] `chk-docs` (focused): Kiểm liên kết tài liệu — pass (2026-12-17 23:07:22 +07:00)
- [x] `chk-size` (focused): Hồ sơ build dùng debuginfo rút gọn — pass (2026-12-17 23:07:23 +07:00)

## Decisions

- **dec-size** — Đo một lần build sạch với hồ sơ cũ: bo_core 1,1 GB cộng bo_app 537 MB = 1,64 GB; với debug=line-tables-only: 643 MB cộng 197 MB = 0,84 GB (giảm khoảng 49%). Phần lớn 13 GB trước đó là các bản test cũ tích lại (304 file .exe), nên cần thêm công cụ dọn.
  - _Why:_ Đo bằng cargo clean -p bo_core -p bo_app rồi cargo test --no-run, hai lần liên tiếp

## Evidence

- `chk-clean` — pass (2026-12-17 23:07:21 +07:00): python -m pytest tools/tests/test_clean_build.py -q — exit 0
- `chk-docs` — pass (2026-12-17 23:07:22 +07:00): python tools/check_docs.py — exit 0
- `chk-size` — pass (2026-12-17 23:07:23 +07:00): python tools/check_profile.py — exit 0
- `check-suite` — pass (2026-12-17 23:07:54 +07:00): cargo test — exit 0
