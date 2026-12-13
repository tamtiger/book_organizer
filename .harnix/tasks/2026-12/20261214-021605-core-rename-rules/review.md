# Bộ quy tắc đổi tên thuần và bộ quy tắc đã lưu

- **ID:** 20261214-021605-core-rename-rules
- **Mode:** full
- **Epic:** 20261214-021604-v03b-rename
- **Status:** completed/finishing
- **Created:** 2026-12-14 02:16:05 +07:00
- **Updated:** 2026-12-14 02:21:07 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 7/7 met or waived |
| Required checks | 100% | 5/5 passed |
| Residual risks | 1 | r-residual: low |

## Goal

Bộ quy tắc đổi tên thuần và bộ quy tắc đã lưu

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `Cargo.lock` | modified | +1 / -0 |
| `crates/core/Cargo.toml` | modified | +1 / -0 |
| `crates/core/src/lib.rs` | modified | +2 / -0 |
| `crates/core/src/rename.rs` | added | - |
| `crates/core/src/service.rs` | modified | +1 / -0 |
| `crates/core/src/service_rename.rs` | added | - |
| `crates/core/src/store.rs` | modified | +11 / -1 |
| `crates/core/tests/rename.rs` | added | - |
| `crates/core/tests/rename_service.rs` | added | - |

## Acceptance criteria

- [x] `ac-1` (met): Kiểm tra quy tắc (`rename::validate`): trường mẫu không tồn tại, ngoặc `[`/`{` không cân hoặc lồng nhau, regex sai hay vượt giới hạn kích thước, số bước hoặc độ rộng đánh số ngoài khoảng trả lỗi `bad_rule` bằng tiếng Việt, nêu rõ phần sai; quy tắc hợp lệ được đọc/ghi JSON có trường `type`.
- [x] `ac-2` (met): Mẫu từ metadata: `{title}`, `{author}`, `{year}`, `{isbn}`, `{topic}`, `{name}` (và bí danh `{tieu_de}`, `{tac_gia}`, `{nam}`, `{chu_de}`); `[...]` là phần tùy chọn bị bỏ nguyên khối khi một trường trong đó rỗng (mẫu mặc định `{title}[ - {author}][ ({year})]` cho `Clean Code - Robert Martin (2008)`, thiếu tác giả thì `Clean Code (2008)`); trường bắt buộc ngoài `[...]` bị thiếu thì kết quả báo `missing` và không tạo tên; `\` thoát ký tự kế tiếp.
- [x] `ac-3` (met): Quy tắc làm sạch, hoa thường, tìm/thay và đánh số hoạt động đúng và áp lần lượt theo thứ tự: gạch dưới thành cách, bỏ dấu `(1)`/`- Copy`/`[website]`, gộp khoảng trắng, trim kể cả dấu chấm cuối; chế độ lower/upper/title/sentence xử lý đúng chữ Việt có dấu; tìm/thay chữ thường hoặc regex có nhóm bắt `$1`, tùy chọn phân biệt hoa thường; đánh số tiền tố/hậu tố với start, step, độ rộng, dấu phân cách theo thứ tự chọn; phần mở rộng luôn giữ nguyên.
- [x] `ac-4` (met): Tên kết quả được làm sạch: ký tự cấm Windows thành `_`, bỏ dấu chấm và cách ở cuối, tên rỗng sau xử lý báo `missing`, tên dài bị cắt ở ranh giới ký tự (không cắt giữa chữ có dấu) theo giới hạn cho trước mà vẫn giữ phần mở rộng.
- [x] `ac-5` (met): Bộ quy tắc đã lưu: migration v7 thêm bảng `rename_rulesets`; `save_ruleset` (cùng tên, không phân biệt hoa thường, thì cập nhật), `rulesets`, `delete_ruleset`; bộ quy tắc không hợp lệ bị từ chối `bad_rule` và không được lưu; tên rỗng là `bad_ruleset_name`; id lạ khi xóa là `unknown_ruleset`.
- [x] `ac-6` (met): Xem trước đổi tên (`rename_preview`) trả cho từng file tên cũ, tên mới, trạng thái (`changed`, `unchanged`, `missing_data`, `blocked`), lý do và cờ hậu tố do trùng tên; dữ liệu từ metadata và chủ đề đã gán; đánh số theo thứ tự đường dẫn; không đụng tới file nào; tên trùng nhau hoặc trùng file có sẵn được thêm hậu tố ` (2)` như di chuyển; hợp đồng JSON camelCase được test.
- [x] `ac-7` (met): Toàn bộ test Rust và giao diện, rustfmt và clippy đều sạch.

## Required checks

- [x] `check-1` (focused): Bộ quy tắc thuần (ac-1..ac-4) — pass (2026-12-14 02:19:44 +07:00)
- [x] `check-2` (focused): Bộ quy tắc đã lưu, xem trước, hợp đồng, migration (ac-5, ac-6) — pass (2026-12-14 02:19:49 +07:00)
- [x] `check-3` (focused): rustfmt (ac-7) — pass (2026-12-14 02:19:51 +07:00)
- [x] `check-4` (focused): Test giao diện (ac-7) — pass (2026-12-14 02:20:03 +07:00)
- [x] `check-5` (full): Toàn bộ test workspace (ac-7) — pass (2026-12-14 02:20:47 +07:00)

## Decisions

- **d-optional-groups** — Phần tùy chọn của mẫu viết trong [ ] thay vì cú pháp điều kiện
  - _Why:_ Đơn giản, người dùng đọc là hiểu, đúng yêu cầu bỏ ' - {tac_gia}' khi thiếu tác giả
- **d-regex-crate** — Dùng crate regex (thời gian tuyến tính, giới hạn kích thước) cho tìm/thay
  - _Why:_ Chống regex bùng nổ do người dùng nhập; không cần tự viết
- **d-rules-json** — Quy tắc là enum serde gắn nhãn type, lưu nguyên JSON trong bảng rename_rulesets
  - _Why:_ Dùng chung một định dạng cho giao diện, lưu trữ và kiểm tra

## Residual risks

- **r-residual** (low) — Chế độ title case dùng Unicode đơn giản nên từ viết tắt như PDF bị hạ chữ; tên cắt theo ký tự chứ không theo từ; regex người dùng bị giới hạn 1 MB nhưng chưa có thời gian chờ tối đa

## Evidence

- `check-1` — pass (2026-12-14 02:19:44 +07:00): cargo test -p bo_core --test rename — exit 0
- `check-2` — pass (2026-12-14 02:19:49 +07:00): cargo test -p bo_core --test rename_service --test migration --test contract — exit 0
- `check-3` — pass (2026-12-14 02:19:51 +07:00): cargo fmt --all --check — exit 0
- `check-4` — pass (2026-12-14 02:20:03 +07:00): npm test — exit 0
- `check-5` — pass (2026-12-14 02:20:47 +07:00): cargo test — exit 0
