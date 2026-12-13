# Giao diện Tauri: chọn thư mục, xem nhóm trùng, kế hoạch, áp dụng và hoàn tác

- **ID:** 20261213-223646-tauri-ui-shell
- **Mode:** full
- **Epic:** 20261213-223643-v01-core
- **Status:** completed/finishing
- **Created:** 2026-12-13 22:36:46 +07:00
- **Updated:** 2026-12-13 23:40:48 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 7/7 met or waived |
| Required checks | 100% | 7/7 passed |
| Residual risks | 6 | r-supply-chain: medium, r-disk: low, r-smoke-window: low, r-ui-not-visually-reviewed: medium, r-stale-after-apply: low, r-env-flaky-build: low |

## Goal

Giao diện Tauri: chọn thư mục, xem nhóm trùng, kế hoạch, áp dụng và hoàn tác

## Relevant paths

- `crates/core/**`
- `src-tauri/**`
- `tools/e2e/**`
- `ui/**`

## Relevant specs

- `docs/02-requirements.md`
- `docs/03-architecture.md`
- `docs/06-ux-flow.md`

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `.gitignore` | modified | +4 / -0 |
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
| `crates/core/src/service.rs` | added | - |
| `crates/core/src/store.rs` | added | - |
| `crates/core/src/testing.rs` | added | - |
| `crates/core/tests/contract.rs` | added | - |
| `crates/core/tests/dedupe.rs` | added | - |
| `crates/core/tests/e2e_fixture.rs` | added | - |
| `crates/core/tests/executor.rs` | added | - |
| `crates/core/tests/hasher.rs` | added | - |
| `crates/core/tests/migration.rs` | added | - |
| `crates/core/tests/planner.rs` | added | - |
| `crates/core/tests/recycle.rs` | added | - |
| `crates/core/tests/scanner.rs` | added | - |
| `crates/core/tests/service.rs` | added | - |
| `crates/core/tests/store.rs` | added | - |
| `rustfmt.toml` | added | - |
| `src-tauri/Cargo.toml` | added | - |
| `src-tauri/build.rs` | added | - |
| `src-tauri/capabilities/default.json` | added | - |
| `src-tauri/icons/icon.ico` | added | - |
| `src-tauri/icons/icon.png` | added | - |
| `src-tauri/src/core.rs` | added | - |
| `src-tauri/src/lib.rs` | added | - |
| `src-tauri/src/main.rs` | added | - |
| `src-tauri/tauri.conf.json` | added | - |
| `src-tauri/tests/core.rs` | added | - |
| `tools/e2e/check_scan.py` | added | - |
| `tools/e2e/smoke_app.py` | added | - |
| `ui/index.html` | added | - |
| `ui/package-lock.json` | added | - |
| `ui/package.json` | added | - |
| `ui/src/App.tsx` | added | - |
| `ui/src/api.ts` | added | - |
| `ui/src/format.ts` | added | - |
| `ui/src/main.tsx` | added | - |
| `ui/src/mockApi.ts` | added | - |
| `ui/src/screens/GroupsScreen.tsx` | added | - |
| `ui/src/screens/HistoryScreen.tsx` | added | - |

_(12 more files not shown)_

## Acceptance criteria

