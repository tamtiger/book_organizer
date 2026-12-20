# PRD: Tối ưu hiển thị danh sách nhóm trùng

## 1. Context & Problem Statement
Với kho lớn (hàng trăm file trùng), màn Nhóm trùng render toàn bộ nhóm và đường dẫn dài, lặp ghi chú dài trên từng dòng, khiến danh sách rất dài và khó quét. Cần tối ưu cách hiển thị thuần UI mà không đổi logic chọn giữ/bỏ hay DTO.

## 2. Scope & Boundaries
- **In-Scope**:
  - Ô tìm kiếm/lọc nhanh theo tên file hoặc đường dẫn (không phân biệt hoa thường); hiển thị số nhóm khớp và nút xóa lọc; trạng thái không có kết quả.
  - Phân trang/tải theo lô: mặc định hiển thị tối đa 25 nhóm, nút "Hiện thêm nhóm" để tăng dần; giữ selection/checked theo id cho cả nhóm ngoài trang.
  - Tổng quan đầu danh sách: tổng số nhóm, tổng số bản, tổng dung lượng thu hồi; thanh hành động vẫn hiển thị đúng tổng đã chọn.
  - Mỗi nhóm có nút Thu gọn/Mở rộng (`aria-expanded`); ghi chú "Phải giữ lại ít nhất một bản..." chỉ hiển thị một lần cho nhóm thay vì lặp trên từng dòng.
  - Đường dẫn dài được rút gọn phần đầu (giữ tên file + thư mục cha gần nhất) kèm `title` đầy đủ; đường dẫn ngắn giữ nguyên để không đổi text hiện có.
- **Out-of-Scope (Non-Goals)**:
  - Không đổi API/DTO, không đổi `selection.ts` hay logic `canMark`/plan.
  - Không thêm virtualization/thư viện ngoài.

## 3. Anchored Acceptance Criteria
- **ac-1**: Danh sách nhóm trùng được phân trang hoặc tải theo lô (không render toàn bộ vô hạn với kho lớn), có tìm kiếm/lọc nhanh theo tên file hoặc đường dẫn và hiển thị rõ tổng số nhóm, số bản, tổng dung lượng thu hồi cùng trạng thái lọc hiện tại.
- **ac-2**: Mỗi nhóm gọn hơn: đường dẫn dài được rút gọn vừa khung kèm title/tooltip hoặc cách xem đầy đủ, nhóm có thể thu gọn/mở rộng, không lặp lại ghi chú dài trên mọi dòng; thao tác chọn bỏ, Giữ bản này, Giữ bản/Xem kế hoạch vẫn hoạt động đúng cho mọi nhóm kể cả nhóm ở trang sau hoặc sau khi lọc.
- **ac-3**: Không thay đổi API/DTO hay logic chọn bản giữ; toàn bộ test giao diện và Rust, build TypeScript/Vite và bộ ảnh chụp 1280x800/900x600 cả hai theme đều pass, không tràn ngang và giữ trợ năng (aria, label, bàn phím).

## 4. Architectural & Safety Constraints
- Chỉ sửa UI (`GroupsScreen.tsx`, `strings.ts`, `styles.css`, test UI); không sửa backend/DTO/selection.
- Selection vẫn tính trên toàn bộ `groups` (không phụ thuộc danh sách đang lọc/hiển thị); nút Xem kế hoạch vẫn dùng selection đầy đủ.
- Giữ nguyên mọi accessible name/test đang có của checkbox `Bỏ bản này`, nút `Giữ bản này`, `Xuất nhóm trùng CSV`, `Xem kế hoạch` và text đường dẫn ngắn.
- Ảnh chụp kiểm chứng lưu trong `.harnix/tmp/ui-check/`; không commit ảnh.
