# Cứng hóa áp dụng: kiểm bản giữ bằng băm, đổi tên NFC, chủ đề trùng, trạng thái lô, tên dài

- **ID:** 20261218-073423-core-apply-hardening
- **Mode:** full
- **Epic:** 20261218-073421-explore-v1-improvements
- **Status:** completed/finishing
- **Created:** 2026-12-18 07:34:23 +07:00
- **Updated:** 2026-12-19 16:56:26 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 8/8 met or waived |
| Required checks | 100% | 8/8 passed |

## Goal

Sửa L3, L4, L5, L6, L7, L8, L11, L12 trong lõi áp dụng theo spec.md của epic: xác minh bản giữ bằng băm, tên trùng sau NFC, chủ đề trùng, trạng thái lô chính xác, đổi tên đường dẫn dài, chặn thư mục hệ thống.

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `CHANGELOG.md` | modified | +5 / -0 |
| `crates/core/src/executor.rs` | modified | +63 / -19 |
| `crates/core/src/mover/apply.rs` | modified | +12 / -3 |
| `crates/core/src/mover/names.rs` | modified | +7 / -3 |
| `crates/core/src/mover/plan.rs` | modified | +32 / -5 |
| `crates/core/src/mover/undo.rs` | modified | +2 / -0 |
| `crates/core/src/service/mod.rs` | modified | +6 / -0 |
| `crates/core/src/service_classify/topics.rs` | modified | +12 / -6 |
| `crates/core/src/service_move.rs` | modified | +35 / -0 |
| `crates/core/src/service_rename.rs` | modified | +10 / -4 |
| `crates/core/tests/apply_hardening.rs` | added | - |
| `crates/core/tests/recycle.rs` | modified | +11 / -7 |
| `crates/core/tests/rename_service.rs` | modified | +2 / -1 |
| `ui/src/mockApi.ts` | modified | +2 / -2 |
| `ui/src/screens/HistoryScreen.tsx` | modified | +1 / -1 |
| `ui/src/strings.ts` | modified | +2 / -0 |
| `ui/src/types.ts` | modified | +3 / -1 |
| `ui/tests/rename.test.tsx` | modified | +1 / -0 |
| `ui/tests/screens.test.tsx` | modified | +13 / -0 |
| `ui/tests/uifixes.test.tsx` | modified | +1 / -0 |

## Acceptance criteria

- [x] `ac-1` (met): Trước khi đưa bản trùng vào Thùng rác, bản giữ còn sống được xác minh bằng băm toàn bộ khớp `hash_full` của nhóm (không chỉ size và mtime): bản giữ bị sửa nội dung nhưng khôi phục cùng size và mtime thì op bị `skipped` hoặc `blocked`, bản trùng không bị recycle; trường hợp bản giữ nguyên vẹn vẫn áp dụng bình thường.
- [x] `ac-2` (met): Đổi tên coi tên đích trùng sau chuẩn hóa NFC (và không phân biệt hoa thường như NTFS) với file đang có hoặc file khác cùng lô là xung đột và thêm hậu tố ` (2)` như các xung đột khác; không còn hai file có tên trông giống hệt nhau trong cùng thư mục.
- [x] `ac-3` (met): Tạo hoặc đổi tên chủ đề từ chối tên trùng ở cùng cấp khi so sánh sau chuẩn hóa NFC và hạ chữ Unicode (ví dụ `LẬP TRÌNH`, `Lập trình` ở dạng NFD) bằng lỗi `topic_exists`; chủ đề khác tên vẫn tạo được.
- [x] `ac-4` (met): `recover` báo cả các op di chuyển đã đối soát: `RecoverSummary` (và DTO nếu có) đếm op move chuyển sang `done` hoặc `failed`; kịch bản kill giữa lô di chuyển rồi recover không còn trả `done 0, failed 0` khi đã có op được đối soát.
- [x] `ac-5` (met): Trạng thái lô phản ánh kết quả thật: lô còn op `done` kèm op `failed`, `skipped` hoặc `blocked` có trạng thái `done_with_issues` (hoàn tác được); lô không có op nào `done` mà có op không thành công có trạng thái `nothing_done` (không hoàn tác được); lô không có vấn đề vẫn là `done`; hoàn tác xong lô `interrupted` hoặc `cancelled` còn op `pending` thì các op đó chuyển `skipped` với lý do `not_run`. Giao diện dịch nhãn hai trạng thái mới và `HistoryScreen` xử lý khả năng hoàn tác đúng; dữ liệu cũ vẫn tương thích.
- [x] `ac-6` (met): Đổi tên không còn bị chặn `path_too_long` khi đường dẫn mới không dài hơn đường dẫn hiện có; `RenameRowDto` có cờ `truncated` khi tên bị cắt ngắn, và `types.ts`, `mockApi.ts` đồng bộ.
- [x] `ac-7` (met): `preview_move` chặn thư mục đích nằm dưới thư mục hệ thống Windows (`%SystemRoot%`, Program Files, Program Files (x86), ProgramData) bằng lỗi `dest_system_dir` kèm thông báo tiếng Việt; thư mục đích bình thường vẫn dùng được.
- [x] `ac-8` (met): Không hồi quy: test Rust toàn workspace, clippy, rustfmt, kiểm tra tài liệu và test giao diện đều sạch.

