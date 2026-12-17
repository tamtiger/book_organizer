# Implementation Plan: Sửa các lỗi còn lại trong core

## Execution Slices

### Slice 1: Implementation & Verification
- [ ] [check-suite] Toàn bộ test của dự án phải xanh (Lệnh: `cargo test`)

## Patterns to Mirror
- Liệt kê file mẫu trong repo mà các slice phải bám theo (đường dẫn và lý do chọn), hoặc ghi "không có".

## NOT Building
- Liệt kê việc cố ý không làm trong task này để chặn phình phạm vi, hoặc ghi "không có".

## Guardrails & Invariants
- Duy trì tính tương thích ngược 100% (Backward Compatibility).
- Tuân thủ các quy ước kiến trúc và giới hạn của dự án (AGENTS.md, .harnix/spec/guides/).

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1 | check-suite | `cargo test` | full |
