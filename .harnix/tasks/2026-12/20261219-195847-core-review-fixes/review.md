# Sửa lõi: giữ dữ liệu khi lọc đuôi, gộp gốc, so khớp Unicode, gốc offline

- **ID:** 20261219-195847-core-review-fixes
- **Mode:** full
- **Epic:** 20261219-195846-review-explore-fixes
- **Status:** completed/finishing
- **Created:** 2026-12-19 19:58:47 +07:00
- **Updated:** 2026-12-19 20:15:57 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 11/11 met or waived |
| Required checks | 100% | 10/10 passed |

## Goal

Sửa lõi: giữ dữ liệu khi lọc đuôi, gộp gốc, so khớp Unicode, gốc offline

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `CHANGELOG.md` | modified | +6 / -0 |
| `crates/core/src/bin/bo-cli.rs` | modified | +9 / -1 |
| `crates/core/src/executor.rs` | modified | +40 / -6 |
| `crates/core/src/hasher.rs` | modified | +23 / -0 |
| `crates/core/src/lib.rs` | modified | +2 / -0 |
| `crates/core/src/mover/names.rs` | modified | +10 / -0 |
| `crates/core/src/mover/plan.rs` | modified | +1 / -1 |
| `crates/core/src/mover/undo.rs` | modified | +3 / -0 |
| `crates/core/src/scanner.rs` | modified | +5 / -23 |
| `crates/core/src/scanner_roots.rs` | modified | +140 / -32 |
| `crates/core/src/service/mod.rs` | modified | +10 / -2 |
| `crates/core/src/service_move.rs` | modified | +12 / -33 |
| `crates/core/src/service_new.rs` | modified | +1 / -1 |
| `crates/core/src/service_roots.rs` | added | - |
| `crates/core/src/sysdirs.rs` | added | - |
| `crates/core/tests/review_apply_fixes.rs` | added | - |
| `crates/core/tests/review_fixes.rs` | added | - |
| `crates/core/tests/scan_hardening.rs` | modified | +27 / -11 |
| `src-tauri/src/core.rs` | modified | +20 / -7 |
| `src-tauri/src/lib.rs` | modified | +15 / -3 |
| `src-tauri/tests/core.rs` | modified | +50 / -0 |
| `ui/src/api.ts` | modified | +7 / -0 |
| `ui/src/mockApi.ts` | modified | +12 / -0 |
| `ui/src/strings.ts` | modified | +1 / -1 |
| `ui/src/types.ts` | modified | +8 / -0 |
| `ui/tests/fakes.ts` | modified | +2 / -0 |
| `ui/tests/screens.test.tsx` | modified | +2 / -0 |

## Acceptance criteria

