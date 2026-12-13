# Implementation Plan: Lõi Rust: nhóm trùng, planner, journal, Thùng rác và hoàn tác

## Execution Slices

Mỗi slice: viết test RED (thất bại đúng lý do) rồi GREEN. Test trong `crates/core/tests/`.

- [x] [check-1] Slice 1 (ac-1): schema v2 trong `store.rs` (bảng `batches`, `ops`), cập nhật test schema của task trước lên v2. RED: `tests/migration.rs` (tạo DB v1 bằng `MIGRATION_V1`, mở bằng Store).
- [x] [check-1] Slice 2 (ac-2, ac-3): `dedupe.rs` với `exact_groups`, tính dung lượng thu hồi theo ổ và gợi ý giữ lại. RED: `tests/dedupe.rs` (cây tạm qua scanner + hasher).
- [x] [check-1] Slice 3 (ac-4): `planner.rs` thuần với `VolumeCaps`, `Selection`, `Plan`, `PlanError`. RED: `tests/planner.rs` (không chạm đĩa).
- [x] [check-1] Slice 4 (ac-5, ac-6): `executor.rs` với trait `Recycler`, `apply`, nhật ký write-ahead, kiểm tra size/mtime/missing. RED: `tests/executor.rs` với recycler giả.
- [x] [check-1] Slice 5 (ac-7): `executor::recover` và fault injection. RED: `tests/executor.rs` (giả lập chết giữa lô).
- [x] [check-2] Slice 6 (ac-8): `recycle.rs`: `WinRecycler` (IFileOperation), đọc `$I`, `locate`, `restore`, `undo`, `volume_caps`. RED: `tests/recycle.rs` trên file tạm ở ổ C:.
- [x] [check-2] Slice 7 (ac-9): e2e fixture trong `tests/e2e_fixture.rs` (gọi `generate.py`, quét, hash, nhóm, áp dụng, hoàn tác, đối chiếu SHA-256).
- [x] [check-3] Slice 8: `cargo test` toàn bộ, `cargo clippy --all-targets`, `cargo fmt --check` sạch.

## Patterns to Mirror
- `crates/core/src/store.rs`: migration theo `PRAGMA user_version`, enum lỗi tự viết `Display`.
- `crates/core/src/scanner.rs` và `hasher.rs`: IDENT SQL gom hardlink, `ScanControl::checkpoint`, đường dẫn lưu dạng thường (`plain_path`) và mở bằng `long_path`.
- `crates/core/tests/hasher.rs`: dựng cây tạm, quét rồi hash, đọc DB để kiểm.

## NOT Building
- Giao diện Tauri (task `tauri-ui-shell`); chỉ có API thư viện, chưa có lệnh CLI xóa/hoàn tác.
- Nhóm "cùng sách khác phiên bản/định dạng" (v0.2), metadata, phân loại.
- Đổi tên hàng loạt, di chuyển file (chỉ thao tác `delete` trong v0.1 của task này).
- Hoàn tác khi file nằm ngoài Thùng rác (đã bị người dùng dọn Thùng rác): chỉ báo `not_in_bin`.
- Kiểm thử trên ổ ngoài E: hay thư mục pCloud (không ghi lên ổ người dùng).

## Guardrails & Invariants
- Không bao giờ xóa vĩnh viễn: mọi xóa đi qua `Recycler`; sau xóa phải xác minh mục có trong Thùng rác.
- Không bao giờ xóa hết mọi bản của một nhóm; không bao giờ ghi đè khi hoàn tác.
- Nhật ký ghi trước khi hành động; `executor::recover` chạy lại được nhiều lần.
- Planner thuần: không I/O, không đồng hồ, không ngẫu nhiên.
- Test chỉ ghi vào thư mục tạm; không in đường dẫn tuyệt đối trong lỗi công khai.
- Tuân thủ AGENTS.md và `.harnix/spec/guides/`.

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2, ac-3, ac-4, ac-5, ac-6, ac-7 | check-1 | `cargo test --test migration --test dedupe --test planner --test executor` | focused |
| ac-8, ac-9 | check-2 | `cargo test --test recycle --test e2e_fixture` | focused |
| ac-1 | check-3 | `cargo test` | full |

## Premortem
Thất bại nặng nhất: xóa nhầm vĩnh viễn hoặc xóa hết bản của một nhóm. Chặn bởi ac-4 (planner), ac-6 (kiểm size/mtime trước khi xóa), ac-8 (xác minh sau xóa) và ac-9 (e2e đối chiếu SHA-256 sau hoàn tác).
