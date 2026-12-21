# Book Organizer

Ứng dụng Windows tự động **sắp xếp kho sách theo chủ đề**, **tìm file trùng lặp** (theo nội dung, tên, dung lượng) và **đổi tên hàng loạt**.

> Trạng thái: **v1.0**. Mọi mốc v0.1 đến v1.0 trong [lộ trình](docs/07-roadmap.md) đã làm xong: quét nhiều ổ, tìm trùng, phân loại, di chuyển, đổi tên hàng loạt, theo dõi thư mục, xuất CSV, hoàn tác và trình cài đặt NSIS. Trình cài đặt **chưa ký số** và **chưa tự cập nhật**. Còn mở: OCR, tra ISBN, AI cloud (sau v1) và vài rủi ro ở tài liệu 08.

## Mục lục tài liệu

| # | Tài liệu | Nội dung |
|---|---|---|
| 01 | [Tầm nhìn và phạm vi](docs/01-vision-scope.md) | Vấn đề, người dùng, mục tiêu, ngoài phạm vi |
| 02 | [Yêu cầu](docs/02-requirements.md) | Yêu cầu chức năng, phi chức năng, tiêu chí chấp nhận |
| 03 | [Kiến trúc](docs/03-architecture.md) | Stack, module, luồng dữ liệu, mô hình dữ liệu, lệnh và sự kiện |
| 04 | [Phát hiện file trùng](docs/04-duplicate-detection.md) | Thuật toán phễu nhiều tầng, quy tắc giữ bản |
| 05 | [Phân loại chủ đề](docs/05-classification.md) | Nguồn tín hiệu, độ tin cậy, AI local/cloud |
| 06 | [Luồng UX](docs/06-ux-flow.md) | Màn hình, luồng chính, an toàn thao tác |
| 07 | [Lộ trình](docs/07-roadmap.md) | MVP, các phiên bản và trạng thái thực hiện |
| 08 | [Rủi ro và câu hỏi mở](docs/08-risks-open-questions.md) | Rủi ro kỹ thuật, quyết định, điểm còn mở |
| 09 | [Định dạng và dữ liệu kiểm thử](docs/09-formats-and-test-data.md) | Ma trận định dạng, fixture, tập mẫu có nhãn, benchmark |
| 10 | [Nhiều ổ đĩa, HDD external, pCloud](docs/10-multi-drive-and-pcloud.md) | Nhận diện ổ, ổ ngoại tuyến, quy định riêng cho pCloud |
| 11 | [Hướng dẫn sử dụng](docs/11-user-guide.md) | Cài đặt, quét, trùng, phân loại, đổi tên, hoàn tác (cho người dùng cuối) |

Kết quả các spike: [S1 đọc metadata](docs/spikes/s1-metadata.md) và [S3 ổ đĩa và pCloud](docs/spikes/s3-drives-pcloud.md).

## Nguyên tắc cốt lõi

1. **An toàn trước tính năng**: không xóa vĩnh viễn (xóa = Thùng rác Windows; nếu không đảm bảo được thì không xóa), mọi thao tác có xem trước, nhật ký và hoàn tác. Phân loại đề xuất chủ đề và thư mục đích; file chỉ được di chuyển sau khi bạn xem trước kế hoạch và bấm Áp dụng.
2. **Riêng tư mặc định**: chạy offline, AI cloud là tùy chọn và mặc định tắt.
3. **Người duyệt quyết định**: chỗ nào độ tin cậy thấp thì hỏi, không tự làm.

## Yêu cầu hệ thống

Để **chạy** bản đã cài: Windows 10 hoặc 11 (x64) và WebView2 (có sẵn trên Windows 11; trình cài đặt tự tải nếu thiếu).

Để **build và phát triển**:
- Rust stable theo `edition = "2024"` trong `Cargo.toml` của từng crate (cần Rust 1.85 trở lên; repo được phát triển trên 1.100.1) với toolchain MSVC (Visual Studio Build Tools, workload C++). Repo không ghim phiên bản bằng `rust-toolchain`.
- Node.js và npm. `ui/package.json` không khai báo `engines`; repo được phát triển trên Node 26.2 và npm 11.
- Python 3 cho `tools/` (bộ sinh fixture, kiểm tra e2e, kiểm tra tài liệu). Test Python dùng `pytest`.
- Chưa cần cài riêng `cargo tauri`: Tauri CLI là devDependency của `ui/` (`@tauri-apps/cli`), chạy qua `npx tauri` sau khi `npm install`.

## Build, chạy, kiểm thử

Chạy từ thư mục gốc của repo, trừ khi ghi khác.

```powershell
# Cài phụ thuộc giao diện (một lần)
npm --prefix ui install

# Chạy chế độ phát triển (mở cửa sổ Tauri; tự bật Vite ở cổng 1420 qua beforeDevCommand)
npm --prefix ui exec -- tauri dev

# Chỉ chạy giao diện trong trình duyệt, dùng dữ liệu giả (mockApi)
npm --prefix ui run dev

# Build release và trình cài đặt NSIS (xem mục dưới)
npm --prefix ui exec -- tauri build
```

### Đóng gói NSIS
`npm --prefix ui exec -- tauri build` (chạy từ thư mục gốc repo) chạy `beforeBuildCommand` (`python ../tools/clean_build.py --apply && npm --prefix ../ui run build` = tự dọn bản build cũ trong `target/` rồi `tsc --noEmit && vite build`), biên dịch `bo_app` ở chế độ release (`lto = "thin"`, `strip = true`), rồi tạo trình cài đặt theo `bundle.targets = ["nsis"]` trong `src-tauri/tauri.conf.json`. Trình cài đặt cài theo người dùng hiện tại (`installMode = "currentUser"`, không cần quyền quản trị) và nằm trong thư mục `target/release/bundle/nsis/` với tên `Book Organizer_1.0.0_x64-setup.exe`. Build release tốn nhiều đĩa và thời gian; chưa ký số.

