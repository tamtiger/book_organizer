# Lõi Rust: kho SQLite, scanner và hasher theo phễu

- **ID:** 20261213-223644-core-scan-hash
- **Mode:** full
- **Epic:** 20261213-223643-v01-core
- **Status:** completed/finishing
- **Created:** 2026-12-13 22:36:44 +07:00
- **Updated:** 2026-12-13 22:48:22 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 8/8 met or waived |
| Required checks | 100% | 3/3 passed |
| Residual risks | 4 | r-rusqlite-build: low, r-locked-test: low, r-fileid-fat: low, r-perf-unmeasured: low |

## Goal

Lõi Rust: kho SQLite, scanner và hasher theo phễu

## Relevant paths

- `Cargo.toml`
- `crates/core/**`
- `tools/e2e/**`

## Relevant specs

- `docs/02-requirements.md`
- `docs/03-architecture.md`
- `docs/04-duplicate-detection.md`
- `docs/spikes/s1-metadata.md`
- `docs/spikes/s3-drives-pcloud.md`

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `Cargo.lock` | added | - |
| `Cargo.toml` | added | - |
| `crates/core/Cargo.toml` | added | - |
| `crates/core/src/bin/bo-cli.rs` | added | - |
| `crates/core/src/control.rs` | added | - |
| `crates/core/src/hasher.rs` | added | - |
| `crates/core/src/lib.rs` | added | - |
| `crates/core/src/scanner.rs` | added | - |
| `crates/core/src/store.rs` | added | - |
| `crates/core/tests/hasher.rs` | added | - |
| `crates/core/tests/scanner.rs` | added | - |
| `crates/core/tests/store.rs` | added | - |
| `rustfmt.toml` | added | - |
| `tools/e2e/check_scan.py` | added | - |

## Acceptance criteria

- [x] `ac-1` (met): Kho SQLite: `Store::open(đường_dẫn)` tạo file DB với `PRAGMA user_version = 1` và các bảng `roots`, `scan_runs`, `files`; mở lại DB cũ giữ nguyên dữ liệu; DB có `user_version` lớn hơn bản app hỗ trợ bị từ chối bằng lỗi `NewerSchema` và không bị sửa.
- [x] `ac-2` (met): Scanner ghi cho mỗi file: size, mtime, đuôi chữ thường, volume_id, file_id (khác 0) và link_count; hai hardlink có cùng (volume_id, file_id) và link_count 2; junction/symlink không được đi theo và được đánh cờ `reparse`; file có thuộc tính offline/recall được đánh cờ `cloud_only` và nội dung của nó không bao giờ được mở.
- [x] `ac-3` (met): Scan không dừng khi gặp file không đọc được: file bị khóa độc quyền được ghi `status = error` với lý do `locked`, các file còn lại vẫn được quét và lần quét kết thúc `completed`; đường dẫn dài hơn 260 ký tự được quét; tên file được lưu kèm bản chuẩn hóa NFC để so khớp.
- [x] `ac-4` (met): Quét tôn trọng loại trừ: các glob người dùng đưa vào và mặc định `$RECYCLE.BIN`, `System Volume Information` không xuất hiện trong bảng `files`.
- [x] `ac-5` (met): Hasher theo phễu: file có dung lượng duy nhất và file rỗng không được hash; file cùng dung lượng được hash đầu+cuối 64 KB; chỉ file cùng dung lượng và cùng hash đầu+cuối mới được hash toàn bộ bằng BLAKE3; hai file cùng size, cùng đầu và cuối nhưng khác ở giữa có `hash_full` khác nhau; hai đường dẫn hardlink của cùng một file chỉ bị hash một lần.
- [x] `ac-6` (met): Cache: quét lại cây không đổi hash 0 file và không đọc lại nội dung file nào; file đổi tên hoặc di chuyển trong cùng ổ giữ nguyên hash (khớp volume_id, file_id, size, mtime) mà không hash lại; file đổi size hoặc mtime được hash lại.
- [x] `ac-7` (met): Điều khiển và tiến độ: `ScanControl` hủy được lần quét đang chạy, kết quả đã quét vẫn nằm trong DB và lần quét sau tiếp tục được; callback tiến độ báo số file đã thấy và đã hash tăng đơn điệu; mặc định hash 1 luồng.
- [x] `ac-8` (met): CLI `bo-cli scan <thư_mục>... --db <file>` chạy trên fixture do `tools/fixtures/generate.py` sinh, thoát mã 0 và in tóm tắt; kết quả trong DB khớp `expected.json`: các file nhóm `exact_dup` có cùng `hash_full`, hai file nhóm `same_size_diff_content` có `hash_full` khác nhau, file nhóm `empty_files` không có hash, hai file nhóm `hardlink` có cùng file_id.

## Required checks

- [x] `check-1` (focused): Test tích hợp của lõi: store, scanner, hasher (ac-1..ac-7) — pass (2026-12-13 22:47:13 +07:00)
- [x] `check-2` (focused): E2E: sinh fixture bằng generate.py, chạy bo-cli scan, đối chiếu expected.json qua sqlite3 (ac-8) — pass (2026-12-13 22:47:21 +07:00)
- [x] `check-3` (full): Toàn bộ bộ test của package bo_core — pass (2026-12-13 22:47:28 +07:00)

## Decisions

- **d-layout** — Cargo workspace ở gốc repo, package lõi tại crates/core (lib bo_core + bin bo-cli); spikes/ nằm ngoài workspace
  - _Why:_ Tauri sẽ thêm src-tauri vào cùng workspace ở task sau; spike giữ độc lập
- **d-deps** — Dùng rusqlite (bundled), blake3, globset, unicode-normalization, windows-sys, serde_json
  - _Why:_ Phù hợp tài liệu 03 (SQLite, BLAKE3, NFC); windows-sys lấy file ID, link_count và thuộc tính trong một lần gọi GetFileInformationByHandle
- **d-volume-id** — volume_id lưu số serial của volume (hex) lấy từ GetFileInformationByHandle
  - _Why:_ Đủ để nhận diện ổ theo FR-1b cho v0.1; volume GUID và ngoại tuyến đầy đủ làm sau
- **d-one-thread** — Hash mặc định 1 luồng; có tham số số luồng nhưng không bật nhiều luồng trong v0.1
  - _Why:_ Spike S3: đọc 4 luồng trên HDD external chậm hơn 1 luồng 46%

## Residual risks

- **r-rusqlite-build** (low) — rusqlite bundled cần biên dịch C bằng MSVC; thời gian build lần đầu lâu
- **r-locked-test** (low) — Test file bị khóa dùng handle share mode 0, chỉ chạy được trên Windows
- **r-fileid-fat** (low) — Gom hardlink theo (volume_id,file_id): ổ không cấp file ID ổn định (exFAT/FAT32, một số NAS) thì mỗi đường dẫn bị coi là file riêng; chỉ ảnh hưởng độ chính xác nhận diện hardlink.
- **r-perf-unmeasured** (low) — Chưa đo hiệu năng quét lớn: mới test trên fixture nhỏ; SQL IDENT dùng COALESCE nên không tận dụng chỉ mục files_identity. Cần benchmark vài trăm nghìn file ở task sau.

## Evidence

- `check-1` — pass (2026-12-13 22:47:13 +07:00): cargo test --test store --test scanner --test hasher — exit 0
- `check-2` — pass (2026-12-13 22:47:21 +07:00): python -B tools/e2e/check_scan.py — exit 0
- `check-3` — pass (2026-12-13 22:47:28 +07:00): cargo test — exit 0
