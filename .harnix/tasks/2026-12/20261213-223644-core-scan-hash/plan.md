# Implementation Plan: Lõi Rust: kho SQLite, scanner và hasher theo phễu

## Execution Slices

Mỗi slice làm RED (test thất bại đúng lý do) rồi GREEN. Test nằm trong `crates/core/tests/`.

- [x] [check-1] Slice 1 (ac-1): workspace `Cargo.toml` ở gốc (members: `crates/core`, loại `spikes/*`), package `bo_core`; `Store::open` với migration theo `PRAGMA user_version`, lỗi `NewerSchema`. RED: `tests/store.rs`.
- [x] [check-1] Slice 2 (ac-2, ac-3, ac-4): scanner. Một lần gọi `GetFileInformationByHandle` cho volume serial, file index, link_count, thuộc tính; không đi theo reparse; cờ `cloud_only` và không mở file đó; lỗi `locked`; đường dẫn `\\?\`; tên NFC; glob loại trừ và loại trừ mặc định. RED: `tests/scanner.rs` (cây tạm có hardlink, junction, file khóa bằng share mode 0, đường dẫn dài, file offline).
- [x] [check-1] Slice 3 (ac-5): hasher theo phễu (size, head+tail 64 KB, BLAKE3 toàn bộ), hardlink chỉ hash một lần, file rỗng bỏ qua. RED: `tests/hasher.rs` với cặp "cùng size, cùng đầu cuối, khác giữa".
- [x] [check-1] Slice 4 (ac-6): cache theo (volume_id, file_id, size, mtime): quét lại không hash, đổi tên giữ hash, đổi nội dung hash lại. RED: `tests/hasher.rs`.
- [x] [check-1] Slice 5 (ac-7): `ScanControl` (hủy), callback tiến độ đơn điệu, hash 1 luồng mặc định, quét tiếp sau hủy. RED: `tests/scanner.rs`.
- [x] [check-2] Slice 6 (ac-8): `bo-cli scan <dir>... --db <file>` và `tools/e2e/check_scan.py` (sinh fixture, chạy CLI, đối chiếu `expected.json` bằng `sqlite3`). RED: chạy script khi CLI chưa có.
- [x] [check-3] Slice 7: chạy toàn bộ `cargo test`, `cargo clippy` và `cargo fmt --check` trên package, sửa cảnh báo.

## Patterns to Mirror
- `spikes/s1-metadata/src/lib.rs`: cấu trúc lỗi trả về `Result<_, String>` ở spike; ở lõi dùng enum lỗi riêng (`thiserror` không cần, tự viết `Display`).
- `spikes/s3-drives/src/probe.py`: danh sách thư mục bỏ qua (`$RECYCLE.BIN`, `System Volume Information`) và cách đọc thuộc tính offline/recall.
- `tools/fixtures/generate.py`: nguồn fixture cho e2e, `expected.json` mô tả kết quả mong đợi.

## NOT Building
- Nhóm trùng, planner, journal, xóa vào Thùng rác, hoàn tác (task `core-dedupe-executor`).
- Giao diện Tauri (task `tauri-ui-shell`).
- Đọc metadata sách, so khớp tên, phân loại (v0.2 trở đi).
- Hash nhiều luồng thật sự, phát hiện ổ ngoại tuyến đầy đủ, volume GUID (chỉ lưu volume serial).
- Quét liên tục / theo dõi thư mục (v0.5).

## Guardrails & Invariants
- Scanner và hasher **chỉ đọc**: không tạo, ghi, đổi tên hay xóa file trong thư mục được quét (chỉ ghi vào file DB).
- Không bao giờ mở nội dung file `cloud_only`.
- Lỗi một file không làm dừng cả lần quét; lý do lỗi không chứa đường dẫn tuyệt đối ra log công khai.
- Đường dẫn dài và Unicode tiếng Việt hoạt động; so khớp tên dùng NFC.
- Tuân thủ AGENTS.md và `.harnix/spec/guides/`.

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2, ac-3, ac-4, ac-5, ac-6, ac-7 | check-1 | `cargo test --test store --test scanner --test hasher` | focused |
| ac-8 | check-2 | `python -B tools/e2e/check_scan.py` | focused |
| ac-1 | check-3 | `cargo test` | full |

## Premortem
Điều dễ làm kế hoạch thất bại nhất: nhận diện sai hardlink/file ID hoặc hash lại không cần thiết làm sai kết quả trùng. Được bắt bởi ac-2, ac-5, ac-6 và e2e ac-8 trên fixture có hardlink và cặp cùng-size-khác-nội-dung.