- [x] `ac-1` (met): Lớp dịch vụ `bo_core::service::Service` (nhận DB và một `Recycler`): `scan` quét rồi hash và báo tiến độ; `groups` trả danh sách nhóm trùng (id ổn định, các đường dẫn, kích thước, vị trí bản giữ lại gợi ý và lý do, dung lượng thu hồi theo ổ); `preview(lựa chọn)` trả kế hoạch gồm thao tác, trạng thái blocked kèm lý do, tổng dung lượng thu hồi, hoặc lỗi có mã (`would_delete_all_copies`, `unknown_group`, `not_in_group`); `apply(lựa chọn)` lập lại kế hoạch tại chỗ rồi thực thi (server không giữ kế hoạch) và trả số liệu done/skipped/failed/blocked; `history` liệt kê các lô; `undo(lô)` khôi phục. Test trên fixture với recycler giả: quét, groups khớp, preview đúng, apply chỉ xóa bản không giữ, undo khôi phục và history phản ánh đúng.
- [x] `ac-2` (met): Hợp đồng JSON giữa lõi và UI ổn định: các DTO (`GroupDto`, `PlanDto`, `ApplyResultDto`, `UndoResultDto`, `ProgressDto`, `HistoryDto`, `ErrorDto`) serialize với tên trường camelCase đúng như mẫu JSON cố định trong test; id nhóm là chuỗi hex; lỗi có dạng `{code, message}` và `message` không chứa đường dẫn tuyệt đối.
- [x] `ac-3` (met): Vỏ Tauri `bo_app` (thành viên workspace `src-tauri`): đăng ký các lệnh `scan_start`, `scan_cancel`, `groups`, `preview`, `apply`, `history`, `undo`; mỗi lệnh trả `Result<T, ErrorDto>`; quét chạy ở thread nền, tiến độ phát qua sự kiện `scan-progress` và `scan_cancel` dừng được; DB nằm trong thư mục dữ liệu ứng dụng; khi khởi động ứng dụng gọi `recover` để đối chiếu lô dở dang; các hàm xử lý lệnh gọi được không cần cửa sổ và có test (`cargo test -p bo_app`) gồm trường hợp quét đang chạy mà gọi `scan_start` lần nữa bị từ chối.
- [x] `ac-4` (met): Logic chọn trong UI (vitest): mặc định đánh dấu xóa mọi bản trừ bản giữ lại gợi ý của mỗi nhóm; không thể đánh dấu xóa bản cuối còn lại của nhóm (nút bị vô hiệu); nút Áp dụng chỉ bật sau khi Xem trước thành công và có ít nhất một thao tác chạy được; tổng dung lượng thu hồi tính đúng; thao tác blocked hiện lý do và không tính vào dung lượng thu hồi.
- [x] `ac-5` (met): Bốn màn hình hoạt động với API giả (vitest + testing-library): Thư mục và quét (nhập hoặc chọn thư mục, bắt đầu, thanh tiến độ, hủy), Nhóm trùng (danh sách nhóm, bản giữ lại, thu hồi; không có nút xóa nào ở màn này), Xem trước và Áp dụng (danh sách thao tác, tổng số thao tác và dung lượng, ghi rõ xóa là chuyển vào Thùng rác Windows, bấm Áp dụng phải qua xác nhận nêu số cụ thể như "Chuyển N file vào Thùng rác?", rồi hiện kết quả với đường tắt hoàn tác), Lịch sử (các lô kể cả lô dở dang, nút Hoàn tác, cảnh báo hoàn tác chỉ được khi Thùng rác chưa bị dọn, kết quả); mọi chuỗi giao diện bằng tiếng Việt; trạng thái rỗng "không có file trùng" hiện thông báo tích cực; lỗi từ backend hiện thông báo thân thiện thay vì làm hỏng màn hình.
- [x] `ac-6` (met): Toàn bộ biên dịch và test xanh: `npm run build` (tsc nghiêm ngặt + vite) thành công, `cargo build -p bo_app` thành công (nhúng giao diện đã build), và toàn bộ `cargo test` của workspace đạt.
- [x] `ac-7` (met): Chạy thật: ứng dụng `bo_app` khởi động được, tạo cửa sổ chính tiêu đề `Book Organizer` và vẫn sống sau vài giây (smoke test tự động khởi chạy rồi tắt tiến trình).

## Required checks

- [x] `check-1` (focused): Dịch vụ và hợp đồng JSON của lõi (ac-1, ac-2) — pass (2026-12-13 23:36:11 +07:00)
- [x] `check-2` (full): Test giao diện đầy đủ (ac-4, ac-5) — pass (2026-12-13 23:39:45 +07:00)
- [x] `check-3` (focused): Lệnh Tauri không cần cửa sổ (ac-3) — pass (2026-12-13 23:37:47 +07:00)
- [x] `check-4` (focused): Build giao diện (ac-6) — pass (2026-12-13 23:39:12 +07:00)
- [x] `check-5` (full): Toàn bộ test Rust của workspace (ac-6) — pass (2026-12-13 23:40:10 +07:00)
- [x] `check-6` (focused): Smoke: build rồi khởi chạy bo_app, tìm cửa sổ chính (ac-7) — pass (2026-12-13 23:39:31 +07:00)
- [x] `check-7` (focused): Test giao diện tập trung (ac-4, ac-5) — pass (2026-12-13 23:38:57 +07:00)