### Dọn dung lượng build
Thư mục `target/` có thể phình lên hàng chục GB: mỗi lần mã nguồn đổi, cargo tạo thêm một bản mới của khoảng 35 file test tích hợp (`.exe` và `.pdb`) mà không xóa bản cũ. Để hạn chế, `Cargo.toml` dùng `debug = "line-tables-only"` cho `[profile.dev]` (vẫn có `file:dòng` trong backtrace; một lần build sạch của `bo_core` và `bo_app` giảm từ 1,64 GB xuống 0,84 GB). Mỗi lần `npm --prefix ui exec -- tauri build` chạy, `beforeBuildCommand` tự gọi `python ../tools/clean_build.py --apply` để dọn các bản cũ trước khi build bản mới. Khi muốn dọn thủ công (ví dụ sau một đợt chạy test dài), chạy `python tools/clean_build.py` (mặc định chỉ xem trước) rồi thêm `--apply`: công cụ chạy `cargo clean -p bo_core -p bo_app` và xóa `target/debug/incremental`, bundle/installer cũ trong `target/debug/bundle` và `target/release/bundle`, giữ nguyên các dependency lớn (tauri, windows) nên lần build sau vẫn nhanh, và không bao giờ xóa gì ngoài `target/` của repo.

### Kiểm thử

| Lệnh | Làm gì |
|---|---|
| `cargo test` | Test của cả workspace (`bo_core` và `bo_app`) |
| `cargo clippy --workspace --all-targets -- -D warnings` | Lint, coi cảnh báo là lỗi |
| `cargo fmt --check` | Kiểm tra định dạng (`rustfmt.toml`: `max_width = 120`) |
| `npm --prefix ui run test` | Test giao diện bằng Vitest (gồm test hợp đồng `types.ts` với DTO Rust) |
| `npm --prefix ui run build` | Kiểm tra kiểu TypeScript rồi build giao diện |
| `python -m pytest tools/fixtures/tests -q` | Test bộ sinh fixture |
| `python -m pytest spikes/s3-drives/tests -q` | Test công cụ đo ổ đĩa của spike S3 |
| `python tools/check_docs.py` | Kiểm tra liên kết và đường dẫn trong tài liệu, mục lục README |
| `python -B tools/e2e/check_scan.py` | E2E: sinh fixture, chạy `bo-cli scan`, so DB với `expected.json` (ghi trong thư mục tạm) |
| `python -B tools/e2e/smoke_app.py` | Smoke test: build UI và `bo_app`, mở cửa sổ ứng dụng vài giây với DB tạm (`BO_DATA_DIR`), kiểm tra không sập |
| `BO_BENCH_FILES=50000 cargo test --release -p bo_core --test perf -- --ignored --nocapture` | Benchmark hiệu năng kho lớn (bỏ qua mặc định) |

Công cụ dòng lệnh không cần giao diện: `cargo run -p bo_core --bin bo-cli -- scan <thư_mục>... --db <file> [--exclude <glob>]...` quét rồi hash và in tóm tắt. Mặc định chỉ quét các đuôi file trong Cài đặt (pdf, epub, mobi, azw3, djvu, chm); thêm `--all-extensions` để quét mọi đuôi.

Fixture thử nghiệm: `python tools/fixtures/generate.py <thư_mục_trống> [--seed N] [--bulk N]` (xem [tài liệu 09](docs/09-formats-and-test-data.md)); chỉ tạo file trong thư mục đích.

## Cấu trúc thư mục

```
crates/core/        Lõi Rust (crate bo_core): quét, hash, trùng, phân loại, planner, executor, mover, store SQLite
  src/mover/          di chuyển có journal: plan, apply, undo, copy-verify
  src/service/        dịch vụ cho giao diện: DTO (camelCase JSON), ánh xạ lỗi
  src/service_*       các nhóm chức năng của Service (phân loại, di chuyển, đổi tên, xuất, sách mới, ngữ nghĩa)
  src/bin/bo-cli.rs   công cụ dòng lệnh
  tests/              test tích hợp và benchmark (perf.rs)
src-tauri/          Vỏ Tauri (crate bo_app): lệnh IPC, sự kiện quét, tauri.conf.json
ui/                 Giao diện React + TypeScript (Vite); tests/ dùng Vitest
tools/              fixtures/ (bộ sinh fixture + test), e2e/ (kiểm tra quét và smoke app), clean_build.py (dọn target/), check_docs.py, check_profile.py
spikes/             s3-drives/ (công cụ đo ổ, Python); archive/s1-metadata/ (spike S1 đã lưu trữ, ngoài workspace)
docs/               Tài liệu 01 đến 11 và docs/spikes/
CHANGELOG.md        Nhật ký thay đổi (cập nhật sau mỗi task hoàn tất)
.harnix/            Trạng thái quy trình làm việc (task, epic); không phải mã sản phẩm
```

## Dữ liệu của người dùng

Cơ sở dữ liệu SQLite (WAL) là `bo.db` trong thư mục dữ liệu ứng dụng: `%APPDATA%\com.bookorganizer.app\` (theo `identifier` trong `tauri.conf.json`). Gỡ cài đặt không xóa sách của bạn. Ở bản debug, biến môi trường `BO_DATA_DIR` đổi thư mục này (bản release bỏ qua biến); các script e2e dùng nó để không động vào dữ liệu thật.
