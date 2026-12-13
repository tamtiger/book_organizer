# Lõi Rust: nhóm trùng, planner, journal, Thùng rác và hoàn tác

- **ID:** 20261213-223645-core-dedupe-executor
- **Mode:** full
- **Epic:** 20261213-223643-v01-core
- **Status:** completed/finishing
- **Created:** 2026-12-13 22:36:45 +07:00
- **Updated:** 2026-12-13 23:02:14 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 9/9 met or waived |
| Required checks | 100% | 3/3 passed |
| Residual risks | 4 | r-real-bin-tests: low, r-bin-permanent-delete: medium, r-bin-dialog: low, r-long-path-recycle: low |

## Goal

Lõi Rust: nhóm trùng, planner, journal, Thùng rác và hoàn tác

## Relevant paths

- `Cargo.toml`
- `crates/core/**`

## Relevant specs

- `docs/02-requirements.md`
- `docs/03-architecture.md`
- `docs/04-duplicate-detection.md`
- `docs/10-multi-drive-and-pcloud.md`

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
| `crates/core/src/dedupe.rs` | added | - |
| `crates/core/src/executor.rs` | added | - |
| `crates/core/src/hasher.rs` | added | - |
| `crates/core/src/lib.rs` | added | - |
| `crates/core/src/planner.rs` | added | - |
| `crates/core/src/recycle.rs` | added | - |
| `crates/core/src/scanner.rs` | added | - |
| `crates/core/src/store.rs` | added | - |
| `crates/core/tests/dedupe.rs` | added | - |
| `crates/core/tests/e2e_fixture.rs` | added | - |
| `crates/core/tests/executor.rs` | added | - |
| `crates/core/tests/hasher.rs` | added | - |
| `crates/core/tests/migration.rs` | added | - |
| `crates/core/tests/planner.rs` | added | - |
| `crates/core/tests/recycle.rs` | added | - |
| `crates/core/tests/scanner.rs` | added | - |
| `crates/core/tests/store.rs` | added | - |
| `rustfmt.toml` | added | - |
| `tools/e2e/check_scan.py` | added | - |

## Acceptance criteria

