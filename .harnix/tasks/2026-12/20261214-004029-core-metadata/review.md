# Trích metadata, phát hiện PDF scan và thumbnail

- **ID:** 20261214-004029-core-metadata
- **Mode:** full
- **Epic:** 20261214-004028-v03-classify-move
- **Status:** completed/finishing
- **Created:** 2026-12-14 00:40:29 +07:00
- **Updated:** 2026-12-14 00:49:17 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 8/8 met or waived |
| Required checks | 100% | 5/5 passed |
| Residual risks | 1 | r-residual: low |

## Goal

Trích metadata, phát hiện PDF scan và thumbnail

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `Cargo.lock` | modified | +532 / -6 |
| `crates/core/Cargo.toml` | modified | +5 / -0 |
| `crates/core/src/bookmeta.rs` | added | - |
| `crates/core/src/dedupe.rs` | modified | +13 / -5 |
| `crates/core/src/lib.rs` | modified | +3 / -0 |
| `crates/core/src/metadata.rs` | added | - |
| `crates/core/src/namehint.rs` | added | - |
| `crates/core/src/service.rs` | modified | +23 / -1 |
| `crates/core/src/similar.rs` | modified | +9 / -3 |
| `crates/core/src/store.rs` | modified | +30 / -2 |
| `crates/core/tests/common/mod.rs` | added | - |
| `crates/core/tests/contract.rs` | modified | +3 / -1 |
| `crates/core/tests/metadata_formats.rs` | added | - |
| `crates/core/tests/metadata_names.rs` | added | - |
| `crates/core/tests/metadata_store.rs` | added | - |
| `crates/core/tests/migration.rs` | modified | +8 / -8 |
| `crates/core/tests/planner.rs` | modified | +1 / -0 |
| `crates/core/tests/service.rs` | modified | +29 / -0 |
| `ui/src/mockApi.ts` | modified | +2 / -2 |
| `ui/src/strings.ts` | modified | +1 / -1 |
| `ui/src/types.ts` | modified | +3 / -1 |
| `ui/tests/screens.test.tsx` | modified | +2 / -2 |

## Acceptance criteria

- [x] `ac-1` (met): Nhận diện định dạng theo cấu trúc, không theo phần mở rộng (`metadata::sniff`): PDF (`%PDF`), DJVU, CHM, MOBI/AZW3 (`BOOKMOBI`/`TEXtREAd` ở byte 60) và EPUB chỉ khi là zip có mục `mimetype` bằng `application/epub+zip`; zip thường, file rỗng và file không tồn tại là `Unknown`.
- [x] `ac-2` (met): Đọc metadata nhúng: EPUB (OPF: tiêu đề, tác giả, ISBN 10/13 đã chuẩn hóa, subject, ngôn ngữ, năm từ `dc:date`), PDF (Info: tiêu đề, tác giả, subject, số trang) và MOBI/AZW3 (tiêu đề, tác giả, ISBN); trường rỗng thành None; tên tiếng Việt có dấu giữ nguyên.
- [x] `ac-3` (met): Độ bền: file hỏng, cắt cụt, rỗng, PDF mã hóa, MOBI gây panic, và PDF lớn hơn giới hạn kích thước (mặc định 300 MB) đều trả `Err` hoặc kết quả có ghi chú (`encrypted`, `too_large`, `drm`) mà không panic, không nạp cả file lớn vào RAM và không làm dừng lần quét.
- [x] `ac-4` (met): Phát hiện PDF scan và thumbnail: trang đầu dưới 20 ký tự chữ (không tính khoảng trắng) và có ít nhất 1 ảnh nhúng thì `is_scan = true`; PDF có text thì false; PDF mã hóa không bị coi là scan; `pdf_thumbnail` trả PNG có cạnh dài nhất không quá `max_px` cho PDF scan, và lỗi tiếng Việt rõ ràng cho PDF không có ảnh nhúng hoặc bộ lọc ảnh chưa hỗ trợ.
- [x] `ac-5` (met): Đoán từ tên file và thư mục (`namehint::parse`): mặc định theo mẫu `Tên sách - Tác giả (năm).ext`, đọc được năm trong ngoặc cuối, đảo thứ tự khi cấu hình `author_title`, tên không có dấu ` - ` chỉ cho tiêu đề, loại hậu tố sao chép, và lấy tên thư mục cha làm gợi ý chủ đề; mọi giá trị đoán được ghi nguồn `filename`.
- [x] `ac-6` (met): Lưu trữ và quét: migration v4 thêm bảng `book_meta` (một dòng mỗi file, có tiêu đề, tác giả, ISBN, subject, ngôn ngữ, năm, định dạng, số trang, `is_scan`, ghi chú, nguồn từng trường, size và mtime lúc đọc); `extract_pending` chỉ đọc file mới hoặc đã đổi size/mtime, hỗ trợ hủy, gộp metadata nhúng với đoán từ tên file (nhúng thắng), không ghi gì vào thư mục được quét; `Service::scan` chạy bước này sau khi hash và `ScanResultDto` có thêm `metadataRead` và `scanPdfs`.
- [x] `ac-7` (met): Điểm metadata (`meta_score`) = số trường tiêu đề, tác giả, ISBN, năm, subject có giá trị từ metadata nhúng; quy tắc giữ bản tiêu chí 3 dùng điểm này nên khi mọi tiêu chí trước bằng nhau bản có metadata nhúng đầy đủ hơn được gợi ý giữ, ở cả nhóm trùng chắc chắn và nhóm nghi trùng.
- [x] `ac-8` (met): Toàn bộ test Rust và giao diện, rustfmt đều sạch; hợp đồng JSON `ScanResultDto` mới được cập nhật ở cả test Rust và kiểu TypeScript.

