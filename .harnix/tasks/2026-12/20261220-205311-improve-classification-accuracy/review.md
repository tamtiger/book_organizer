# Cải thiện thuật toán nhận diện phân loại

- **ID:** 20261220-205311-improve-classification-accuracy
- **Mode:** lite
- **Status:** completed/finishing
- **Created:** 2026-12-20 20:53:11 +07:00
- **Updated:** 2026-12-20 21:30:26 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 4/4 met or waived |
| Required checks | 100% | 5/5 passed |
| Residual risks | 2 | r1: medium, r2: low |

## Goal

Giảm gợi ý và tự gán sai trong Phân loại: phân biệt dấu tiếng Việt, dùng tên file khi thiếu tiêu đề, ưu tiên cụm từ cụ thể, hiệu chỉnh tín hiệu ngữ nghĩa theo IDF/top-k/biên độ và bổ sung từ khóa mẫu còn thiếu mà không làm mất dữ liệu người dùng.

## Relevant paths

- `crates/core/src/classify.rs`
- `crates/core/src/embed.rs`
- `crates/core/src/service_classify/ctx.rs`
- `crates/core/src/service_classify/suggest.rs`
- `crates/core/src/service_classify/topics.rs`
- `crates/core/src/store.rs`
- `crates/core/tests/classify.rs`
- `crates/core/tests/migration.rs`
- `crates/core/tests/semantic.rs`
- `crates/core/tests/suggestions.rs`
- `crates/core/tests/topics.rs`
- `docs/03-architecture.md`
- `docs/05-classification.md`
- `docs/11-user-guide.md`

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `crates/core/src/classify.rs` | modified | +1039 / -119 |
| `crates/core/src/embed.rs` | modified | +91 / -0 |
| `crates/core/src/scanner_roots.rs` | modified | +182 / -1 |
| `crates/core/src/service/mod.rs` | modified | +2 / -2 |
| `crates/core/src/service_classify/ctx.rs` | modified | +243 / -31 |
| `crates/core/src/service_classify/exclusions.rs` | added | - |
| `crates/core/src/service_classify/mod.rs` | modified | +53 / -2 |
| `crates/core/src/service_classify/suggest.rs` | modified | +16 / -3 |
| `crates/core/src/service_classify/topics.rs` | modified | +361 / -21 |
| `crates/core/src/service_semantic.rs` | modified | +6 / -8 |
| `crates/core/src/store.rs` | modified | +33 / -1 |
| `crates/core/tests/apply_hardening.rs` | modified | +5 / -5 |
| `crates/core/tests/classify.rs` | modified | +190 / -8 |
| `crates/core/tests/migration.rs` | modified | +130 / -0 |
| `crates/core/tests/move_service.rs` | modified | +7 / -3 |
| `crates/core/tests/rename_service.rs` | modified | +3 / -2 |
| `crates/core/tests/scan_hardening.rs` | modified | +42 / -1 |
| `crates/core/tests/semantic.rs` | modified | +51 / -9 |
| `crates/core/tests/suggestions.rs` | modified | +9 / -4 |
| `crates/core/tests/topics.rs` | modified | +422 / -34 |
| `docs/03-architecture.md` | modified | +4 / -2 |
| `docs/05-classification.md` | modified | +23 / -4 |
| `docs/11-user-guide.md` | modified | +7 / -4 |
| `src-tauri/src/core.rs` | modified | +26 / -5 |
| `src-tauri/src/lib.rs` | modified | +36 / -5 |
| `src-tauri/tests/core.rs` | modified | +7 / -2 |
| `ui/src/api.ts` | modified | +16 / -1 |
| `ui/src/mockApi.ts` | modified | +143 / -6 |
| `ui/src/screens/OrganizeScreen.tsx` | modified | +200 / -31 |
| `ui/src/strings.ts` | modified | +15 / -1 |
| `ui/src/styles.css` | modified | +13 / -6 |
| `ui/src/types.ts` | modified | +33 / -0 |
| `ui/tests/fakes.ts` | modified | +6 / -1 |
| `ui/tests/mockapi.test.ts` | modified | +29 / -0 |
| `ui/tests/newbooks.test.tsx` | modified | +1 / -0 |
| `ui/tests/organize.test.tsx` | modified | +91 / -3 |
| `ui/tests/polish.test.tsx` | modified | +1 / -0 |
| `ui/tests/rename.test.tsx` | modified | +1 / -0 |
| `ui/tests/review-ui.test.tsx` | modified | +1 / -0 |
| `ui/tests/screens.test.tsx` | modified | +6 / -1 |
| `ui/tests/theme.test.tsx` | modified | +1 / -1 |
| `ui/tests/uifixes.test.tsx` | modified | +1 / -0 |

## Acceptance criteria