- [x] `ac-1` (met): R1: quét lại với bộ lọc đuôi hẹp hơn KHÔNG xóa dòng `files` có `assignments`, `book_meta` hoặc ghi chú: dòng đó được giữ và đánh `status = 'filtered'`, loại khỏi nhóm trùng, nghi trùng, kế hoạch, xem trước, thống kê thu hồi và `scan_errors`. Bật lại đuôi rồi quét lại đưa dòng về `ok` với chủ đề, ghi chú còn nguyên. Dòng ngoài bộ lọc không có dữ liệu người dùng vẫn bị dọn như cũ; DB cũ đã quét mọi đuôi (txt, docx có chủ đề) nâng cấp không mất dữ liệu. File trên đĩa không bị đụng tới.
- [x] `ac-2` (met): R2: `absorb_old_roots` không xóa dòng của gốc cũ khi một thư mục con của nó đọc lỗi trong lần quét gốc cha: dòng không ghép được hoặc nằm dưới thư mục `protected` được giữ nguyên cùng `assignments`/`book_meta`; chỉ dòng đã ghép được mới chuyển dữ liệu rồi xóa. Có test tái hiện: gốc cũ có chủ đề, quét gốc cha với thư mục con đọc lỗi.
- [x] `ac-3` (met): R3: đường dẫn gốc so khớp bằng MỘT quy tắc gập hoa thường Unicode duy nhất ở `upsert_root`, `mark_offline` và ghép trong `absorb_old_roots` (không còn `COLLATE NOCASE` chỉ ASCII lệch với `to_lowercase`): gõ lại `d:\đại học` cho gốc đã lưu `D:\Đại học` không tạo dòng gốc thứ hai, không mất `assignments`, `mark_offline` tìm đúng dòng. Có test với tiếng Việt có chữ Đ.
- [x] `ac-4` (met): R6: `watch_tick` truyền cả gốc offline cho dịch vụ để `roots.online` được cập nhật ở lần quét của watcher; có `Service::forget_root(root_id)` và lệnh Tauri `forget_root` chỉ xóa dòng DB của gốc đang offline (từ chối gốc online bằng mã lỗi, không đụng file trên đĩa); sau khi quên, nhóm trùng không còn bản ma của gốc đó; `types.ts`, `api.ts`, `mockApi.ts` đồng bộ và test hợp đồng xanh.
- [x] `ac-5` (met): R8: `dest_system_dir` áp dụng cho cả `preview_move_to`/`apply_move_to` (đích chính xác); nhận diện tên ngắn 8.3, đuôi dấu chấm và chia sẻ quản trị (`\\localhost\c$\Windows`); test không phụ thuộc môi trường máy (tiêm danh sách thư mục hệ thống hoặc đặt biến môi trường trong test, dùng thư mục tạm riêng).
- [x] `ac-6` (met): R9: hoàn tác lô `interrupted`/`cancelled` cho trạng thái cuối nhất quán: lô di chuyển và lô xóa không còn op `done` thành `nothing_done` (không còn `interrupted` hay `undone` sai nghĩa); không mất khả năng hoàn tác lần hai khi còn op `done`.
- [x] `ac-7` (met): R10: việc băm bản giữ trong `has_surviving_copy` kiểm `ctl` nên Hủy có hiệu lực giữa chừng (dừng, không xóa gì thêm); kiểm bản bị xóa vẫn bằng size và mtime là rủi ro đã biết, ghi trong quyết định.
- [x] `ac-8` (met): R11: `Service::scan_errors` chỉ trả lỗi của gốc còn quét và của lần quét cuối cùng; số lỗi trong `ScanResultDto` khớp danh sách (lỗi băm được liệt kê hoặc đếm riêng rõ ràng) nên không còn "N lỗi" mà danh sách rỗng.
- [x] `ac-9` (met): R12 (lõi): test `scanning_many_same_size_files_is_not_quadratic` không còn phụ thuộc so sánh thời gian đồng hồ (kiểm số thao tác hoặc ngưỡng rất rộng trên quy mô nhỏ hơn); `bo-cli` quét dùng cùng bộ lọc đuôi mặc định như GUI hoặc có cờ rõ ràng để tắt.
- [x] `ac-10` (met): R13: `twin()` (`mover/plan.rs`) hoạt động cho đích ở gốc ổ đĩa (`D:\`): khóa dựng đúng, phát hiện bản sinh đôi NFC; có test.
- [x] `ac-11` (met): Không hồi quy: test Rust toàn workspace, clippy, rustfmt, kiểm tra tài liệu và test hợp đồng giao diện đều sạch.

## Required checks

- [x] `check-1` (focused): Test sửa lõi: giữ dữ liệu khi lọc, gộp gốc, hoa thường Unicode, gốc offline, forget_root, lỗi quét, twin (ac-1,2,3,4,10,11) — pass (2026-12-19 20:14:02 +07:00)
- [x] `check-2` (focused): Test áp dụng: thư mục hệ thống, trạng thái lô, hủy khi băm (ac-5,6,7) — pass (2026-12-19 20:14:09 +07:00)
- [x] `check-3` (focused): Test scan_hardening cập nhật không phụ thuộc đồng hồ và bo-cli (ac-9) — pass (2026-12-19 20:14:18 +07:00)
- [x] `check-4` (focused): Lệnh Tauri forget_root và watcher (ac-4) — pass (2026-12-19 20:14:31 +07:00)
- [x] `check-5` (focused): Hợp đồng giao diện và Rust khớp nhau (ac-4) — pass (2026-12-19 20:14:37 +07:00)
- [x] `check-6` (focused): Toàn bộ test giao diện (ac-11) — pass (2026-12-19 20:14:55 +07:00)
- [x] `check-7` (focused): clippy không cảnh báo (ac-11) — pass (2026-12-19 20:15:01 +07:00)
- [x] `check-8` (focused): rustfmt (ac-11) — pass (2026-12-19 20:15:04 +07:00)
- [x] `check-9` (focused): Tài liệu khớp code (ac-11) — pass (2026-12-19 20:15:08 +07:00)
- [x] `check-10` (full): Toàn bộ test workspace (ac-11) — pass (2026-12-19 20:15:29 +07:00)

## Decisions

- **d-filtered** — Dòng ngoài bộ lọc nhưng có dữ liệu người dùng được giữ với status='filtered' thay vì xóa; mọi truy vấn nhóm, nghi trùng, kế hoạch, thống kê loại filtered
  - _Why:_ Không mất chủ đề và ghi chú khi người dùng đổi bộ lọc; bật lại khôi phục được; dòng không có dữ liệu vẫn được dọn
- **d-victim-check** — Bản bị xóa vẫn kiểm bằng size và mtime, không băm lại
  - _Why:_ Băm lại mọi bản trùng nhân đôi chi phí I/O của lần quét; bản giữ đã được băm; xóa vào Thùng rác khôi phục được. Rủi ro đã biết
- **d-forget-root** — forget_root chỉ cho gốc đang offline và chỉ xóa dòng DB
  - _Why:_ Lối thoát cho gốc người dùng cố ý xóa mà không mở đường xóa dữ liệu của gốc đang dùng
- **d-shell-plumbing** — Member này thêm lệnh Tauri và kiểu giao diện đủ để hợp đồng khớp; nút bấm ở member ui-review-fixes
  - _Why:_ Test hợp đồng buộc Rust, types.ts, api.ts, mockApi.ts đổi cùng nhau

## Evidence

- `check-1` — pass (2026-12-19 20:14:02 +07:00): cargo test -p bo_core --test review_fixes — exit 0
- `check-2` — pass (2026-12-19 20:14:09 +07:00): cargo test -p bo_core --test review_apply_fixes — exit 0
- `check-3` — pass (2026-12-19 20:14:18 +07:00): cargo test -p bo_core --test scan_hardening — exit 0
- `check-4` — pass (2026-12-19 20:14:31 +07:00): cargo test -p bo_app — exit 0
- `check-5` — pass (2026-12-19 20:14:37 +07:00): npm test -- contract — exit 0
- `check-6` — pass (2026-12-19 20:14:55 +07:00): npm test — exit 0
- `check-7` — pass (2026-12-19 20:15:01 +07:00): cargo clippy --workspace --all-targets -- -D warnings — exit 0
- `check-8` — pass (2026-12-19 20:15:04 +07:00): cargo fmt --all --check — exit 0
- `check-9` — pass (2026-12-19 20:15:08 +07:00): python tools/check_docs.py — exit 0
- `check-10` — pass (2026-12-19 20:15:29 +07:00): cargo test — exit 0
