# Lõi nghi trùng, blocking và quy tắc giữ bản

- **ID:** 20261214-002126-core-similar-keep
- **Mode:** full
- **Epic:** 20261214-002125-v02-similar
- **Status:** completed/finishing
- **Created:** 2026-12-14 00:21:26 +07:00
- **Updated:** 2026-12-14 00:35:05 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 7/7 met or waived |
| Required checks | 100% | 4/4 passed |
| Residual risks | 1 | r-residual: low |

## Goal

Lõi nghi trùng, blocking và quy tắc giữ bản

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `crates/core/Cargo.toml` | modified | +1 / -1 |
| `crates/core/src/dedupe.rs` | modified | +29 / -12 |
| `crates/core/src/keep.rs` | added | - |
| `crates/core/src/lib.rs` | modified | +4 / -0 |
| `crates/core/src/normalize.rs` | added | - |
| `crates/core/src/scanner.rs` | modified | +15 / -4 |
| `crates/core/src/service.rs` | modified | +119 / -3 |
| `crates/core/src/settings.rs` | added | - |
| `crates/core/src/similar.rs` | added | - |
| `crates/core/src/store.rs` | modified | +13 / -2 |
| `crates/core/tests/contract.rs` | modified | +48 / -1 |
| `crates/core/tests/dedupe.rs` | modified | +2 / -2 |
| `crates/core/tests/keep.rs` | added | - |
| `crates/core/tests/migration.rs` | modified | +56 / -7 |
| `crates/core/tests/normalize.rs` | added | - |
| `crates/core/tests/planner.rs` | modified | +2 / -0 |
| `crates/core/tests/scanner.rs` | modified | +18 / -0 |
| `crates/core/tests/service.rs` | modified | +113 / -0 |
| `crates/core/tests/similar.rs` | added | - |

## Acceptance criteria

- [x] `ac-1` (met): Chuẩn hóa tên (`normalize::normalize_name`): NFC rồi bỏ dấu tiếng Việt (đ→d), hạ chữ thường, bỏ phần mở rộng, bỏ hậu tố sao chép (`(1)`, `- Copy`, `copy of`), bỏ từ rác (`final`), đổi ký tự phân cách thành khoảng trắng và gộp khoảng trắng; giữ riêng các token phiên bản (năm 1900-2099, `2nd/3rd/4th edition`, `ed 4`, `v2`, `vol 3`, `tap 2`) trong `version_tokens` đã sắp xếp, không lẫn vào `tokens` cơ sở; hai tên chỉ khác dấu/hoa thường/phân cách cho cùng `key`.
- [x] `ac-2` (met): Nhóm nghi trùng (`similar::similar_groups`): chỉ gom các file vật lý khác nhau (không hardlink, không rỗng, không lỗi); cụm mà mọi thành viên cùng `hash_full` không được báo (đó là trùng chắc chắn); loại nhóm theo thứ tự ưu tiên `version` (token phiên bản khác nhau), `format` (cùng khóa tên, khác phần mở rộng), `size` (tên giống và dung lượng chênh ≤ ngưỡng %), `name` (tên giống, nội dung khác); hai tên không liên quan không vào cùng nhóm; mỗi nhóm có lý do tiếng Việt và điểm tương đồng.
- [x] `ac-3` (met): Blocking theo tiền tố token hiếm nhất (prefix filtering, không bỏ sót cặp có Dice từ ngưỡng trở lên); khối vượt giới hạn bị bỏ qua và đếm trong skipped_blocks; 50.000 tên tổng hợp: số cặp so sánh dưới 1% của n(n-1)/2 và dưới 20 giây trong bản debug.
- [x] `ac-4` (met): Quy tắc giữ bản (`keep::rank`): sắp theo thứ tự (1) thư mục ưu tiên, (2) thứ tự định dạng cấu hình (mặc định epub > pdf > mobi > khác), (3) điểm metadata (chưa có dữ liệu nên coi là bằng nhau, chừa chỗ cho v0.3), (4) dung lượng lớn hơn khi cùng định dạng, (5) ngày tạo cũ hơn, nhưng không dùng ngày tạo khi nó bất thường (ngày tạo mới hơn ngày sửa quá 1 ngày, dấu hiệu bản sao chép) mà dùng ngày sửa, rồi đường dẫn ngắn, rồi thứ tự chữ cái; luôn trả lý do cho tiêu chí quyết định; `exact_groups` dùng cùng quy tắc và với cấu hình mặc định giữ nguyên hành vi v0.1.
- [x] `ac-5` (met): Lưu trữ: migration v3 thêm bảng `settings` (khóa/giá trị), `dismissals` (khóa nhóm đã bỏ qua) và cột `files.ctime` (cho phép NULL); DB v2 có dữ liệu nâng lên v3 không mất dòng nào; scanner ghi `ctime` (nano giây) cho file mới quét.
- [x] `ac-6` (met): Dịch vụ: `Service::similar_groups`, `settings`, `save_settings`, `dismiss_similar` trả DTO camelCase đã được test hợp đồng; cài đặt (thư mục ưu tiên, thứ tự định dạng, ngưỡng tên, ngưỡng dung lượng %, giới hạn khối) được lưu và đọc lại, giá trị không hợp lệ bị từ chối bằng mã lỗi `bad_settings`; nhóm đã bỏ qua không xuất hiện lại; nhóm nghi trùng không bao giờ xóa được: `apply` với `group_id` của nhóm nghi trùng trả `unknown_group` và không file nào bị đụng tới.
- [x] `ac-7` (met): Toàn bộ bộ test của workspace, clippy và rustfmt đều sạch sau thay đổi (không làm hỏng test v0.1).

