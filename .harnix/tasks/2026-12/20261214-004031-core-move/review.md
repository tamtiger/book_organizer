# Di chuyển file: planner, copy-verify, journal và hoàn tác

- **ID:** 20261214-004031-core-move
- **Mode:** full
- **Epic:** 20261214-004028-v03-classify-move
- **Status:** completed/finishing
- **Created:** 2026-12-14 00:40:31 +07:00
- **Updated:** 2026-12-14 01:03:45 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 8/8 met or waived |
| Required checks | 100% | 5/5 passed |
| Residual risks | 1 | r-residual: low |

## Goal

Di chuyển file: planner, copy-verify, journal và hoàn tác

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `crates/core/src/executor.rs` | modified | +27 / -16 |
| `crates/core/src/hasher.rs` | modified | +1 / -1 |
| `crates/core/src/lib.rs` | modified | +2 / -0 |
| `crates/core/src/mover.rs` | added | - |
| `crates/core/src/scanner.rs` | modified | +1 / -1 |
| `crates/core/src/service.rs` | modified | +12 / -1 |
| `crates/core/src/service_move.rs` | added | - |
| `crates/core/src/settings.rs` | modified | +7 / -0 |
| `crates/core/src/store.rs` | modified | +6 / -1 |
| `crates/core/tests/contract.rs` | modified | +3 / -2 |
| `crates/core/tests/move_service.rs` | added | - |
| `crates/core/tests/mover.rs` | added | - |
| `ui/src/mockApi.ts` | modified | +2 / -2 |
| `ui/src/types.ts` | modified | +3 / -0 |
| `ui/tests/fakes.ts` | modified | +1 / -0 |
| `ui/tests/screens.test.tsx` | modified | +5 / -5 |
| `ui/tests/settings.test.tsx` | modified | +1 / -1 |

## Acceptance criteria