## Required checks

- [x] `check-1` (focused): Nhận diện định dạng, đọc metadata, độ bền, PDF scan/thumbnail, đoán từ tên (ac-1..ac-5) — pass (2026-12-14 00:48:19 +07:00)
- [x] `check-2` (focused): Bảng book_meta, extract_pending, dịch vụ, meta_score trong quy tắc giữ (ac-6, ac-7) — pass (2026-12-14 00:48:26 +07:00)
- [x] `check-3` (focused): rustfmt (ac-8) — pass (2026-12-14 00:48:28 +07:00)
- [x] `check-4` (focused): Test giao diện (ac-8) — pass (2026-12-14 00:48:39 +07:00)
- [x] `check-5` (full): Toàn bộ test workspace (ac-8) — pass (2026-12-14 00:49:01 +07:00)

## Decisions

- **d-lopdf-no-pdfium** — Thumbnail PDF chỉ lấy ảnh nhúng ở trang đầu (đủ cho PDF scan, phần lớn kho); PDF có text không có thumbnail ở v0.3
  - _Why:_ Spike S1: 43/45 PDF scan có thumbnail; dựng trang text cần pdfium (DLL ngoài) hoặc Windows.Data.Pdf, hoãn tới v1.0 nếu cần
- **d-name-order** — Mẫu tên mặc định để đoán là Tên sách - Tác giả (năm) đúng mẫu người dùng; đổi được bằng cấu hình author_title
  - _Why:_ Người dùng đã chọn mẫu này làm chuẩn đặt tên; ngược lại vẫn phải cấu hình được vì kho cũ trộn hai kiểu
- **d-meta-after-hash** — Đọc metadata chạy sau hash trong cùng lần quét, đọc theo từng file có size/mtime thay đổi
  - _Why:_ Giữ quét nhanh và phần hash không bị chậm bởi parser; PDF tốn thời gian nhất nên chỉ đọc khi cần

## Residual risks

- **r-residual** (low) — Metadata không được mang theo khi file đổi tên (đọc lại, chi phí PDF ~220 ms); thumbnail chỉ cho PDF scan có ảnh nhúng (bộ lọc CCITT/JBIG2 chưa hỗ trợ); đoán tên file có thể sai khi tên không theo mẫu Tên - Tác giả

## Evidence

- `check-1` — pass (2026-12-14 00:48:19 +07:00): cargo test -p bo_core --test metadata_formats --test metadata_names — exit 0
- `check-2` — pass (2026-12-14 00:48:26 +07:00): cargo test -p bo_core --test metadata_store --test dedupe --test service --test contract --test migration — exit 0
- `check-3` — pass (2026-12-14 00:48:28 +07:00): cargo fmt --all --check — exit 0
- `check-4` — pass (2026-12-14 00:48:39 +07:00): npm test — exit 0
- `check-5` — pass (2026-12-14 00:49:01 +07:00): cargo test — exit 0
