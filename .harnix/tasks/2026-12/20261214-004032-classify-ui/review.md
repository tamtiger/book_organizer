# Giao diện phân loại và kế hoạch di chuyển

- **ID:** 20261214-004032-classify-ui
- **Mode:** full
- **Epic:** 20261214-004028-v03-classify-move
- **Status:** completed/finishing
- **Created:** 2026-12-14 00:40:32 +07:00
- **Updated:** 2026-12-14 02:15:35 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 7/7 met or waived |
| Required checks | 100% | 6/6 passed |
| Residual risks | 1 | r-residual: low |

## Goal

Giao diện phân loại và kế hoạch di chuyển

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `crates/core/src/mover.rs` | modified | +224 / -98 |
| `crates/core/src/service_classify.rs` | modified | +17 / -5 |
| `crates/core/src/service_move.rs` | modified | +3 / -2 |
| `crates/core/tests/mover.rs` | modified | +248 / -3 |
| `crates/core/tests/suggestions.rs` | modified | +14 / -2 |
| `src-tauri/src/core.rs` | modified | +55 / -2 |
| `src-tauri/src/lib.rs` | modified | +69 / -2 |
| `src-tauri/tests/core.rs` | modified | +86 / -0 |
| `ui/src/App.tsx` | modified | +4 / -1 |
| `ui/src/api.ts` | modified | +30 / -0 |
| `ui/src/mockApi.ts` | modified | +80 / -1 |
| `ui/src/screens/HistoryScreen.tsx` | modified | +2 / -0 |
| `ui/src/screens/MovePanel.tsx` | added | - |
| `ui/src/screens/OrganizeScreen.tsx` | added | - |
| `ui/src/strings.ts` | modified | +82 / -0 |
| `ui/src/styles.css` | modified | +10 / -0 |
| `ui/src/types.ts` | modified | +88 / -0 |
| `ui/tests/fakes.ts` | modified | +11 / -0 |
| `ui/tests/organize.test.tsx` | added | - |
| `ui/tests/screens.test.tsx` | modified | +11 / -0 |

## Acceptance criteria

- [x] `ac-1` (met): Lệnh Tauri: `get_topics`, `apply_template`, `add_topic`, `rename_topic`, `delete_topic`, `assign`, `assign_folder`, `suggestions`, `thumbnail`, `preview_move`, `apply_move`; `apply_move` bị từ chối khi đang quét (`scan_running`) hoặc có lệnh ghi khác (`busy`), như `apply`; test tầng Core xác nhận các từ chối này và rằng quét lại không làm mất phân công.
- [x] `ac-2` (met): Màn hình Phân loại: cây chủ đề với số lượng file mỗi chủ đề, nút tạo chủ đề mẫu khi chưa có chủ đề nào, thêm, đổi tên và xóa chủ đề (xóa có xác nhận); lỗi `topic_exists` và `bad_topic` hiện thành thông báo tiếng Việt.
- [x] `ac-3` (met): Danh sách đề xuất phân trang theo bộ lọc mức (Tất cả, Cao, Trung bình, Cần xem, Đã gán), chủ đề và chỉ PDF scan; mỗi dòng hiện tên, tác giả, năm, chủ đề đề xuất, độ tin cậy dạng phần trăm và các lý do tiếng Việt; PDF scan có nút Xem bìa tải ảnh thumbnail theo yêu cầu; có nút Tải thêm khi còn mục.
- [x] `ac-4` (met): Gán chủ đề: chọn dòng rồi gán cho chủ đề được chọn kèm tùy chọn ghi nhớ theo tác giả hoặc thư mục; gán cả thư mục; gỡ gán; nút Chấp nhận các đề xuất mức cao gán mọi đề xuất mức cao trong một thao tác (duyệt hết các trang); chọn tất cả mục trong bộ lọc hiện tại kể cả các trang chưa tải.
- [x] `ac-5` (met): Di chuyển: chọn thư mục đích (nhớ trong Settings.destRoot), Xem trước hiện số file, số bị đổi tên do trùng, số khác ổ đĩa, tổng dung lượng, bảng từ nguồn đến đích và lý do bị chặn bằng tiếng Việt; Áp dụng có hộp xác nhận nêu rõ file được chuyển thật; kết quả hiện số liệu và nút Hoàn tác lô; không có lệnh nào chạy khi chưa xác nhận.
- [x] `ac-6` (met): Lịch sử hiển thị loại lô (Xóa hoặc Di chuyển); lý do hoàn tác bị bỏ qua của lô di chuyển (`occupied`, `changed`, `missing`) hiện bằng tiếng Việt; cảnh báo hoàn tác của lô di chuyển không nhắc Thùng rác.
- [x] `ac-7` (met): Toàn bộ test Rust, test giao diện, tsc, build UI, rustfmt và clippy đều sạch; test smoke e2e của app vẫn chạy.

