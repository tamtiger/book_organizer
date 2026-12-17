# PRD: Refactor cấu trúc và cập nhật tài liệu

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Review v1: `mover.rs` (972 dòng), `service_classify.rs` (717), `service.rs` (699) quá lớn; mọi module đều `pub`; ánh xạ DTO lặp; spike S1 trùng code `metadata.rs`; README còn ghi "giai đoạn tài liệu (chưa có code)" và thiếu tài liệu 11; docs lệch code sau các member trước (migration V9, `batch_cancel`, cache embed, `WriteBatch`, `BO_DATA_DIR`).

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**: refactor không đổi hành vi trong `crates/core/src`; lưu trữ spike S1; viết lại `README.md`; đối chiếu và sửa `docs/01..11`; script kiểm liên kết tài liệu.
- **Out-of-Scope (Non-Goals)**: đổi hành vi, thêm tính năng, đổi DTO/lệnh Tauri, sửa `UPDATE ... WHERE (IDENT)` O(n²) của hasher (task riêng sau epic), thêm ảnh chụp màn hình.

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1** tách module · **ac-2** thu hẹp pub, gộp DTO lặp · **ac-3** lưu trữ spike S1 · **ac-4** README · **ac-5** docs/01..11 và script kiểm liên kết.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Refactor thuần: không sửa hành vi; test hiện có là bằng chứng (chỉ đổi đường dẫn import khi cần). Mỗi bước tách module chạy lại test.
- Tài liệu viết tiếng Việt, giữ giọng văn hiện có; mọi lệnh ghi trong README phải đã chạy thử hoặc đối chiếu manifest.
- Không sửa tài liệu ngoài phạm vi, không tạo tài liệu mới ngoài README, tài liệu hiện có và script kiểm tra.

## 5. Assumptions & Premortem
- Kích thước tệp: validated (`wc -l`). Hành vi `pub(crate)` với test tích hợp: assumed (test tích hợp dùng API `pub`; module bị thu hẹp phải không được test hoặc src-tauri dùng).
- Premortem: thu hẹp `pub` làm vỡ test tích hợp hoặc src-tauri; tách module đổi thứ tự khởi tạo/hành vi. Check bắt: `cargo test` toàn workspace, clippy, fmt, `check_docs.py`.