- [x] `ac-1` (met): Migration: DB schema v1 do task trước tạo được `Store::open` nâng lên v2 (`PRAGMA user_version = 2`) giữ nguyên dữ liệu `files`, thêm các bảng `batches` và `ops` cho nhật ký thao tác; DB v2 mở lại không đổi; DB mới hơn v2 vẫn bị từ chối bằng `NewerSchema` và không bị sửa.
- [x] `ac-2` (met): Nhóm trùng chắc chắn: `dedupe::exact_groups` nhóm các file có cùng `hash_full` và ít nhất 2 file vật lý khác nhau (khác volume_id+file_id); không bao giờ nhóm file rỗng, file `error`, `cloud_only` hay `reparse`; hai đường dẫn hardlink của một file không tạo nhóm; hai tên khác nhau theo byte nhưng bằng nhau sau NFC với nội dung giống nhau vẫn vào cùng nhóm; mỗi nhóm báo dung lượng thu hồi được theo từng ổ (không tính file vật lý của bản giữ lại, và mỗi file vật lý chỉ tính một lần).
- [x] `ac-3` (met): Gợi ý giữ lại: mỗi nhóm có đúng một bản giữ lại được đề xuất, chọn xác định theo thứ tự mtime cũ nhất, rồi đường dẫn ngắn nhất, rồi thứ tự chữ cái, kèm lý do bằng chữ; chạy lại cho cùng dữ liệu cho cùng kết quả.
- [x] `ac-4` (met): Planner thuần (không I/O): `planner::plan(groups, chọn_xóa, năng_lực_ổ)` trả về kế hoạch gồm các thao tác `delete` ghi `pre_size` và `pre_mtime`; từ chối kế hoạch xóa mọi bản của một nhóm (lỗi `WouldDeleteAllCopies`); chỉ cho xóa file thuộc nhóm đã chọn; thao tác trên ổ không có Thùng rác (mạng, `recycle_ok = false`), file lớn hơn giới hạn Thùng rác hoặc file `cloud_only` được đánh `blocked` kèm lý do và không bao giờ thành thao tác thực thi; cùng đầu vào cho cùng kế hoạch.
- [x] `ac-5` (met): Executor ghi trước: `executor::apply` lưu toàn bộ lô vào nhật ký với trạng thái `pending` trước khi xóa file đầu tiên; mỗi thao tác chuyển `in_progress` trước khi gọi Thùng rác và `done` sau khi xác nhận; test với recycler giả xác nhận trạng thái nhật ký trong DB tại thời điểm gọi là `in_progress`; kết quả cuối ghi số thao tác done/skipped/failed.
- [x] `ac-6` (met): An toàn trước khi xóa: nếu file đã đổi size hoặc mtime so với `pre_size/pre_mtime`, hoặc không còn tồn tại, thao tác chuyển `skipped` với lý do `changed` hoặc `missing` và recycler không được gọi; thao tác `blocked` không bao giờ được gọi; một thao tác lỗi không dừng cả lô.
- [x] `ac-7` (met): Phục hồi sau sự cố (fault injection): mô phỏng tiến trình chết giữa lô (recycler giả đã xóa file nhưng chưa kịp ghi `done`) rồi `executor::recover` đối chiếu: thao tác `in_progress` mà file gốc đã mất và có trong Thùng rác thành `done`; file gốc còn nguyên thì thành `failed` với lý do `interrupted` và không bị xóa; file mất mà không thấy trong Thùng rác thành `failed` với lý do `unverified` (để báo người dùng); recover chạy lại nhiều lần cho cùng kết quả.
- [x] `ac-8` (met): Thùng rác thật và hoàn tác: `WinRecycler` xóa một file tạm bằng `IFileOperation` với `FOFX_RECYCLEONDELETE`, file gốc biến mất và tìm thấy mục tương ứng (đường dẫn gốc + size) trong `$Recycle.Bin`; `undo` khôi phục đúng nội dung (hash bằng nhau) về đường dẫn gốc rồi dọn mục Thùng rác, không bao giờ ghi đè: đường dẫn gốc đã bị chiếm thì `skipped` với lý do `occupied`, không thấy trong Thùng rác thì `skipped` với lý do `not_in_bin`; `volume_caps` trả `recycle_ok = false` cho đường dẫn mạng (UNC) và `true` cho ổ cố định cục bộ; sau khi xóa mà file không có trong Thùng rác thì ghi `failed` lý do `not_recycled` (không báo done).
- [x] `ac-9` (met): E2E trên fixture: sinh bằng `tools/fixtures/generate.py`, quét, hash, tìm nhóm trùng khớp `expected.json` (nhóm `exact_dup` đủ 3 file với bản giữ lại là `keep_oldest`, nhóm `unicode_names` là một nhóm trùng, không có nhóm cho `same_size_diff_content`, `empty_files` và `hardlink`); áp dụng kế hoạch xóa theo gợi ý trên bản sao tạm bằng Thùng rác thật: chỉ các bản không được giữ biến mất khỏi đĩa; sau `undo` toàn bộ lô, mọi file có lại với SHA-256 đúng như `expected.json`.

## Required checks

- [x] `check-1` (focused): Logic thuần và nhật ký với recycler giả: migration, nhóm trùng, gợi ý, planner, executor, phục hồi (ac-1..ac-7) — pass (2026-12-13 23:01:34 +07:00)
- [x] `check-2` (focused): Thùng rác thật và e2e fixture trên thư mục tạm (ac-8, ac-9) — pass (2026-12-13 23:01:43 +07:00)
- [x] `check-3` (full): Toàn bộ bộ test của package bo_core — pass (2026-12-13 23:01:52 +07:00)

## Decisions