## Required checks

- [x] `check-1` (focused): Test cứng hóa áp dụng (ac-1..ac-7, phần lõi) — pass (2026-12-19 16:54:44 +07:00)
- [x] `check-2` (focused): Lệnh Tauri và DTO (ac-5, ac-6) — pass (2026-12-19 16:54:51 +07:00)
- [x] `check-3` (focused): Test hợp đồng giao diện và Rust (ac-5, ac-6) — pass (2026-12-19 16:54:56 +07:00)
- [x] `check-4` (focused): Toàn bộ test giao diện (ac-8) — pass (2026-12-19 16:55:13 +07:00)
- [x] `check-5` (focused): clippy không cảnh báo (ac-8) — pass (2026-12-19 16:55:18 +07:00)
- [x] `check-6` (focused): rustfmt (ac-8) — pass (2026-12-19 16:55:21 +07:00)
- [x] `check-7` (focused): Tài liệu khớp code (ac-8) — pass (2026-12-19 16:55:25 +07:00)
- [x] `check-8` (full): Toàn bộ test workspace (ac-8) — pass (2026-12-19 16:56:00 +07:00)

## Decisions

- **d-l3-hash** — Xác minh bản giữ bằng băm toàn bộ blake3 ngay trước khi recycle, cache theo đường dẫn trong một lần apply
  - _Why:_ Size và mtime có thể bị giả lập; đọc bản giữ một lần mỗi nhóm là chi phí chấp nhận được, thất bại thì fail-closed
- **d-statuses** — Thêm trạng thái lô done_with_issues và nothing_done; nothing_done không hoàn tác được; trạng thái cũ giữ nguyên
  - _Why:_ Người dùng cần biết lô xong có vấn đề hay không làm được gì; UI chỉ thêm nhãn và quy tắc UNDOABLE, màn Lịch sử hoàn thiện để member ui-polish-a11y
- **d-l6-out** — L6 (apply đồng thời cùng một lựa chọn) không làm: chưa tái hiện qua UI/Tauri, chỉ qua gọi service song song; ghi vào docs/08 nếu thấy cần
  - _Why:_ Không sửa mù; giữ test bất biến cho an toàn dữ liệu (không mất hoặc ghi đè file)
- **d-system-dirs** — Thư mục hệ thống lấy từ biến môi trường SystemRoot, ProgramFiles, ProgramFiles(x86), ProgramData kèm giá trị C:\Windows dự phòng, so khớp không phân biệt hoa thường theo ranh giới thư mục
  - _Why:_ Không phụ thuộc ổ C: cố định; test dùng đường dẫn chữ nghĩa, không ghi gì ra đĩa

## Evidence

- `check-1` — pass (2026-12-19 16:54:44 +07:00): cargo test -p bo_core --test apply_hardening — exit 0
- `check-2` — pass (2026-12-19 16:54:51 +07:00): cargo test -p bo_app — exit 0
- `check-3` — pass (2026-12-19 16:54:56 +07:00): npm test -- contract — exit 0
- `check-4` — pass (2026-12-19 16:55:13 +07:00): npm test — exit 0
- `check-5` — pass (2026-12-19 16:55:18 +07:00): cargo clippy --workspace --all-targets -- -D warnings — exit 0
- `check-6` — pass (2026-12-19 16:55:21 +07:00): cargo fmt --all --check — exit 0
- `check-7` — pass (2026-12-19 16:55:25 +07:00): python tools/check_docs.py — exit 0
- `check-8` — pass (2026-12-19 16:56:00 +07:00): cargo test — exit 0
