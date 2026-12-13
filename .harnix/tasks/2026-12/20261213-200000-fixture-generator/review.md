# Bộ sinh fixture kiểm thử tổng hợp

- **ID:** 20261213-200000-fixture-generator
- **Mode:** lite
- **Epic:** 20261213-195959-v01-foundation
- **Status:** completed/finishing
- **Created:** 2026-12-13 20:00:00 +07:00
- **Updated:** 2026-12-13 22:12:33 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 3/3 met or waived |
| Required checks | 100% | 1/1 passed |
| Residual risks | 1 | r-windows-only: low |

## Goal

Bộ sinh fixture kiểm thử tổng hợp

## Relevant paths

- `tools/fixtures/**`

## Relevant specs

- `docs/09-formats-and-test-data.md`

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `tools/fixtures/__pycache__/generate.cpython-314.pyc` | added | - |
| `tools/fixtures/generate.py` | added | - |
| `tools/fixtures/tests/__pycache__/test_generate.cpython-314.pyc` | added | - |
| `tools/fixtures/tests/test_generate.py` | added | - |

## Acceptance criteria

- [x] `ac-1` (met): Lệnh `python tools/fixtures/generate.py <thư_mục_đích>` tạo cây fixture gồm các nhóm ca của tài liệu 09 (trùng chính xác khác tên, cùng tên khác nội dung, Unicode NFC/NFD, file 0 byte, cùng sách khác phiên bản và khác định dạng, PDF có text và PDF scan giả lập) và ghi `expected.json` mô tả kết quả mong đợi cho từng ca.
- [x] `ac-2` (met): Các ca đặc thù Windows (hardlink, junction, symlink, đường dẫn dài hơn 260 ký tự, file bị khóa, thuộc tính offline giả lập) được tạo khi môi trường cho phép; nếu không tạo được thì ghi trạng thái `skipped` kèm lý do trong `expected.json`, generator không lỗi.
- [x] `ac-3` (met): Generator xác định (cùng `--seed` cho cây thư mục và hash giống hệt) và an toàn: từ chối thư mục đích không rỗng, không bao giờ ghi hoặc xóa ngoài thư mục đích.

## Required checks

- [x] `check-1` (focused): Unit test của generator: cấu trúc fixture, expected.json, ca Windows (có skip), tính xác định và an toàn thư mục đích — pass (2026-12-13 22:12:20 +07:00)

## Decisions

- **d-python** — Fixture generator viết bằng Python (công cụ dev, không vào bản cài)
  - _Why:_ Python 3.14 có sẵn; hardlink, junction, khóa file dựng được bằng thư viện chuẩn; không phụ thuộc quyết định stack Tauri
- **d-generated** — Fixture được sinh lúc chạy, không commit dữ liệu sinh ra
  - _Why:_ Tránh file lớn và file có bản quyền trong repo; cùng seed cho cùng kết quả
- **d-single-module** — generate.py giữ trong một module (~400 dòng)
  - _Why:_ Công cụ dev độc lập, các builder dùng chung _Builder và helper đường dẫn; tách file chưa có lợi lúc này, sẽ tách nếu thêm nhóm ca mới

## Residual risks

- **r-windows-only** (low) — Ca hardlink/junction/khóa file phụ thuộc quyền và hệ thống file; môi trường CI khác có thể không tạo được

## Evidence

- `check-1` — pass (2026-12-13 22:12:20 +07:00): python -m unittest discover -s tools/fixtures/tests — exit 0
