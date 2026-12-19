# PRD: Cứng hóa quét: lọc đuôi file, gộp thư mục gốc chồng nhau, thư mục offline, tốc độ quét

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Sửa L10, L2, L1, L9, B5 trong lõi quét theo spec.md của epic: lọc đuôi file, gộp thư mục gốc chồng nhau, quét nhanh khi nhiều file cùng dung lượng, thư mục gốc offline không chặn cả lần quét, file lỗi quét xem được.

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**:
  - Cứng hóa quét: lọc đuôi file, gộp thư mục gốc chồng nhau, thư mục offline, tốc độ quét
- **Out-of-Scope (Non-Goals)**:
  - (Chưa có non-goals bổ sung)

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: Cài đặt có `scanExtensions` (mặc định pdf, epub, mobi, azw3, djvu, chm; txt và docx chỉ khi người dùng bật). Quét chỉ lập chỉ mục file có đuôi trong danh sách: `.jpg`, `.exe`, `.opf` trùng nhau không tạo nhóm trùng. `validate` từ chối danh sách rỗng hoặc đuôi không hợp lệ; dữ liệu cài đặt cũ không có trường này vẫn nạp được với mặc định.
- **ac-2**: Quét lại với bộ lọc hẹp hơn xóa các dòng DB nằm ngoài bộ lọc (không đụng file trên đĩa); dòng còn trong bộ lọc giữ nguyên hash, metadata và gán chủ đề.
- **ac-3**: Thư mục gốc được chuẩn hóa (đường dẫn tuyệt đối, bỏ dấu `\` cuối, không phân biệt hoa thường) và gốc nằm trong gốc khác được gộp trước khi quét; mỗi file vật lý đúng một dòng; DB cũ có gốc chồng nhau được gộp sau một lần quét hoàn tất; dung lượng thu hồi ở xem trước không bị đếm gấp.
- **ac-4**: Truy vấn CARRY_OVER dùng chỉ mục `files_identity`: `EXPLAIN QUERY PLAN` không còn quét theo `files_size`; quét lần đầu 6.000 file cùng dung lượng không chậm hơn 3 lần so với 6.000 file khác dung lượng; kết quả quét không đổi (cùng số dòng, hash carry-over vẫn đúng khi đổi tên).
- **ac-5**: Thư mục gốc offline không làm cả lần quét bị từ chối: các gốc còn lại được quét, `ScanResultDto` có `offlineRoots`, `roots.online` được ghi 0 rồi 1 khi trở lại, dòng của gốc offline không bị dọn; xem trước và áp dụng file thuộc gốc offline báo `blocked` với lý do `root_offline`; mọi gốc đều offline thì vẫn trả `root_not_found`.
- **ac-6**: `Service::scan_errors` trả danh sách file lỗi khi quét (đường dẫn, lý do locked, access_denied, unreadable); lệnh Tauri `scan_errors`, `types.ts`, `api.ts`, `mockApi.ts` đồng bộ và test hợp đồng xanh.
- **ac-7**: Không hồi quy: test Rust toàn workspace, clippy, rustfmt, kiểm tra tài liệu và test giao diện đều sạch.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Bảo đảm ranh giới kiến trúc và tính toàn vẹn của mã nguồn.
- Giữ vững các invariant hiện tại, tuân thủ TDD và phòng ngừa hồi quy (regression).
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/ của dự án, và không để lọt rò rỉ bảo mật.

## Giả định
- Đuôi mặc định theo docs/09-formats-and-test-data.md; quét lại sẽ dọn dòng DB cũ ngoài bộ lọc (cho phép, file trên đĩa không đổi).
- Worktree sạch trước khi bắt đầu; không có thay đổi của người dùng cần giữ ngoài các đường dẫn của task.
