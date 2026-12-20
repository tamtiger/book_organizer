# PRD: Hiển thị lý do và điểm ưu tiên từng bản trong nhóm trùng

## 1. Context & Problem Statement
Màn Nhóm trùng hiện chỉ hiển thị lý do chung ở đầu nhóm ("giữ bản có tên file đầy đủ thông tin hơn") và badge Giữ/Bỏ. Người dùng chưa thấy vì sao từng bản cụ thể được đánh giá cao hay thấp. Cần backend trả giải thích từng bản và UI hiển thị badge/lý do ngắn, có tooltip/trợ năng, hoạt động ổn ở cả hai theme và 900x600.

## 2. Scope & Boundaries
- **In-Scope**:
  - Thêm hàm giải thích trong `crates/core/src/keep.rs`: với mỗi contender trả `rank`, danh sách yếu tố ưu tiên (thư mục ưu tiên, thư mục đã phân loại, định dạng, tên file, metadata, dung lượng, ngày, đường dẫn) và tóm tắt ngắn vì sao được giữ hoặc kém bản giữ.
  - Thêm `KeepDetailDto` vào `service/dto.rs` và trường `keepDetails` trên `GroupDto`; `service/map.rs` tính từ `Group.members` + `KeepRules` hiện tại.
  - Cập nhật `ui/src/types.ts`, mock API, fixture test và `GroupsScreen.tsx` để hiển thị badge ngắn cho từng bản kèm `title` đầy đủ.
- **Out-of-Scope (Non-Goals)**:
  - Không đổi quy tắc xếp hạng hay lựa chọn mặc định; không đổi màn Nghi trùng, Kế hoạch, Lịch sử.
  - Không đổi API lưu trữ, không thêm dependency UI.

## 3. Anchored Acceptance Criteria
- **ac-1**: Backend trả về cho từng bản trong nhóm trùng thông tin giải thích/điểm ưu tiên theo các tiêu chí chọn bản giữ (thư mục ưu tiên, thư mục đã phân loại, định dạng, tên file, metadata, dung lượng, ngày, đường dẫn); hợp đồng DTO Rust và TypeScript khớp và tương thích ngược.
- **ac-2**: Màn Nhóm trùng hiển thị badge/lý do ngắn cho từng bản (ít nhất phân biệt bản được giữ và các bản còn lại) đúng dữ liệu backend, có tooltip/aria giải thích đầy đủ, ổn ở cả theme sáng/tối và kích thước 900x600 không tràn ngang.
- **ac-3**: Toàn bộ test Rust, test giao diện, build TypeScript/Vite và bộ ảnh chụp kiểm chứng các màn hình chính ở 1280x800 và 900x600, cả hai theme đều pass.

## 4. Architectural & Safety Constraints
- `KeepDetailDto` là dữ liệu dẫn xuất, không lưu DB; tính lại mỗi lần theo `KeepRules` hiện tại để luôn khớp cài đặt.
- Không để lộ đường dẫn/secret trong thông báo lỗi; summary tiếng Việt ngắn, không chứa đường dẫn đầy đủ.
- Giữ tương thích hợp đồng: cập nhật test `contract.rs` và `contract.test.ts`; mọi fixture `GroupDto` phải có `keepDetails`.
- Ảnh chụp kiểm chứng lưu trong `.harnix/tmp/ui-check/`; không commit ảnh.
