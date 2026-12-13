# Implementation Plan: Tài liệu người dùng và cập nhật lộ trình

## Execution Slices

### Slice 1: Implementation & Verification
- [x] [check-1] Tài liệu hướng dẫn và lộ trình tồn tại, có các mục chính (ac-1..ac-3) (Lệnh: `grep -c "## " docs/11-user-guide.md docs/07-roadmap.md`)
- [x] [check-2] Toàn bộ test giao diện (ac-4) (Lệnh: `npm test`)
- [x] [check-3] Toàn bộ test workspace (ac-4) (Lệnh: `cargo test`)

## Patterns to Mirror
- `docs/06-ux-flow.md`: văn phong tài liệu.

## NOT Building
- Không ảnh chụp màn hình; không dịch sang ngôn ngữ khác.

## Guardrails & Invariants
- Duy trì tính tương thích ngược 100% (Backward Compatibility).
- Tuân thủ các quy ước kiến trúc và giới hạn của dự án (AGENTS.md, .harnix/spec/guides/).

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2, ac-3 | check-1 | `grep -c "## " docs/11-user-guide.md docs/07-roadmap.md` | focused |
| ac-4 | check-2 | `npm test` | focused |
| ac-4 | check-3 | `cargo test` | full |

## Premortem
- Rủi ro lớn nhất: logic sai ở biên không có test; mỗi tiêu chí có test tập trung riêng và có bộ test suite chạy lại toàn bộ.