- [x] `ac-1` (met): Khớp từ khóa phân biệt dấu tiếng Việt (thơ/thở/thọ, toán/toàn, truyện/truyền, đảng/đang), vẫn khớp văn bản không dấu, ưu tiên cụm từ dài hơn và dùng tên file khi tiêu đề thiếu hoặc là placeholder.
- [x] `ac-2` (met): Tín hiệu ngữ nghĩa dùng embedding giữ dấu kèm biến thể không dấu trọng số thấp, IDF theo thư viện, điểm chủ đề chống lệch kích thước (top-k/centroid cải tiến) cùng ngưỡng sàn và biên độ để không gợi ý tự tin từ tương đồng thấp.
- [x] `ac-3` (met): Các trường hợp trong ảnh (Deep Learning, 200+ lời nhắc chatGPT, cau chuyen BDS, 1988, 11 Lời Khuyên, 38 Cách Cư Xử, Bí mật Apple, tài liệu không có tiêu đề) không còn bị gán sai kiểu Văn học/Thiếu nhi; có test hồi quy; apply_template vẫn idempotent, không sửa assignment/thẻ/loại trừ hiện có và không đụng đĩa.
- [x] `ac-4` (met): docs/05-classification.md mô tả đúng thuật toán mới và các kiểm tra liên quan đều pass.

## Required checks

- [x] `check-suite` (full): Toàn bộ test của dự án phải xanh — pass (2026-12-20 21:30:00 +07:00)
- [x] `check-classify` (focused): Kiểm tra thuật toán phân loại, từ khóa, ngữ nghĩa, áp dụng mẫu và migration v11 — pass (2026-12-20 21:28:55 +07:00)
- [x] `check-fmt` (focused): Định dạng Rust — pass (2026-12-20 21:28:45 +07:00)
- [x] `check-docs` (focused): Kiểm tra tài liệu — pass (2026-12-20 21:23:02 +07:00)
- [x] `check-lint` (full): Clippy toàn workspace — pass (2026-12-20 21:29:04 +07:00)

## Decisions

- **d1** — Khớp từ khóa theo dấu tiếng Việt: nếu từ khóa có dấu thì văn bản có dấu phải khớp đúng dấu, văn bản không dấu vẫn khớp; ưu tiên cụm từ dài hơn và dùng tên file khi tiêu đề trống/placeholder.
  - _Why:_ Sửa nhầm thơ/thở, toán/toàn, truyện/truyền, đảng/đang và nhầm khoa học viễn tưởng với khoa học mà vẫn nhận file không dấu.
- **d2** — Tín hiệu ngữ nghĩa dùng embedding giữ dấu kèm biến thể không dấu trọng số thấp, IDF theo thư viện, điểm chủ đề lấy trung bình top-3 sách đã gán gần nhất thay vì centroid thô, kèm ngưỡng sàn và biên độ so với chủ đề thứ hai.
  - _Why:_ Centroid thô bị lệch theo kích thước chủ đề và từ chung; tương đồng 19-27% từng bị khuếch đại thành 54-85% tự tin.
- **d3** — Thêm migration schema v11 chỉ bổ sung từ khóa mẫu còn thiếu vào chủ đề mẫu hiện có (theo tên, và theo chủ đề cha với thể loại truyện), giữ từ khóa riêng; không đổi assignment/thẻ/loại trừ hay file.
  - _Why:_ Để DB cũ nhận từ khóa mới (deep learning, bđs, selfhelp, truyện, apple, cờ tướng, y thuật...) ngay khi mở app mà không cần người dùng bấm lại bộ mẫu.
- **d4** — Tín hiệu ngữ nghĩa chỉ dùng assignment khớp từ khóa tiêu đề/mô tả (hoặc chủ đề không có từ khóa), cần điểm >=0.38, biên độ >=0.05 so với chủ đề thứ hai, tiêu đề ngắn cần >=0.55, và tối đa chỉ đạt mức Trung bình (0.60).
  - _Why:_ Tránh gợi ý sai tự tin từ tương đồng tiêu đề thấp và không để assignment cũ sai dấu/thư mục dạy sai mô hình.

## Residual risks

- **r1** (medium) — Các assignment cũ do bộ mẫu trước tạo sai (chỉ khớp tên thư mục chung hoặc lỗi dấu cũ) vẫn được giữ trong DB và vẫn hiện ở tab Đã gán; chúng không còn được dùng làm láng giềng ngữ nghĩa nhưng người dùng có thể cần rà lại/gán lại.
- **r2** (low) — Gợi ý ngữ nghĩa được làm thận trọng: tương đồng dưới 0,38 hoặc không rõ hơn chủ đề thứ hai 0,05 sẽ để trống chủ đề thay vì đoán, nên số sách Cần xem không có gợi ý tăng lên.

## Evidence

- skipped (2026-12-20 21:22:32 +07:00): Task contract revised at persisted replan: Bổ sung kiểm tra migration v11 vào check-classify và sửa input check-lint để digest khớp file thực tế
- `check-classify` — pass (2026-12-20 21:28:55 +07:00): cargo test -p bo_core --test classify --test semantic --test topics --test suggestions --test embed --test migration — exit 0 _(2 earlier reruns not shown; see task.json for full history)_
- `check-fmt` — pass (2026-12-20 21:28:45 +07:00): cargo fmt --check — exit 0 _(2 earlier reruns not shown; see task.json for full history)_
- `check-docs` — pass (2026-12-20 21:23:02 +07:00): python tools/check_docs.py — exit 0
- `check-suite` — pass (2026-12-20 21:30:00 +07:00): cargo test — exit 0 _(2 earlier reruns not shown; see task.json for full history)_
- `check-lint` — pass (2026-12-20 21:29:04 +07:00): cargo clippy --workspace --all-targets — exit 0 _(2 earlier reruns not shown; see task.json for full history)_