- [x] `ac-1` (met): Di chuyển cùng ổ đĩa là một lần đổi tên nguyên tử không ghi đè (MoveFileExW không REPLACE_EXISTING); dòng `files` đổi sang đường dẫn mới và giữ hash, id, metadata và phân công chủ đề; thư mục đích được tạo khi cần.
- [x] `ac-2` (met): Xung đột không bao giờ ghi đè: đích đã có file hoặc trùng chỉ khác hoa thường trong cùng lô thì thêm hậu tố ` (2)`, ` (3)`; đích xuất hiện sau khi lập kế hoạch bị bỏ qua (`dest_exists`) và file lạ giữ nguyên; đổi hoa thường của chính file đó được phép.
- [x] `ac-3` (met): Kiểm tra đầu vào khi lập kế hoạch: đường dẫn tương đối hoặc có `..` hoặc tiền tố `\\?\` là `bad_path`; tên chứa ký tự cấm, tên thiết bị (CON, NUL...), kết thúc bằng dấu chấm hoặc cách, hoặc thành phần dài hơn 255 là `bad_name`; đường dẫn đầy đủ dài hơn 259 ký tự là `path_too_long`; đích trùng nguồn là `same_location`; file lạ hoặc đã mất là `unknown_file` hay `source_missing`; file placeholder đám mây hoặc reparse là `not_regular`; mọi op bị chặn đều được ghi vào nhật ký và không đụng tới file.
- [x] `ac-4` (met): Khác ổ đĩa: sao chép sang `<đích>.bo-part`, flush, so sánh hash BLAKE3 toàn phần với nguồn, đổi tên vào chỗ (không ghi đè), giữ mtime, rồi mới đưa nguồn vào Thùng rác; sai hash hay lỗi thì xóa file tạm và nguồn còn nguyên; nếu không đưa được nguồn vào Thùng rác thì giữ cả hai bản và op `failed` với lý do `source_not_removed`.
- [x] `ac-5` (met): Nhật ký ghi trước (write-ahead): lô và các op được commit trước khi đụng file, mỗi op chuyển `in_progress` trước khi di chuyển; nguồn đổi hoặc mất sau lập kế hoạch bị bỏ qua (`changed`, `missing`); huỷ giữa chừng dừng giữa hai file; `recover` xử lý op bị gián đoạn dựa trên đĩa: đích có nguồn mất là `done`, chưa bắt đầu là `interrupted`, cả hai cùng tồn tại là `both_exist` (không xóa gì), xóa file `.bo-part` mồ côi.
- [x] `ac-6` (met): Hoàn tác di chuyển (`undo`): đưa file về đường dẫn cũ, không bao giờ ghi đè; bỏ qua có lý do và thử lại được khi đường dẫn cũ đã bị chiếm (`occupied`), file ở đích đã bị sửa (`changed`) hoặc mất (`missing`); trạng thái lô `undone` hoặc `partially_undone`; hoạt động cả với lô khác ổ đĩa (sao chép về và kiểm tra hash).
- [x] `ac-7` (met): Service: `preview_move`/`apply_move` đặt file vào `<thư mục đích>\<đường dẫn chủ đề>\<tên file>` với tên chủ đề được làm sạch cho hợp lệ trên Windows; xem trước trả số lượng planned, blocked, renamed, cross_volume, tổng byte và không đụng file; thư mục đích không phải đường dẫn tuyệt đối trả `bad_dest`, chủ đề lạ trả `unknown_topic`; `preview_move_to`/`apply_move_to` cho đường dẫn chính xác (dùng khi đổi tên); `history` có trường `kind` (`delete` hoặc `move`); Settings có `destRoot` hợp lệ khi rỗng hoặc tuyệt đối; hợp đồng JSON camelCase được test.
- [x] `ac-8` (met): Toàn bộ test Rust và giao diện, rustfmt và clippy đều sạch, kể cả kiểu TypeScript của Settings.

## Required checks

- [x] `check-1` (focused): Mover: rename, xung đột, kiểm tra đầu vào, cross-volume, nhật ký, recover, undo (ac-1..ac-6) — pass (2026-12-14 01:02:07 +07:00)
- [x] `check-2` (focused): Service di chuyển, history kind, settings, hợp đồng, migration, executor cũ (ac-7) — pass (2026-12-14 01:02:11 +07:00)
- [x] `check-3` (focused): rustfmt (ac-8) — pass (2026-12-14 01:02:13 +07:00)
- [x] `check-4` (focused): Test giao diện (ac-8) — pass (2026-12-14 01:02:24 +07:00)
- [x] `check-5` (full): Toàn bộ test workspace (ac-8) — pass (2026-12-14 01:03:03 +07:00)

## Decisions

- **d-no-replace** — Dùng MoveFileExW không cờ REPLACE_EXISTING thay vì fs::rename, và kiểm tra đích tồn tại ngay trước khi di chuyển
  - _Why:_ fs::rename trên Windows ghi đè file đích âm thầm; mất dữ liệu người dùng là rủi ro không chấp nhận được
- **d-copy-verify** — Khác ổ đĩa tự sao chép + kiểm tra hash + Thùng rác thay vì MoveFileEx COPY_ALLOWED
  - _Why:_ COPY_ALLOWED xóa vĩnh viễn nguồn và không kiểm chứng bản sao; cách tự làm giữ được đường lui (Thùng rác) và phát hiện hỏng dữ liệu
- **d-temp-suffix** — File tạm đặt tên cố định <đích>.bo-part cạnh đích
  - _Why:_ Cho phép recover dọn đúng file tạm của mình mà không cần bảng phụ
- **d-path-limit** — Chặn đường dẫn đầy đủ dài hơn 259 ký tự dù Windows cho phép dài hơn
  - _Why:_ Explorer, pCloud và nhiều công cụ vẫn lỗi quá MAX_PATH; chặn sớm và báo path_too_long để người dùng rút ngắn tên
- **d-register-root** — File chuyển ra ngoài mọi thư mục gốc đã quét thì thư mục đích được đăng ký làm root
  - _Why:_ Dòng files bắt buộc có root_id; giữ metadata và phân công thay vì xóa dòng

## Residual risks

- **r-residual** (low) — Chưa kiểm thử trên hai ổ đĩa vật lý thật (cross-volume được kiểm bằng force_copy trên cùng ổ); Thùng rác Windows thật chưa dùng trong test mover; thư mục rỗng ở nguồn không bị xóa sau khi chuyển; đường dẫn dài hơn 259 bị chặn thay vì rút gọn

## Evidence

- `check-1` — pass (2026-12-14 01:02:07 +07:00): cargo test -p bo_core --test mover — exit 0
- `check-2` — pass (2026-12-14 01:02:11 +07:00): cargo test -p bo_core --test move_service --test contract --test migration --test executor — exit 0
- `check-3` — pass (2026-12-14 01:02:13 +07:00): cargo fmt --all --check — exit 0
- `check-4` — pass (2026-12-14 01:02:24 +07:00): npm test — exit 0
- `check-5` — pass (2026-12-14 01:03:03 +07:00): cargo test — exit 0