## Required checks

- [x] `check-1` (focused): Test giao diện màn hình Phân loại và lịch sử (ac-2..ac-6) — pass (2026-12-14 02:13:19 +07:00)
- [x] `check-2` (focused): Test tầng Core của Tauri (ac-1) — pass (2026-12-14 02:14:46 +07:00)
- [x] `check-3` (focused): rustfmt (ac-7) — pass (2026-12-14 02:14:38 +07:00)
- [x] `check-4` (focused): Build giao diện (ac-7) — pass (2026-12-14 02:13:41 +07:00)
- [x] `check-5` (focused): Toàn bộ test giao diện (ac-7) — pass (2026-12-14 02:13:52 +07:00)
- [x] `check-6` (full): Toàn bộ test workspace (ac-7) — pass (2026-12-14 02:15:09 +07:00)

## Decisions

- **d-one-screen** — Gộp cây chủ đề, danh sách đề xuất và di chuyển trong một màn hình Phân loại, kế hoạch di chuyển hiện ngay dưới danh sách
  - _Why:_ Quy trình phân loại -> xem trước -> áp dụng liền mạch; tránh chuyền trạng thái chọn giữa các màn hình
- **d-select-all-fetch** — Chọn tất cả theo bộ lọc bằng cách duyệt hết các trang (500 mỗi trang) ở phía giao diện
  - _Why:_ Không cần thêm lệnh backend; tối đa vài chục lần gọi cho 50.000 file
- **d-thumb-lazy** — Ảnh bìa chỉ tải khi người dùng bấm Xem bìa
  - _Why:_ Tránh giải mã hàng trăm PDF scan khi mở màn hình

## Residual risks

- **r-residual** (low) — Giao diện chưa được kiểm tra bằng mắt trong cửa sổ Tauri thật; đổi tên/xóa chủ đề dùng window.prompt/confirm; bản sao khác ổ đĩa vẫn chưa thử trên hai ổ vật lý; chủ đề con chưa có giao diện tạo (core đã hỗ trợ)

## Evidence

- `check-1` — pass (2026-12-14 02:13:19 +07:00): npx vitest run tests/organize.test.tsx tests/screens.test.tsx — exit 0
- `check-2` — pass (2026-12-14 02:14:46 +07:00): cargo test -p bo_app --test core — exit 0 _(1 earlier rerun not shown; see task.json for full history)_
- `check-3` — pass (2026-12-14 02:14:38 +07:00): cargo fmt --all --check — exit 0 _(1 earlier rerun not shown; see task.json for full history)_
- `check-4` — pass (2026-12-14 02:13:41 +07:00): npm build — exit 0
- `check-5` — pass (2026-12-14 02:13:52 +07:00): npm test — exit 0
- `check-6` — pass (2026-12-14 02:15:09 +07:00): cargo test — exit 0 _(1 earlier rerun not shown; see task.json for full history)_
