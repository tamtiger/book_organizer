# PRD: Lõi Rust: kho SQLite, scanner và hasher theo phễu

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Book Organizer cần một lõi Rust đáng tin để liệt kê file trong kho sách vài trăm GB trên nhiều ổ và tính hash theo phễu, để các bước sau (nhóm trùng, xóa an toàn) chỉ dựa trên dữ kiện đúng. Spike S1 và S3 đã xác nhận Rust/Tauri khả thi, file ID NTFS dùng được trên ổ external và đọc song song làm chậm HDD. Task này dựng nền: kho SQLite có migration, scanner và hasher chỉ đọc, cache theo file ID, điều khiển quét và một CLI để kiểm chứng bằng fixture.

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**:
  - Package `bo_core` (`crates/core`) với `store`, `scanner`, `hasher`, `ScanControl`, và bin `bo-cli scan`.
  - Kiểm thử tích hợp và e2e dùng `tools/fixtures/generate.py`.
- **Out-of-Scope (Non-Goals)**:
  - Nhóm trùng, planner, journal, Thùng rác, hoàn tác.
  - Giao diện Tauri, đọc metadata sách, phân loại, so khớp tên.
  - Hash nhiều luồng thật sự, volume GUID, phát hiện ổ ngoại tuyến đầy đủ.

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
ac-1 đến ac-8: xem `task.json` và bảng Verification Matrix trong `plan.md` (cùng nội dung, không lặp lại ở đây để tránh lệch).

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Chỉ đọc đối với thư mục được quét; chỉ ghi vào file DB. Test kiểm tra cây thư mục không đổi sau khi quét.
- Không mở nội dung file `cloud_only`; lỗi một file không dừng cả lần quét.
- DB có phiên bản schema và từ chối DB mới hơn thay vì sửa nó (NFR-6).
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/, và không để lọt rò rỉ bảo mật.

## 5. Assumptions
| Giả định | Trạng thái | Tác động nếu sai |
|---|---|---|
| `GetFileInformationByHandle` cho file index ổn định trên NTFS và ổ external NTFS | validated (S3: `stable = true` trên ổ E:) | Cache theo file ID sai; dự phòng theo đường dẫn |
| Mở file bằng share mode mặc định (đọc/ghi/xóa) không chặn ứng dụng khác | assumed | Có thể gây lỗi cho app khác; kiểm bằng test file đang mở |
| File bị khóa độc quyền trả `ERROR_SHARING_VIOLATION` khi mở để đọc | validated (test `hold_exclusive` ở task fixture: `PermissionError`) | Lý do `locked` sai |
| rusqlite bundled build được bằng MSVC trên máy này | assumed | Phải đổi sang SQLite hệ thống hoặc crate khác |
| Phễu hash đầu+cuối 64 KB loại được phần lớn file khác nhau | assumed (thiết kế tài liệu 04) | Chỉ ảnh hưởng hiệu năng, không ảnh hưởng đúng đắn |
