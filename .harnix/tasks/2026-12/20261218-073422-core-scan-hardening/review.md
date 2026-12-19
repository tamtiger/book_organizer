# Cứng hóa quét: lọc đuôi file, gộp thư mục gốc chồng nhau, thư mục offline, tốc độ quét

- **ID:** 20261218-073422-core-scan-hardening
- **Mode:** full
- **Epic:** 20261218-073421-explore-v1-improvements
- **Status:** completed/finishing
- **Created:** 2026-12-18 07:34:22 +07:00
- **Updated:** 2026-12-19 16:28:48 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 7/7 met or waived |
| Required checks | 100% | 8/8 passed |

## Goal

Sửa L10, L2, L1, L9, B5 trong lõi quét theo spec.md của epic: lọc đuôi file, gộp thư mục gốc chồng nhau, quét nhanh khi nhiều file cùng dung lượng, thư mục gốc offline không chặn cả lần quét, file lỗi quét xem được.

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `CHANGELOG.md` | modified | +5 / -0 |
| `crates/core/src/lib.rs` | modified | +1 / -0 |
| `crates/core/src/mover/mod.rs` | modified | +3 / -0 |
| `crates/core/src/mover/plan.rs` | modified | +7 / -1 |
| `crates/core/src/planner.rs` | modified | +3 / -0 |
| `crates/core/src/scanner.rs` | modified | +29 / -41 |
| `crates/core/src/scanner_roots.rs` | added | - |
| `crates/core/src/service/dto.rs` | modified | +11 / -0 |
| `crates/core/src/service/mod.rs` | modified | +56 / -5 |
| `crates/core/src/settings.rs` | modified | +27 / -0 |
| `crates/core/src/testing.rs` | modified | +10 / -0 |
| `crates/core/tests/contract.rs` | modified | +4 / -2 |
| `crates/core/tests/embed_cache.rs` | modified | +6 / -3 |
| `crates/core/tests/export.rs` | modified | +2 / -2 |
| `crates/core/tests/rename_apply.rs` | modified | +8 / -8 |
| `crates/core/tests/rename_service.rs` | modified | +1 / -1 |
| `crates/core/tests/scan_hardening.rs` | added | - |
| `crates/core/tests/scanner.rs` | modified | +1 / -0 |
| `crates/core/tests/service.rs` | modified | +2 / -2 |
| `crates/core/tests/suggestions.rs` | modified | +1 / -1 |
| `crates/core/tests/topics.rs` | modified | +1 / -1 |
| `src-tauri/src/core.rs` | modified | +5 / -1 |
| `src-tauri/src/lib.rs` | modified | +9 / -2 |
| `src-tauri/tests/core.rs` | modified | +2 / -1 |
| `ui/src/api.ts` | modified | +4 / -0 |
| `ui/src/mockApi.ts` | modified | +12 / -4 |
| `ui/src/strings.ts` | modified | +2 / -0 |
| `ui/src/types.ts` | modified | +11 / -0 |
| `ui/tests/fakes.ts` | modified | +2 / -0 |
| `ui/tests/newbooks.test.tsx` | modified | +1 / -1 |
| `ui/tests/organize.test.tsx` | modified | +1 / -1 |
| `ui/tests/screens.test.tsx` | modified | +4 / -3 |
| `ui/tests/settings.test.tsx` | modified | +1 / -1 |
| `ui/tests/uifixes.test.tsx` | modified | +2 / -2 |

## Acceptance criteria

