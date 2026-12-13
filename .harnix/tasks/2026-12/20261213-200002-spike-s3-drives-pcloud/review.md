# Spike S3: hành vi HDD external và pCloud Sync trên máy thật

- **ID:** 20261213-200002-spike-s3-drives-pcloud
- **Mode:** lite
- **Epic:** 20261213-195959-v01-foundation
- **Status:** completed/finishing
- **Created:** 2026-12-13 20:00:02 +07:00
- **Updated:** 2026-12-13 22:31:00 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 3/3 met or waived |
| Required checks | 100% | 3/3 passed |
| Residual risks | 2 | r-user-paths: medium, r-usb-hdd-detect: medium |

## Goal

Spike S3: hành vi HDD external và pCloud Sync trên máy thật

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `.gitignore` | added | - |
| `docs/04-duplicate-detection.md` | modified | +1 / -1 |
| `docs/08-risks-open-questions.md` | modified | +3 / -3 |
| `docs/09-formats-and-test-data.md` | modified | +5 / -5 |
| `docs/10-multi-drive-and-pcloud.md` | modified | +2 / -2 |
| `docs/spikes/s1-metadata.md` | added | - |
| `docs/spikes/s3-drives-pcloud.md` | added | - |
| `spikes/s1-metadata/Cargo.lock` | added | - |
| `spikes/s1-metadata/Cargo.toml` | added | - |
| `spikes/s1-metadata/src/bin/probe.rs` | added | - |
| `spikes/s1-metadata/src/lib.rs` | added | - |
| `spikes/s1-metadata/tests/formats.rs` | added | - |
| `spikes/s3-drives/src/probe.py` | added | - |
| `spikes/s3-drives/tests/test_probe.py` | added | - |
| `tools/fixtures/generate.py` | added | - |
| `tools/fixtures/tests/test_generate.py` | added | - |

## Acceptance criteria

- [x] `ac-1` (met): Script chỉ-đọc `spikes/s3-drives/src/probe.py` nhận đường dẫn ổ external và thư mục pCloud Sync, không ghi/xóa/di chuyển file nào, xuất JSON gồm: volume GUID, loại ổ, hệ thống file, hỗ trợ file ID, có `$RECYCLE.BIN` không (kèm cấu hình Thùng rác của ổ: NukeOnDelete và dung lượng tối đa), link_count và thuộc tính offline/recall của file mẫu.
- [x] `ac-2` (met): Đo trên ổ external thật của người dùng: tốc độ đọc tuần tự 1 luồng so với 4 luồng, và đọc 64 KB đầu của file không làm đổi thuộc tính hay kích thước cấp phát. Phần pCloud Sync được người dùng yêu cầu bỏ qua trong spike này và ghi là chưa kiểm chứng.
- [x] `ac-3` (met): Báo cáo `docs/spikes/s3-drives-pcloud.md` có mục Conclusion nêu Thùng rác có dùng được trên ổ external (dựa trên cấu hình và truy vấn Thùng rác, chưa xóa thử), tốc độ đọc song song trên HDD, và nói rõ phần pCloud chưa kiểm chứng; kèm đề xuất cập nhật FR-15 và tài liệu 10.

## Required checks

- [x] `check-1` (focused): Unit test của probe.py trên thư mục tạm (chỉ-đọc, cấu trúc JSON, không ghi vào thư mục quét) — pass (2026-12-13 22:30:50 +07:00)
- [x] `check-2` (focused): Báo cáo spike S3 tồn tại và có mục Conclusion (check thay thế: số đo là thủ công trên máy thật, bằng chứng là báo cáo) — pass (2026-12-13 22:30:50 +07:00)
- [x] `check-3` (full): Bộ test đầy đủ của package Rust hiện có (cargo test), chặn hồi quy khi thêm spike S3 — pass (2026-12-13 22:30:51 +07:00)

## Decisions

- **d-readonly** — Spike S3 chỉ đọc; không tạo/xóa file trên ổ external hay thư mục pCloud
  - _Why:_ Dữ liệu thật của người dùng; kiểm tra Thùng rác dùng file thử do spike tự tạo trong thư mục tạm cục bộ, không trên pCloud
- **d-pcloud-skipped** — Spike S3 bỏ qua pCloud theo lựa chọn của người dùng; phần pCloud ở tài liệu 10 vẫn là giả định chưa kiểm chứng
  - _Why:_ Người dùng không cung cấp đường dẫn thư mục pCloud Sync; chạy lại probe.py khi có

## Residual risks

- **r-user-paths** (medium) — Cần người dùng cung cấp chữ ổ HDD external và đường dẫn thư mục pCloud Sync, và cắm ổ khi chạy
- **r-usb-hdd-detect** (medium) — Không phát hiện HDD qua MediaType/DriveType trên ổ USB; cần mặc định chậm hoặc đo nhanh

## Evidence

- skipped (2026-12-13 22:30:38 +07:00): Task contract revised at persisted replan: Người dùng chọn bỏ qua pCloud trong spike S3 (không cung cấp đường dẫn thư mục pCloud Sync); thu hẹp tiêu chí về phạm vi thật
- skipped (2026-12-13 22:30:39 +07:00): Task contract revised at persisted replan: Đồng bộ với ac-2: pCloud chưa kiểm chứng; spike không ghi dữ liệu nên không xóa thử Thùng rác
- `check-1` — pass (2026-12-13 22:30:50 +07:00): python -B -m unittest discover -s spikes/s3-drives/tests — exit 0
- `check-2` — pass (2026-12-13 22:30:50 +07:00): bash -c test -s docs/spikes/s3-drives-pcloud.md && grep -q ## Conclusion docs/spikes/s3-drives-pcloud.md — exit 0
- `check-3` — pass (2026-12-13 22:30:51 +07:00): cargo test — exit 0
