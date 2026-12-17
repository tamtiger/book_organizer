# PRD: Sửa sự kiện quét và lựa chọn giao diện

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Review epic v1 để lại: khe hở giữa lúc xả cờ busy và phát `scan-finished` cho phép lần quét mới chen vào, làm `scan-progress` mới đến trước `scan-finished` cũ (F3); `mergeSelection` giữ dấu chọn cũ cả khi người dùng chủ động quét lại hoặc đổi luật giữ file (F7); trạng thái lô `cancelled` mới của task `core-followups` chưa được giao diện dịch và cho hoàn tác.

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**: F3 ở `src-tauri/src/core.rs` (và `lib.rs` nếu cần); F7 và trạng thái `cancelled` ở `ui/src`, `ui/tests`.
- **Out-of-Scope (Non-Goals)**: đổi DTO hiện có, đổi hành vi core, R24, pCloud.

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1** F3 · **ac-2** F7 · **ac-3** nhãn và hoàn tác lô `cancelled`.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Test-first. Không làm lại lỗi M3: apply ngay sau `Finished` không được bị từ chối `scan_running`. Không đổi chữ ký lệnh Tauri/DTO hiện có.
- Chuỗi hiển thị tiếng Việt trong `ui/src/strings.ts` (có test quét chuỗi cứng).

## 5. Assumptions & Premortem
- F3, F7: validated bằng review độc lập (đọc `core.rs`, `App.tsx`, `selection.ts`); `cancelled`: validated từ báo cáo task `core-followups`.
- Premortem: giữ khóa `running` qua lúc phát sự kiện gây deadlock khi callback gọi lại Core (ví dụ apply), hoặc UI không biết lần quét do ai khởi động. Check bắt: test thứ tự sự kiện có callback gọi apply, test UI cho quét thủ công và quét watcher; `chk-tauri`, `chk-ui`.
