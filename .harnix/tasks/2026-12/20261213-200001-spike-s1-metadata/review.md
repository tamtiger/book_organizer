# Spike S1: đọc metadata, phát hiện PDF scan, thumbnail

- **ID:** 20261213-200001-spike-s1-metadata
- **Mode:** lite
- **Epic:** 20261213-195959-v01-foundation
- **Status:** completed/finishing
- **Created:** 2026-12-13 20:00:01 +07:00
- **Updated:** 2026-12-13 22:23:36 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 4/4 met or waived |
| Required checks | 100% | 3/3 passed |
| Residual risks | 3 | r-rust-setup: medium, r-lib-gap: medium, r-isbn-sparse: medium |

## Goal

Spike S1: đọc metadata, phát hiện PDF scan, thumbnail

## Relevant paths

- `docs/spikes/**`
- `spikes/s1-metadata/**`

## Relevant specs

- `docs/03-architecture.md`
- `docs/09-formats-and-test-data.md`

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `.gitignore` | added | - |
| `docs/04-duplicate-detection.md` | modified | +1 / -1 |
| `docs/08-risks-open-questions.md` | modified | +2 / -2 |
| `docs/09-formats-and-test-data.md` | modified | +5 / -5 |
| `docs/spikes/s1-metadata.md` | added | - |
| `spikes/s1-metadata/Cargo.lock` | added | - |
| `spikes/s1-metadata/Cargo.toml` | added | - |
| `spikes/s1-metadata/src/bin/probe.rs` | added | - |
| `spikes/s1-metadata/src/lib.rs` | added | - |
| `spikes/s1-metadata/tests/formats.rs` | added | - |
| `tools/fixtures/generate.py` | added | - |
| `tools/fixtures/tests/test_generate.py` | added | - |

## Acceptance criteria

- [x] `ac-1` (met): Toolchain Rust stable (MSVC) được cài và một crate thử tại `spikes/s1-metadata/` build được bằng `cargo build`.
- [x] `ac-2` (met): Với mỗi định dạng EPUB, PDF, MOBI, AZW3, DJVU, CHM, crate đọc được metadata (tiêu đề, tác giả, ISBN, subject) trên file mẫu, hoặc báo rõ "không đọc được"; kết quả lập thành ma trận ✔/◐/✘ trong báo cáo.
- [x] `ac-3` (met): Crate phát hiện đúng cờ `scan_pdf` trên PDF có lớp text và PDF thuần ảnh (fixture), render được thumbnail trang đầu, và báo thời gian xử lý trung bình mỗi file.
- [x] `ac-4` (met): Báo cáo `docs/spikes/s1-metadata.md` có mục Conclusion nêu rõ giữ Tauri hay chuyển sidecar/đổi stack, kèm cập nhật ma trận ở tài liệu 09 cho các ô ◐.

## Required checks

- [x] `check-1` (focused): cargo test của crate spike S1 (metadata, scan_pdf, thumbnail) — pass (2026-12-13 22:22:42 +07:00)
- [x] `check-2` (focused): Báo cáo spike S1 tồn tại và có mục Conclusion (check thay thế: spike không có test hành vi cho kết luận) — pass (2026-12-13 22:22:44 +07:00)
- [x] `check-3` (full): Bộ test đầy đủ của package spikes/s1-metadata (cargo test) — pass (2026-12-13 22:23:25 +07:00)

## Decisions

- **d-rust-msvc** — Dùng toolchain Rust stable-x86_64-pc-windows-msvc (cần VS Build Tools C++)
  - _Why:_ Tauri trên Windows yêu cầu MSVC; spike dùng cùng toolchain để kết luận có giá trị cho stack thật
- **d-fixture-reuse** — Spike S1 dùng fixture của task fixture-generator (PDF text/scan) và vài file thật do người dùng cung cấp
  - _Why:_ Phụ thuộc task 1 hoàn thành trước; epic chạy theo thứ tự ID
- **d-tauri-confirmed** — Giữ Tauri: S1 xác nhận EPUB/PDF/MOBI/AZW3 đọc được bằng thư viện thuần Rust (99-100% trên file thật)
  - _Why:_ Số liệu probe trên kho thật, xem docs/spikes/s1-metadata.md

## Residual risks

- **r-rust-setup** (medium) — Cài MSVC Build Tools cần quyền admin (UAC) và vài GB dung lượng; có thể phải người dùng xác nhận trên màn hình
- **r-lib-gap** (medium) — Thư viện Rust cho MOBI/AZW3/DJVU/CHM có thể không đủ; kết luận có thể là dùng sidecar hoặc đổi stack
- **r-isbn-sparse** (medium) — ISBN hiếm (0-11%) nên tầng cùng-sách phải dựa vào tiêu đề+tác giả

## Evidence

- skipped (2026-12-13 22:22:36 +07:00): Task contract revised at persisted replan: Loại thư mục target/ khỏi input vì cargo ghi build output vào đó làm digest đổi khi đang chạy; check chưa từng pass
- `check-1` — pass (2026-12-13 22:22:42 +07:00): cargo test --manifest-path spikes/s1-metadata/Cargo.toml — exit 0
- `check-2` — pass (2026-12-13 22:22:44 +07:00): bash -c test -s docs/spikes/s1-metadata.md && grep -q ## Conclusion docs/spikes/s1-metadata.md — exit 0
- skipped (2026-12-13 22:23:19 +07:00): Task contract revised at persisted replan: Gate finish yêu cầu check suite chạy lệnh test của package (cargo test); check-1 chỉ trỏ manifest nên giữ nguyên
- `check-3` — pass (2026-12-13 22:23:25 +07:00): cargo test — exit 0
