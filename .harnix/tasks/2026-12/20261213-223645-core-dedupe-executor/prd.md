# PRD: Lõi Rust: nhóm trùng, planner, journal, Thùng rác và hoàn tác

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Sau khi quét và hash (task `core-scan-hash`), người dùng cần xem các nhóm file trùng chắc chắn, chọn bản giữ lại và xóa phần còn lại một cách an toàn: vào Thùng rác của Windows, có nhật ký ghi trước để sống sót khi sự cố, và hoàn tác được. Quyết định thiết kế: xóa = Thùng rác Windows (không phải thư mục cách ly của app), xem trước rồi bấm Apply mới thực thi (FR-12b, FR-15).

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**: schema v2, `dedupe`, `planner`, `executor` (+ `recover`), `recycle` (`WinRecycler`, `undo`, `volume_caps`), test và e2e trên fixture.
- **Out-of-Scope (Non-Goals)**: giao diện, so khớp cùng-sách, metadata, phân loại, đổi tên/di chuyển file, CLI xóa/hoàn tác, thử trên ổ E: và thư mục pCloud.

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
ac-1 đến ac-9: xem `task.json` và bảng Verification Matrix trong `plan.md` (cùng nội dung, không lặp lại để tránh lệch).

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Không xóa vĩnh viễn; mọi xóa qua `Recycler` và được xác minh sau khi xóa.
- Planner thuần; executor ghi nhật ký trước khi hành động; recover lặp lại được.
- Test chỉ ghi vào thư mục tạm; Thùng rác thật chỉ dùng với file tạm do test tự tạo.
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/, và không để lọt rò rỉ bảo mật.

## 5. Assumptions
| Giả định | Trạng thái | Tác động nếu sai |
|---|---|---|
| IFileOperation + FOFX_RECYCLEONDELETE đưa file vào Thùng rác của ổ chứa file | assumed (xác minh bằng ac-8 trên ổ C:) | Phải đổi sang SHFileOperation + FOF_ALLOWUNDO |
| Mục `$I` của Thùng rác có phiên bản 2 (Windows 10+) với đường dẫn gốc UTF-16 | assumed (xác minh bằng ac-8) | Parser `$I` phải hỗ trợ thêm phiên bản 1 |
| Đổi tên `$R` về đường dẫn gốc là cách khôi phục hợp lệ trên cùng ổ | assumed | Phải dùng Shell COM `IShellItem` restore |
| Máy dev có Thùng rác bật ở ổ C: | assumed | Test ac-8/ac-9 sẽ báo lỗi rõ thay vì pass giả |
| Ổ ngoài E: có hành vi Thùng rác như S3 đã đo (bật, ≈188 GB) | validated bằng đọc (S3), chưa thử xóa thật | Rủi ro r-bin-permanent-delete, được xác minh sau xóa |
