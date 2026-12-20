# Bỏ qua file nằm trong thư mục dự án khi quét

- **ID:** 20261220-104429-skip-project-folder-files
- **Mode:** full
- **Epic:** 20261220-104112-keep-rules-config-ui
- **Status:** completed/finishing
- **Created:** 2026-12-20 10:44:29 +07:00
- **Updated:** 2026-12-20 11:15:38 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 3/3 met or waived |
| Required checks | 100% | 5/5 passed |
| Residual risks | 1 | r-project-detection: medium |

## Goal

Tự nhận diện và bỏ qua các file nằm trong thư mục dự án lập trình (như MyProject, dual-read, MyRealEstateProject) và thư mục build/upload của dự án khi quét, để chúng không vào nhóm trùng hay ảnh hưởng việc chọn bản giữ.

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `crates/core/src/scanner.rs` | modified | +59 / -8 |
| `crates/core/src/service/dto.rs` | modified | +2 / -0 |
| `crates/core/src/service/mod.rs` | modified | +6 / -3 |
| `crates/core/src/settings.rs` | modified | +25 / -0 |
| `crates/core/tests/contract.rs` | modified | +5 / -2 |
| `crates/core/tests/scanner.rs` | modified | +51 / -0 |
| `crates/core/tests/service.rs` | modified | +6 / -0 |
| `docs/11-user-guide.md` | modified | +2 / -0 |
| `ui/src/mockApi.ts` | modified | +5 / -4 |
| `ui/src/screens/ScanSummary.tsx` | modified | +6 / -0 |
| `ui/src/screens/SettingsScreen.tsx` | modified | +24 / -0 |
| `ui/src/strings.ts` | modified | +6 / -0 |
| `ui/src/types.ts` | modified | +6 / -0 |
| `ui/tests/fakes.ts` | modified | +2 / -0 |
| `ui/tests/flow.test.tsx` | modified | +1 / -1 |
| `ui/tests/newbooks.test.tsx` | modified | +1 / -1 |
| `ui/tests/organize.test.tsx` | modified | +1 / -1 |
| `ui/tests/polish.test.tsx` | modified | +1 / -1 |
| `ui/tests/review-ui.test.tsx` | modified | +3 / -3 |
| `ui/tests/screens.test.tsx` | modified | +3 / -3 |
| `ui/tests/settings.test.tsx` | modified | +15 / -1 |
| `ui/tests/uifixes.test.tsx` | modified | +2 / -2 |

## Acceptance criteria

- [x] `ac-1` (met): Khi quét, toàn bộ file nằm trong thư mục dự án lập trình bị bỏ qua (không đưa vào chỉ mục, nhóm trùng hay gợi ý): nhận diện thư mục dự án qua dấu hiệu như .git, .sln/.csproj, package.json, Cargo.toml, pyproject.toml và bỏ qua các thư mục build/artifact/upload đi kèm (node_modules, target, bin, obj, debug, release, artifacts, dist, build, .vs, uploads...); các ví dụ trong ảnh như MyRealEstateProject/artifacts/bin/.../EmptyFiles/document/empty.pdf và dual-read/be/uploads/...epub không xuất hiện, còn sách ngoài dự án như Other\Y Học, Sức Khỏe\... vẫn được quét bình thường.
- [x] `ac-2` (met): Có cấu hình trong Cài đặt để bật/tắt tự nhận diện thư mục dự án và/hoặc thêm danh sách thư mục dự án cần bỏ qua; lưu/đọc qua API, validate và tương thích settings cũ; thống kê quét báo rõ số thư mục/file đã bỏ qua và không xóa hay sửa file trên đĩa.
- [x] `ac-3` (met): Hợp đồng DTO Rust và TypeScript khớp; giao diện Cài đặt giải thích rõ tùy chọn bỏ qua thư mục dự án; test Rust, test giao diện, build và kiểm tra tài liệu đều pass.

## Required checks

- [x] `check-suite` (full): Toàn bộ test Rust workspace — pass (2026-12-20 11:15:21 +07:00)
- [x] `check-scan` (focused): Test nhận diện thư mục dự án, bỏ qua file và settings liên quan — pass (2026-12-20 11:13:50 +07:00)
- [x] `check-settings-ui` (focused): Test giao dien Cai dat va hop dong DTO — pass (2026-12-20 11:14:03 +07:00)
- [x] `check-ui-build` (focused): Build TypeScript va Vite — pass (2026-12-20 11:14:10 +07:00)
- [x] `check-docs` (focused): Kiểm tra tài liệu sau khi mô tả quy tắc bỏ qua thư mục dự án — pass (2026-12-20 11:14:13 +07:00)

## Decisions

- **d-auto-detect-project** — Tự nhận diện thư mục dự án theo dấu hiệu file dự án (.git, .sln/.csproj, package.json, Cargo.toml, pyproject.toml...) và bỏ qua cả cây con; bổ sung danh sách thư mục/loại trừ thủ công trong Cài đặt
  - _Why:_ Các ví dụ trong ảnh đều nằm dưới dự án (artifacts/bin/debug, uploads); tự nhận diện giúp không phải thêm từng đường dẫn, cấu hình vẫn cho phép ngoại lệ

## Residual risks

- **r-project-detection** (medium) — Thư mục sách có tên giống dự án hoặc chứa file dự án có thể bị bỏ qua nhầm; cần quy tắc ưu tiên và tùy chọn tắt tự nhận diện

## Evidence

- `check-scan` — pass (2026-12-20 11:13:50 +07:00): cargo test -p bo_core --test scanner --test scan_hardening --test service — exit 0
- `check-settings-ui` — pass (2026-12-20 11:14:03 +07:00): npm test -- settings contract — exit 0
- `check-ui-build` — pass (2026-12-20 11:14:10 +07:00): npm build — exit 0
- `check-docs` — pass (2026-12-20 11:14:13 +07:00): python tools/check_docs.py — exit 0
- `check-suite` — pass (2026-12-20 11:15:21 +07:00): cargo test — exit 0
