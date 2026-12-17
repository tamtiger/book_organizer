# PRD: Sửa runtime Tauri và tiến trình quét

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Review v1 tìm thấy lỗi ở lớp `src-tauri`: sự kiện kết thúc quét phát trước khi cờ busy xóa (M3), thread quét panic không phát sự kiện kết thúc, `scan_start` chạy I/O trên luồng lệnh (m3), lô apply/move/rename/undo không hủy được (m4), tiến trình quét phát mỗi file một sự kiện (m5), và code lặp.

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**: M3, m3, m4, m5 và gộp code lặp trong `src-tauri/src` (cùng thay đổi nhỏ ở `crates/core/src/service.rs` nếu cần cho m5).
- **Out-of-Scope (Non-Goals)**: giao diện (nút hủy lô trong UI thuộc member `ui-fixes`), hiệu năng DB, refactor module lớn.

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: M3, sự kiện kết thúc phát sau khi busy xóa; panic vẫn phát scan-failed.
- **ac-2**: m3 không chặn luồng lệnh; m4 hủy được lô.
- **ac-3**: m5 throttle tiến trình, luôn có sự kiện cuối.
- **ac-4**: gộp code lặp, không đổi hành vi.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Test-first. Không đổi tên/ chữ ký lệnh Tauri hiện có hoặc DTO; lệnh mới chỉ được thêm, tương thích ngược.
- Lô bị hủy phải để DB và nhật ký nhất quán (op đã chạy vẫn có thể undo).
- Tuân thủ AGENTS.md và `.harnix/spec/guides/`.

## 5. Assumptions & Premortem
- M3: validated (đọc `core.rs:123-133`). m3, m4, m5: assumed từ review (chưa chạy).
- Premortem: throttle làm UI mất sự kiện cuối hoặc hủy lô làm nhật ký lệch. Check bắt: `chk-tauri` (test sự kiện cuối, test hủy giữa lô) và `check-suite`.
