# Implementation Plan: Dark theme mặc định với công tắc Tối, Sáng, Theo hệ thống

## Execution Slices

### Slice 1: Implementation & Verification
- [x] [check-1] Test dark theme (ac-1..ac-4) (Lệnh: `npm run test -- theme`)
- [x] [check-2] Build TypeScript và vite (ac-5) (Lệnh: `npm run build`)
- [x] [check-3] Toàn bộ test giao diện (ac-5) (Lệnh: `npm run test`)

## Patterns to Mirror
- Mirror: `SettingsScreen.tsx` (nhóm cài đặt và `role=status`), `boot.tsx`, kiểu test settings trong `ui/tests/settings.test.tsx`, mock matchMedia theo mẫu thông thường của vitest/jsdom.

## NOT Building
- Không đổi core Rust, không đổi bố cục, không thêm màu theo màn hình ngoài token.

## Guardrails & Invariants
- Duy trì tính tương thích ngược 100% (Backward Compatibility).
- Tuân thủ các quy ước kiến trúc và giới hạn của dự án (AGENTS.md, .harnix/spec/guides/).

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2, ac-3, ac-4 | check-1 | `npm run test -- theme` | focused |
| ac-5 | check-2 | `npm run build` | focused |
| ac-5 | check-3 | `npm run test` | full |

## Premortem
- Rủi ro lớn nhất: logic sai ở biên không có test; mỗi tiêu chí có test tập trung riêng và có bộ test suite chạy lại toàn bộ.
