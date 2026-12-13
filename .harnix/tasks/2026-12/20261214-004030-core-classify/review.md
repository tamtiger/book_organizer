# Cây chủ đề, đề xuất phân loại và quy tắc học

- **ID:** 20261214-004030-core-classify
- **Mode:** full
- **Epic:** 20261214-004028-v03-classify-move
- **Status:** completed/finishing
- **Created:** 2026-12-14 00:40:30 +07:00
- **Updated:** 2026-12-14 00:56:13 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 8/8 met or waived |
| Required checks | 100% | 5/5 passed |
| Residual risks | 1 | r-residual: low |

## Goal

Cây chủ đề, đề xuất phân loại và quy tắc học

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `crates/core/src/classify.rs` | added | - |
| `crates/core/src/lib.rs` | modified | +2 / -0 |
| `crates/core/src/normalize.rs` | modified | +10 / -0 |
| `crates/core/src/service.rs` | modified | +9 / -4 |
| `crates/core/src/service_classify.rs` | added | - |
| `crates/core/src/settings.rs` | modified | +10 / -0 |
| `crates/core/src/store.rs` | modified | +26 / -1 |
| `crates/core/tests/classify.rs` | added | - |
| `crates/core/tests/common/mod.rs` | modified | +11 / -1 |
| `crates/core/tests/contract.rs` | modified | +2 / -1 |
| `crates/core/tests/migration.rs` | modified | +10 / -8 |
| `crates/core/tests/suggestions.rs` | added | - |
| `crates/core/tests/topics.rs` | added | - |
| `ui/src/mockApi.ts` | modified | +1 / -1 |
| `ui/src/types.ts` | modified | +2 / -0 |
| `ui/tests/fakes.ts` | modified | +2 / -0 |
| `ui/tests/screens.test.tsx` | modified | +1 / -1 |
| `ui/tests/settings.test.tsx` | modified | +1 / -1 |

## Acceptance criteria

- [x] `ac-1` (met): Cây chủ đề: migration v5 thêm bảng `topics`, `topic_rules`, `assignments`; `apply_template` tạo bộ chủ đề mẫu tiếng Việt (Lập trình, Kinh tế, Văn học, Khoa học, Kỹ năng sống, Giáo khoa, Lịch sử, Ngoại ngữ, Y học, Khác) đúng một lần; thêm, đổi tên, xóa chủ đề hoạt động; tên rỗng trả `bad_topic`, tên trùng cùng cấp trả `topic_exists`, xóa chủ đề còn chủ đề con trả `topic_has_children`; xóa chủ đề gỡ luôn phân công và quy tắc học của nó.
- [x] `ac-2` (met): Tín hiệu phân loại (`classify::suggest`, hàm thuần): subject nhúng khớp từ khóa chủ đề (trọng số 0,85), tiêu đề (0,65) và tên thư mục cha (0,55) được so sau khi bỏ dấu và hạ chữ thường; điểm của một chủ đề là 1 trừ tích (1 - trọng số) của các tín hiệu khớp; chọn chủ đề điểm cao nhất; mỗi đề xuất có danh sách lý do tiếng Việt nêu rõ tín hiệu nào đóng góp; không có tín hiệu nào thì không đề xuất chủ đề (confidence 0).
- [x] `ac-3` (met): Mức tin cậy: `high` khi điểm không dưới ngưỡng cao (mặc định 0,8), `medium` khi không dưới ngưỡng thấp (mặc định 0,5), còn lại `low` (hàng chờ Cần xem); hai ngưỡng nằm trong Settings (`thresholdHigh`, `thresholdLow`), lưu và đọc lại được, giá trị ngoài (0;1] hoặc thấp lớn hơn cao bị `bad_settings`; file `is_scan` không có tín hiệu nào luôn ở mức `low` kèm cờ scan.
- [x] `ac-4` (met): Quy tắc học: gán chủ đề với `remember = author` hoặc `folder` lưu quy tắc; từ đó mọi file cùng tác giả (hoặc cùng tên thư mục cha) chưa gán tay được đề xuất chủ đề đó với điểm 0,95 hoặc 0,9 và lý do nêu rõ quy tắc; quy tắc tác giả so khớp sau khi bỏ dấu và hạ chữ thường, tác giả rỗng không tạo quy tắc.
- [x] `ac-5` (met): Gán tay: `assign` lưu phân công theo file và giữ qua lần quét lại; phân công thắng đề xuất tự động và hiện `assigned = true` với mức `assigned`; `topic_id = None` gỡ phân công; gán vào chủ đề không tồn tại trả `unknown_topic`; `assign_folder` gán mọi file cùng thư mục cha với file được chọn.
- [x] `ac-6` (met): Danh sách đề xuất (`suggestions`) phân trang (`limit`, `offset`, tối đa 500 mỗi trang) và lọc theo mức, chủ đề, chỉ PDF scan; trả kèm tổng số và số lượng theo từng mức (`high`, `medium`, `low`, `assigned`) tính trên toàn bộ kết quả lọc trước phân trang; mỗi mục có tên, tiêu đề, tác giả, năm, `isScan`, chủ đề, điểm, mức và lý do; hợp đồng JSON camelCase được test.
- [x] `ac-7` (met): Thumbnail: `thumbnail(file_id)` trả data URL PNG (`data:image/png;base64,...`) cho PDF scan, ghi cache trong thư mục `thumbs` cạnh DB theo (file, mtime) và dùng lại lần sau; file không phải PDF scan hoặc không đọc được trả lỗi `no_thumbnail`, id lạ trả `unknown_file`; không bao giờ ghi vào thư mục được quét.
- [x] `ac-8` (met): Toàn bộ test Rust và giao diện, rustfmt đều sạch, kể cả test hợp đồng của Settings mới và kiểu TypeScript tương ứng.