## Required checks

- [x] `check-1` (focused): Chuẩn hóa tên, nhóm nghi trùng và blocking (ac-1, ac-2, ac-3) — pass (2026-12-14 00:34:19 +07:00)
- [x] `check-2` (focused): Quy tắc giữ bản, migration v3, dịch vụ và hợp đồng JSON (ac-4, ac-5, ac-6) — pass (2026-12-14 00:34:23 +07:00)
- [x] `check-3` (full): Toàn bộ test workspace (ac-7) — pass (2026-12-14 00:34:42 +07:00)
- [x] `check-4` (focused): rustfmt không đổi gì (ac-7) — pass (2026-12-14 00:34:25 +07:00)

## Decisions

- **d-keep-no-meta** — Tiêu chí 3 của quy tắc giữ bản (metadata đầy đủ hơn) chưa có dữ liệu ở v0.2: coi bằng nhau, v0.3 nối điểm metadata vào
  - _Why:_ Metadata chỉ có từ v0.3; giữ đúng thứ tự ưu tiên ở tài liệu 04 mà không bịa dữ liệu
- **d-similar-not-deletable** — Nhóm nghi trùng chỉ xem, so sánh, bỏ qua; không đưa vào kế hoạch xóa (executor chỉ xóa khi có bản cùng hash còn lại)
  - _Why:_ FR-9: nghi trùng phải duyệt tay; nội dung khác nhau nên xóa một bản là mất dữ liệu thật
- **d-blocking** — Blocking theo hai token hiếm nhất (df thấp nhất), độ giống là hệ số Dice trên tập token cơ sở, mặc định 0.85; cụm bằng union-find
  - _Why:_ Tự cài đặt, không thêm phụ thuộc; so 50.000 tên không O(n²)

## Residual risks

- **r-residual** (low) — Bản ghi cũ chưa có ctime đến lần quét lại nên quy tắc ngày tạo dùng ngày sửa; điểm metadata chưa có dữ liệu đến v0.3; nhóm nghi trùng chuỗi dài có thể nối chéo (A~B, B~C) nên điểm lấy mức thấp nhất

## Evidence

- skipped (2026-12-14 00:28:28 +07:00): Task contract revised at persisted replan: prefix filtering
- `check-1` — pass (2026-12-14 00:34:19 +07:00): cargo test -p bo_core --test normalize --test similar — exit 0
- `check-2` — pass (2026-12-14 00:34:23 +07:00): cargo test -p bo_core --test keep --test migration --test service --test contract --test dedupe — exit 0
- `check-4` — pass (2026-12-14 00:34:25 +07:00): cargo fmt --all --check — exit 0
- `check-3` — pass (2026-12-14 00:34:42 +07:00): cargo test — exit 0