## Decisions

- **d-service-layer** — Logic nghiệp vụ nằm ở bo_core::service (DTO serde camelCase); src-tauri chỉ là lớp mỏng gọi Service qua lệnh Tauri
  - _Why:_ Test được không cần cửa sổ/WebView, tách rõ hợp đồng JSON giữa Rust và UI
- **d-stateless-apply** — apply nhận lại lựa chọn và lập kế hoạch lại (planner thuần, xác định) thay vì giữ kế hoạch phía server
  - _Why:_ Không có trạng thái kế hoạch cũ để lệch với DB; preview và apply luôn cùng một thuật toán
- **d-ui-stack** — UI dùng Vite + React + TypeScript nghiêm ngặt, test bằng vitest + testing-library; api.ts bọc invoke và có bản giả cho test
  - _Why:_ Đúng stack đã chọn trong tài liệu kiến trúc; bản giả cho phép test màn hình mà không cần Tauri
- **d-vi-only** — Chuỗi giao diện chỉ tiếng Việt ở v0.1, gom vào một file để dễ i18n sau
  - _Why:_ Người dùng viết tiếng Việt; i18n không thuộc phạm vi task
- **d-no-bundle** — Không đóng gói installer/MSI (bundle.active = false); chỉ build exe debug
  - _Why:_ Đóng gói và ký thuộc milestone phát hành, không thuộc task này
- **d-dist-placeholder** — ui/dist/.gitkeep được commit để cargo build bo_app không lỗi khi chưa build UI; asset thật sinh bởi npm run build và không commit
  - _Why:_ tauri-build yêu cầu thư mục frontendDist tồn tại

## Residual risks

- **r-supply-chain** (medium) — Thêm cây phụ thuộc npm và crate tauri lớn; khóa bằng package-lock.json và Cargo.lock, cần rà soát khi nâng cấp
- **r-disk** (low) — Build Tauri debug tốn vài GB trong target/ trên ổ D: (còn ~7 GB); có thể cần dọn spikes/*/target
- **r-smoke-window** (low) — Smoke test mở cửa sổ thật trong vài giây trên máy dev, cần session desktop và WebView2
- **r-ui-not-visually-reviewed** (medium) — Test tự động không thay thế việc người dùng xem giao diện thật; bố cục và UX cần được duyệt bằng mắt
- **r-stale-after-apply** (low) — Sau Apply/Hoàn tác, bảng files vẫn giữ dòng cũ đến lần quét kế tiếp nên danh sách nhóm có thể cũ; UI chỉ cảnh báo quét lại. Nên cập nhật files trong executor ở task sau.
- **r-env-flaky-build** (low) — Máy dev thiếu bộ nhớ commit làm rustc crash ngẫu nhiên (0xc0000409) khi build crate windows/tauri; đã giảm debuginfo cho dependency, cần chạy lại khi gặp.

## Evidence

- `check-1` — pass (2026-12-13 23:36:11 +07:00): cargo test -p bo_core --test service --test contract — exit 0 _(1 earlier rerun not shown; see task.json for full history)_
- `check-3` — pass (2026-12-13 23:37:47 +07:00): cargo test -p bo_app — exit 0
- `check-4` — pass (2026-12-13 23:39:12 +07:00): npm build — exit 0 _(1 earlier rerun not shown; see task.json for full history)_
- `check-7` — pass (2026-12-13 23:38:57 +07:00): npm test -- tests/selection.test.ts tests/screens.test.tsx — exit 0
- `check-6` — pass (2026-12-13 23:39:31 +07:00): python -B tools/e2e/smoke_app.py — exit 0
- `check-2` — pass (2026-12-13 23:39:45 +07:00): npm test — exit 0
- `check-5` — pass (2026-12-13 23:40:10 +07:00): cargo test — exit 0