- [x] `ac-1` (met): Cài đặt có `scanExtensions` (mặc định pdf, epub, mobi, azw3, djvu, chm; txt và docx chỉ khi người dùng bật). Quét chỉ lập chỉ mục file có đuôi trong danh sách: `.jpg`, `.exe`, `.opf` trùng nhau không tạo nhóm trùng. `validate` từ chối danh sách rỗng hoặc đuôi không hợp lệ; dữ liệu cài đặt cũ không có trường này vẫn nạp được với mặc định.
- [x] `ac-2` (met): Quét lại với bộ lọc hẹp hơn xóa các dòng DB nằm ngoài bộ lọc (không đụng file trên đĩa); dòng còn trong bộ lọc giữ nguyên hash, metadata và gán chủ đề.
- [x] `ac-3` (met): Thư mục gốc được chuẩn hóa (đường dẫn tuyệt đối, bỏ dấu `\` cuối, không phân biệt hoa thường) và gốc nằm trong gốc khác được gộp trước khi quét; mỗi file vật lý đúng một dòng; DB cũ có gốc chồng nhau được gộp sau một lần quét hoàn tất; dung lượng thu hồi ở xem trước không bị đếm gấp.
- [x] `ac-4` (met): Truy vấn CARRY_OVER dùng chỉ mục `files_identity`: `EXPLAIN QUERY PLAN` không còn quét theo `files_size`; quét lần đầu 6.000 file cùng dung lượng không chậm hơn 3 lần so với 6.000 file khác dung lượng; kết quả quét không đổi (cùng số dòng, hash carry-over vẫn đúng khi đổi tên).
- [x] `ac-5` (met): Thư mục gốc offline không làm cả lần quét bị từ chối: các gốc còn lại được quét, `ScanResultDto` có `offlineRoots`, `roots.online` được ghi 0 rồi 1 khi trở lại, dòng của gốc offline không bị dọn; xem trước và áp dụng file thuộc gốc offline báo `blocked` với lý do `root_offline`; mọi gốc đều offline thì vẫn trả `root_not_found`.
- [x] `ac-6` (met): `Service::scan_errors` trả danh sách file lỗi khi quét (đường dẫn, lý do locked, access_denied, unreadable); lệnh Tauri `scan_errors`, `types.ts`, `api.ts`, `mockApi.ts` đồng bộ và test hợp đồng xanh.
- [x] `ac-7` (met): Không hồi quy: test Rust toàn workspace, clippy, rustfmt, kiểm tra tài liệu và test giao diện đều sạch.

## Required checks

- [x] `check-1` (focused): Test cứng hóa quét: lọc đuôi, gộp gốc, chỉ mục, gốc offline, lỗi quét (ac-1..ac-5) — pass (2026-12-19 16:27:15 +07:00)
- [x] `check-2` (focused): Lệnh Tauri scan_errors và DTO (ac-6) — pass (2026-12-19 16:27:21 +07:00)
- [x] `check-3` (focused): Test hợp đồng giao diện và Rust khớp nhau (ac-6) — pass (2026-12-19 16:27:26 +07:00)
- [x] `check-4` (focused): Toàn bộ test giao diện (ac-7) — pass (2026-12-19 16:27:43 +07:00)
- [x] `check-5` (focused): clippy không cảnh báo (ac-7) — pass (2026-12-19 16:27:48 +07:00)
- [x] `check-6` (focused): rustfmt (ac-7) — pass (2026-12-19 16:27:51 +07:00)
- [x] `check-7` (focused): Tài liệu khớp code (ac-7) — pass (2026-12-19 16:27:54 +07:00)
- [x] `check-8` (full): Toàn bộ test workspace (ac-7) — pass (2026-12-19 16:28:28 +07:00)

## Decisions

- **d-ext-filter** — Bộ lọc đuôi là cài đặt `scanExtensions`, áp ở lúc quét (ScanOptions.extensions; rỗng = không lọc cho bo-cli)
  - _Why:_ Lọc ở nguồn nên mọi màn hình và nhóm trùng nhất quán; dòng cũ ngoài bộ lọc bị dọn ở lần quét hoàn tất kế tiếp, không đụng file trên đĩa
- **d-root-normalize** — Chuẩn hóa gốc trong scanner_roots.rs: tuyệt đối, bỏ dấu phân cách cuối, so sánh không phân biệt hoa thường, gộp gốc nằm trong gốc khác; gốc DB cũ nằm trong gốc vừa quét bị gộp sau quét hoàn tất
  - _Why:_ scanner.rs đã 493 dòng nên tách module mới để giữ giới hạn 500 dòng; không dùng canonicalize để khỏi đổi nghĩa junction
- **d-carry-index** — Sửa L1 bằng INDEXED BY files_identity trong truy vấn con, không thêm migration
  - _Why:_ Chỉ mục đã có; sửa bộ lập kế hoạch truy vấn rẻ hơn và không đổi schema
- **d-offline** — Gốc offline: bỏ qua có cảnh báo, ghi roots.online, apply/preview chặn bằng lý do root_offline
  - _Why:_ Rút ổ ngoài là kịch bản thường gặp; không được dọn dòng của gốc offline vì file vẫn tồn tại
- **d-shell-plumbing** — Member này thêm lệnh Tauri scan_errors và kiểu giao diện đủ để hợp đồng khớp; màn hình hiển thị để member ui-polish-a11y
  - _Why:_ Test hợp đồng buộc Rust, types.ts, api.ts, mockApi.ts đổi cùng nhau

## Evidence

- `check-1` — pass (2026-12-19 16:27:15 +07:00): cargo test -p bo_core --test scan_hardening — exit 0
- `check-2` — pass (2026-12-19 16:27:21 +07:00): cargo test -p bo_app — exit 0
- `check-3` — pass (2026-12-19 16:27:26 +07:00): npm test -- contract — exit 0
- `check-4` — pass (2026-12-19 16:27:43 +07:00): npm test — exit 0
- `check-5` — pass (2026-12-19 16:27:48 +07:00): cargo clippy --workspace --all-targets -- -D warnings — exit 0
- `check-6` — pass (2026-12-19 16:27:51 +07:00): cargo fmt --all --check — exit 0
- `check-7` — pass (2026-12-19 16:27:54 +07:00): python tools/check_docs.py — exit 0
- `check-8` — pass (2026-12-19 16:28:28 +07:00): cargo test — exit 0
