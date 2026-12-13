# PRD: Giao diện Tauri

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Lõi Rust (quét, hash, nhóm trùng, planner, executor, Thùng rác, hoàn tác) đã xong nhưng chưa dùng được vì chưa có giao diện. Task này dựng vỏ Tauri v2 và giao diện React/TypeScript cho luồng chính của v0.1: chọn thư mục, quét, duyệt nhóm trùng, xem kế hoạch, áp dụng, hoàn tác (docs/06-ux-flow.md).

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**: `bo_core::service` + DTO, `src-tauri` (`bo_app`), `ui/`, smoke test khởi chạy, test cho từng phần.
- **Out-of-Scope (Non-Goals)**: màn Chủ đề, phân loại, đổi tên hàng loạt, Cài đặt, nghi trùng, tạm dừng trong UI, cảnh báo cloud/Calibre, đóng gói, i18n, chủ đề tối.

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
ac-1 đến ac-7: xem `task.json` và bảng Verification Matrix trong `plan.md` (cùng nội dung, không lặp lại để tránh lệch).

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Logic nghiệp vụ ở `bo_core::service`; Tauri chỉ là lớp mỏng; UI không tự quyết quy tắc an toàn (phía Rust vẫn kiểm lại: planner, executor).
- Không nút xóa nào trước Kế hoạch; xác nhận nêu số cụ thể; chỉ Thùng rác.
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/, và không để lọt rò rỉ bảo mật.

## 5. Assumptions
| Giả định | Trạng thái | Tác động nếu sai |
|---|---|---|
| WebView2 runtime có trên máy | validated (158.x) | App không mở cửa sổ; smoke fail rõ ràng |
| Tauri v2 build được bằng MSVC trên máy này | assumed | Phải đổi cấu hình hoặc phiên bản |
| Đủ chỗ đĩa cho build Tauri debug (vài GB trên D:) | assumed (D: còn ~7 GB) | Dọn target của spike hoặc đổi CARGO_TARGET_DIR |
| Truy cập npm registry được | assumed | Không cài được UI; dừng và báo |
| Smoke test mở được cửa sổ trong session hiện tại | assumed | ac-7 chỉ chứng minh được bằng chạy tay |
