# Ưu tiên thư mục đã phân loại và tên file đầy đủ khi chọn bản giữ

- **ID:** 20261220-102929-keep-rules-folder-name
- **Mode:** lite
- **Status:** completed/finishing
- **Created:** 2026-12-20 10:29:29 +07:00
- **Updated:** 2026-12-20 10:37:19 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 3/3 met or waived |
| Required checks | 100% | 3/3 passed |
| Residual risks | 1 | r-heuristic-name: low |

## Goal

Cập nhật quy tắc chọn bản giữ trong nhóm trùng để ưu tiên file nằm trong thư mục đã phân loại (ví dụ Selfhelp, Kien thuc) thay vì thư mục chưa phân loại (Other, Downloads...), và ưu tiên tên file có thông tin hữu ích như dấu hiệu bản scan (scan), tác giả sau ' - ', năm; xếp sau tên có hậu tố sao chép; giữ nguyên các tiêu chí cũ khi hòa.

## Non-goals

- Không thay đổi API/DTO, schema settings, frontend UI hay thêm dependency
- Không đổi thuật toán hash/nhóm trùng hay hành vi xóa/move
- Không thêm cấu hình giao diện mới trong task này

## Relevant paths

- `crates/core/src/keep.rs`
- `crates/core/tests/keep.rs`
- `crates/core/tests/dedupe.rs`
- `docs/04-duplicate-detection.md`

## Relevant specs

- `.harnix/spec/guides/common.md`
- `docs/04-duplicate-detection.md`

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `crates/core/src/keep.rs` | modified | +160 / -8 |
| `crates/core/tests/keep.rs` | modified | +118 / -0 |
| `docs/04-duplicate-detection.md` | modified | +8 / -6 |

## Acceptance criteria

- [x] `ac-1` (met): Khi xếp hạng bản giữ, file nằm trong thư mục đã phân loại (ví dụ Selfhelp, Kien thuc) được ưu tiên hơn file nằm trực tiếp trong thư mục chưa phân loại (Other, Downloads, Inbox, Chưa phân loại...), và lý do giữ nêu đúng tiêu chí thư mục đã phân loại.
- [x] `ac-2` (met): File có tên chứa thông tin hữu ích (dấu hiệu bản scan như (scan), tác giả sau ' - ', năm) được ưu tiên hơn tên ít thông tin hơn; tên có hậu tố sao chép (1), - Copy, Copy of bị xếp sau tên sạch; lý do giữ nêu đúng tiêu chí tên file.
- [x] `ac-3` (met): Thứ tự ưu tiên cũ (preferred folder cấu hình, format, metadata, dung lượng cùng định dạng, ngày, đường dẫn ngắn/chữ cái) vẫn giữ nguyên khi các tiêu chí mới bằng nhau; toàn bộ test Rust, test UI và kiểm tra tài liệu pass.

## Required checks

- [x] `check-2` (full): Toan bo test Rust workspace — pass (2026-12-20 10:36:59 +07:00)
- [x] `check-3` (focused): Kiểm tra tài liệu sau cập nhật quy tắc — pass (2026-12-20 10:35:51 +07:00)
- [x] `check-1` (focused): Test don vi quy tac chon ban giu (keep) — pass (2026-12-20 10:35:44 +07:00)

## Decisions

- **d-auto-category** — Tự nhận diện thư mục chưa phân loại theo tên thư mục cha (Other, Downloads, Inbox, Chưa phân loại...); file ở thư mục khác được coi là đã phân loại, không cần thêm cấu hình
  - _Why:_ Giữ tương thích settings/DTO hiện có và xử lý ngay ví dụ Other/Selfhelp trong ảnh
- **d-name-info** — Tính điểm tên file từ dấu hiệu scan, tác giả sau ' - ', năm; trừ điểm hậu tố sao chép; đặt sau preferred folder/format và trước metadata/dung lượng/ngày
  - _Why:_ Phản ánh yêu cầu ưu tiên tên đầy đủ mà vẫn giữ các quy tắc cũ khi tên tương đương

## Residual risks

- **r-heuristic-name** (low) — Nhận diện tên file và thư mục chưa phân loại là heuristic theo tên; tên sách có chứa ' - ' hoặc 'scan' hợp lệ có thể được cộng điểm

## Evidence

- `check-1` — pass (2026-12-20 10:35:44 +07:00): cargo test -p bo_core --test keep — exit 0
- `check-3` — pass (2026-12-20 10:35:51 +07:00): python tools/check_docs.py — exit 0
- `check-2` — pass (2026-12-20 10:36:59 +07:00): cargo test — exit 0