- **d-recycler-trait** — Executor gọi Thùng rác qua trait `Recycler` (recycle, locate trong Thùng rác, restore); `WinRecycler` dùng IFileOperation + FOFX_RECYCLEONDELETE, test logic dùng recycler giả
  - _Why:_ Cho phép fault injection xác định được và không phụ thuộc Thùng rác thật; chỉ recycle.rs và e2e chạm Thùng rác thật trên thư mục tạm
- **d-bin-restore** — Hoàn tác đọc các mục `$I` trong `$Recycle.Bin\\<SID>` rồi đổi tên file `$R` về đường dẫn gốc, không ghi đè
  - _Why:_ Khớp theo đường dẫn gốc + size + thời gian như tài liệu 03; không cần Shell COM phức tạp
- **d-no-nuke-registry** — Không đọc registry NukeOnDelete ở v0.1; cổng an toàn thật là xác minh sau khi xóa (mục có trong Thùng rác) và kiểm tra ổ cục bộ + SHQueryRecycleBin
  - _Why:_ Registry theo volume GUID thêm độ phức tạp; xác minh sau xóa bắt được mọi trường hợp xóa vĩnh viễn, ghi `not_recycled`
- **d-schema-v2** — Schema v2 thêm `batches` và `ops`; các test schema v1 của task trước được cập nhật lên v2
  - _Why:_ Migration theo PRAGMA user_version, nâng cấp tại chỗ, không mất dữ liệu
- **d-surviving-copy** — Executor kiểm lại ngay trước mỗi lần xóa rằng còn một bản khác cùng hash_full, chưa đổi (size+mtime) và không nằm trong số sắp bị xóa của lô; không thì bỏ qua với lý do no_surviving_copy
  - _Why:_ Quy tắc không xóa hết bản của planner chỉ đúng lúc lập kế hoạch; bản giữ lại có thể biến mất hoặc đổi trước khi Apply
- **d-no-confirm-flag** — WinRecycler không đặt FOF_NOCONFIRMATION
  - _Why:_ Tránh Windows tự trả lời Yes cho hộp thoại xóa vĩnh viễn khi file quá lớn so với Thùng rác

## Residual risks

- **r-real-bin-tests** (low) — Test Thùng rác thật chạy trên Thùng rác của người dùng: nếu test hỏng giữa chừng có thể để lại một mục nhỏ trong Thùng rác (file tạm vài byte)
- **r-bin-permanent-delete** (medium) — Nếu IFileOperation xóa vĩnh viễn thay vì vào Thùng rác (ổ không có Thùng rác, NukeOnDelete=1) thì chỉ phát hiện được sau khi xóa; planner chặn ổ mạng và giới hạn dung lượng, e2e xác minh trên ổ C:, chưa kiểm ổ ngoài E: vì spike không ghi lên ổ người dùng
- **r-bin-dialog** (low) — Vì không đặt FOF_NOCONFIRMATION, file quá lớn so với dung lượng Thùng rác có thể làm hiện hộp thoại Windows trong lúc Apply; UI task sau cần xử lý (chặn trước bằng max_bin_bytes, hiện chưa đọc được từ registry).
- **r-long-path-recycle** (low) — IFileOperation nhận đường dẫn thường: file có đường dẫn > 260 ký tự có thể thất bại (ghi failed recycle_failed, không mất dữ liệu); chưa có test.

## Evidence

- `check-1` — pass (2026-12-13 23:01:34 +07:00): cargo test --test migration --test dedupe --test planner --test executor — exit 0 _(2 earlier reruns not shown; see task.json for full history)_
- `check-2` — pass (2026-12-13 23:01:43 +07:00): cargo test --test recycle --test e2e_fixture — exit 0 _(2 earlier reruns not shown; see task.json for full history)_
- `check-3` — pass (2026-12-13 23:01:52 +07:00): cargo test — exit 0 _(2 earlier reruns not shown; see task.json for full history)_
