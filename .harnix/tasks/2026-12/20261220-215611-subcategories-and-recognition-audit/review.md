# Phân loại con và rà soát lại nhận dạng

- **ID:** 20261220-215611-subcategories-and-recognition-audit
- **Mode:** full
- **Status:** completed/finishing
- **Created:** 2026-12-20 21:56:11 +07:00
- **Updated:** 2026-12-20 23:11:54 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 4/4 met or waived |
| Required checks | 100% | 6/6 passed |
| Residual risks | 2 | r1: medium, r2: low |

## Goal

Bổ sung bộ chủ đề con chi tiết cho các chủ đề chính, cải thiện nhận dạng bằng tín hiệu tác giả/series và xử lý subject/folder rác, đồng thời rà soát và sửa các assignment cũ bị gán sai do bộ mẫu trước mà không làm mất dữ liệu người dùng.

## Relevant paths

- `crates/core/src/classify.rs`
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

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `crates/core/src/classify.rs` | modified | +2130 / -129 |
| `crates/core/src/embed.rs` | modified | +91 / -0 |
| `crates/core/src/scanner_roots.rs` | modified | +182 / -1 |
| `crates/core/src/service/mod.rs` | modified | +2 / -2 |
| `crates/core/src/service_classify/ctx.rs` | modified | +244 / -31 |
| `crates/core/src/service_classify/exclusions.rs` | added | - |
| `crates/core/src/service_classify/mod.rs` | modified | +53 / -2 |
| `crates/core/src/service_classify/suggest.rs` | modified | +38 / -5 |
| `crates/core/src/service_classify/topics.rs` | modified | +578 / -21 |
| `crates/core/src/service_semantic.rs` | modified | +6 / -8 |
| `crates/core/src/store.rs` | modified | +39 / -1 |
| `crates/core/tests/apply_hardening.rs` | modified | +5 / -5 |
| `crates/core/tests/classify.rs` | modified | +325 / -10 |
| `crates/core/tests/migration.rs` | modified | +244 / -0 |
| `crates/core/tests/move_service.rs` | modified | +7 / -3 |
| `crates/core/tests/rename_service.rs` | modified | +3 / -2 |
| `crates/core/tests/scan_hardening.rs` | modified | +42 / -1 |
| `crates/core/tests/semantic.rs` | modified | +55 / -9 |
| `crates/core/tests/suggestions.rs` | modified | +9 / -4 |
| `crates/core/tests/topics.rs` | modified | +496 / -37 |
| `docs/03-architecture.md` | modified | +5 / -2 |
| `docs/05-classification.md` | modified | +32 / -4 |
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

- [x] `ac-1` (met): Bộ chủ đề con (dựa trên Fahasa/BISAC/DDC và kho sách thực tế) được định nghĩa cho các chủ đề chính, tạo tự động qua migration v12 và apply_template, giữ nguyên chủ đề người dùng.
- [x] `ac-2` (met): Sách khớp chủ đề con cụ thể được gán vào chủ đề con; lọc/đếm theo chủ đề cha bao gồm cả chủ đề con (và thẻ phụ); các ví dụ trong ảnh được phân loại đúng: hợp đồng mở tài khoản chứng khoán thuộc Đầu tư - Chứng khoán, bảo hiểm nhân thọ không còn ở Văn học, R. L. Stine thuộc Linh dị - Kinh dị.
- [x] `ac-3` (met): Rà soát nhận dạng: giảm gán sai do subject/folder chung, bổ sung tín hiệu tác giả/series cho bộ mẫu, và phân loại lại an toàn các assignment cũ do bộ mẫu trước tạo sai trên bản sao DB thật; không đụng file trên đĩa.
- [x] `ac-4` (met): Migration v12 idempotent, không mất dữ liệu; docs/03, docs/05, docs/11 cập nhật; toàn bộ check pass.

## Required checks

- [x] `check-suite` (full): Toàn bộ test của dự án phải xanh — pass (2026-12-20 23:11:18 +07:00)
- [x] `check-classify` (focused): Kiểm tra phân loại con, nhận dạng, migration v12 — pass (2026-12-20 23:09:59 +07:00)
- [x] `check-fmt` (focused): Định dạng Rust — pass (2026-12-20 23:10:02 +07:00)
- [x] `check-docs` (focused): Kiểm tra tài liệu — pass (2026-12-20 23:10:04 +07:00)
- [x] `check-ui-suite` (focused): Test giao diện — pass (2026-12-20 23:10:21 +07:00)
- [x] `check-lint` (full): Clippy toàn workspace — pass (2026-12-20 23:11:28 +07:00)

## Decisions

- **d1** — Thêm 69 chủ đề con (TEMPLATE_CHILDREN_VI) dưới 21 chủ đề chính, giữ 28 thể loại truyện; lọc/đếm theo chủ đề cha gồm toàn bộ cây con; ưu tiên chủ đề con khi cùng điểm.
  - _Why:_ Đáp ứng nhu cầu phân loại chi tiết (chứng khoán, bảo hiểm, lập trình, y học...) theo Fahasa/BISAC/DDC và kho thật; UI hiện có đã render được cây con.
- **d2** — Thêm tín hiệu tác giả cho bộ mẫu (W_AUTHOR 0.8); hạ subject chung ở chủ đề cha còn 0.55, bỏ folder khớp từ khóa chung của cha; nếu chủ đề con khớp tín hiệu trực tiếp thì chủ đề cha không cộng điểm từ khóa chung/subject.
  - _Why:_ Sửa các ca như R. L. Stine bị Thiếu nhi vì subject, sách tin học bị Khoa học vì subject/folder chung, và tên chương trình bị chủ đề cha hơn điểm.

## Residual risks

- **r1** (medium) — Migration v12 phân loại lại legacy assignment mà thuật toán cũ (bỏ dấu, khớp cả thư mục) có thể tạo ra; assignment người dùng tự gán tình cờ khớp từ khóa cũ cũng có thể bị đổi. Trên bản sao DB thật: 1932 assignment đổi chủ đề (nhiều sang chủ đề con), 32 assignment bị gỡ do không còn khớp.
- **r2** (low) — Một số sách không có tín hiệu khớp mới sẽ chuyển sang chưa gán thay vì giữ chủ đề cũ sai; người dùng có thể cần gán tay hoặc bấm Dùng bộ chủ đề mẫu để tự gán thêm các sách mới khớp từ khóa (ví dụ R. L. Stine subject Rung ron).

## Evidence

- `check-classify` — pass (2026-12-20 23:09:59 +07:00): cargo test -p bo_core --test classify --test semantic --test topics --test suggestions --test migration — exit 0
- `check-fmt` — pass (2026-12-20 23:10:02 +07:00): cargo fmt --check — exit 0
- `check-docs` — pass (2026-12-20 23:10:04 +07:00): python tools/check_docs.py — exit 0
- `check-ui-suite` — pass (2026-12-20 23:10:21 +07:00): npm --prefix ui run test — exit 0
- `check-suite` — pass (2026-12-20 23:11:18 +07:00): cargo test — exit 0
- `check-lint` — pass (2026-12-20 23:11:28 +07:00): cargo clippy --workspace --all-targets — exit 0