## Required checks

- [x] `check-1` (focused): Chủ đề, tín hiệu, mức tin cậy, quy tắc học, gán tay (ac-1..ac-5) — pass (2026-12-14 00:55:03 +07:00)
- [x] `check-2` (focused): Danh sách đề xuất, thumbnail, hợp đồng, migration (ac-6, ac-7) — pass (2026-12-14 00:55:07 +07:00)
- [x] `check-3` (focused): rustfmt (ac-8) — pass (2026-12-14 00:55:09 +07:00)
- [x] `check-4` (focused): Test giao diện (ac-8) — pass (2026-12-14 00:55:20 +07:00)
- [x] `check-5` (full): Toàn bộ test workspace (ac-8) — pass (2026-12-14 00:55:57 +07:00)

## Decisions

- **d-suggest-on-demand** — Đề xuất tự động tính khi cần từ dữ kiện hiện có, chỉ phân công của người dùng và quy tắc học được lưu
  - _Why:_ Tính 50.000 file trong bộ nhớ chỉ tốn vài trăm ms, không cần đồng bộ hai nguồn; đổi ngưỡng hay từ khóa có hiệu lực ngay
- **d-noisy-or** — Điểm chủ đề = 1 - tích(1 - trọng số tín hiệu); trọng số cố định trong mã, ngưỡng cấu hình được
  - _Why:_ Đơn giản, giải thích được (lý do từng tín hiệu), không cần dữ liệu huấn luyện; v0.4 thêm tín hiệu embeddings vào cùng công thức
- **d-keywords-in-code** — Từ khóa của mẫu chủ đề nằm trong mã và được lưu vào cột keywords của chủ đề khi áp dụng mẫu; người dùng có thể sửa
  - _Why:_ Chủ đề của người dùng cũng có từ khóa; mẫu chỉ là dữ liệu khởi đầu
- **d-thumb-cache** — Thumbnail cache trong thư mục thumbs cạnh DB, khóa theo (id file, mtime), PNG tối đa 200 px
  - _Why:_ Không ghi vào thư mục sách; tạo một lần cho PDF scan

## Residual risks

- **r-residual** (low) — Từ khóa mẫu và trọng số tín hiệu là ước lượng chưa đo trên tập mẫu có nhãn; quy tắc folder khớp theo tên thư mục cha (không phải cả đường dẫn) nên hai thư mục cùng tên dùng chung quy tắc; thumbnail chỉ có cho PDF scan

## Evidence

- `check-1` — pass (2026-12-14 00:55:03 +07:00): cargo test -p bo_core --test classify --test topics — exit 0 _(1 earlier rerun not shown; see task.json for full history)_
- `check-2` — pass (2026-12-14 00:55:07 +07:00): cargo test -p bo_core --test suggestions --test contract --test migration — exit 0
- `check-3` — pass (2026-12-14 00:55:09 +07:00): cargo fmt --all --check — exit 0
- `check-4` — pass (2026-12-14 00:55:20 +07:00): npm test — exit 0
- `check-5` — pass (2026-12-14 00:55:57 +07:00): cargo test — exit 0
