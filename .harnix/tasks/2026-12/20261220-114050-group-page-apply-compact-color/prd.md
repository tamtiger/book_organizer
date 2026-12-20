# PRD: Phân trang và áp dụng từng trang nhóm trùng, danh sách gọn nhiều màu

## 1. Context & Problem Statement
Màn Nhóm trùng hiện tải dần 25 nhóm bằng nút "Hiện thêm nhóm" và chỉ áp dụng được toàn bộ lựa chọn qua màn Kế hoạch. Người dùng muốn duyệt theo từng trang và xóa ngay các bản đã duyệt ở trang đó ("duyệt tới đâu xóa tới đó"), đồng thời danh sách cần gọn và có màu hơn để dễ quét.

## 2. Scope & Boundaries
- **In-Scope**:
  - Phân trang thật 25 nhóm/trang với Trang trước/Trang sau, nhãn Trang x/y, giữ tìm kiếm/lọc theo tên file hoặc đường dẫn, tổng số nhóm/bản/dung lượng thu hồi và phạm vi hiển thị.
  - Nút "Áp dụng trang này (N file)" chỉ lấy các bản đã tick trong các nhóm thuộc trang hiện tại, gọi `api.preview` rồi hiển thị modal xác nhận; khi xác nhận gọi `api.apply`; thành công trọn vẹn thì báo kết quả, bỏ các nhóm đã xử lý khỏi danh sách/lựa chọn cục bộ để duyệt trang tiếp; nếu có bị chặn/lỗi/bỏ qua thì giữ danh sách và báo cần quét lại.
  - Modal xác nhận hiển thị số file sẽ xóa, số bị chặn và dung lượng thu hồi; có Hủy/Áp dụng trang; khi đang chạy khóa nút; không bỏ qua bước xem trước.
  - Danh sách gọn hơn (padding/gap/chiều cao dòng nhỏ hơn, chữ đường dẫn gọn hơn) và có màu hơn bằng token hiện có: viền trái nhóm theo chu kỳ màu, chip header cho số bản/dung lượng/thu hồi, badge màu theo trạng thái (giữ/đề xuất giữ/lý do).
- **Out-of-Scope (Non-Goals)**:
  - Không sửa backend/DTO/selection; không tự động quét lại sau khi áp dụng.
  - Không thêm thư viện UI mới; không đổi hành vi Thùng rác/hoàn tác.

## 3. Anchored Acceptance Criteria
- **ac-1**: Màn Nhóm trùng phân trang thật 25 nhóm/trang với nút Trang trước/Trang sau và nhãn Trang x/y; tìm kiếm/lọc theo tên file hoặc đường dẫn vẫn hoạt động và hiển thị rõ tổng số nhóm, số bản, tổng dung lượng thu hồi cùng phạm vi đang xem.
- **ac-2**: Có nút Áp dụng trang này (N file) chỉ áp dụng các bản đã chọn trong các nhóm thuộc trang hiện tại, đi qua xem trước (preview) và modal xác nhận rồi mới gọi apply; sau khi thành công nhóm đã xử lý được bỏ khỏi danh sách và lựa chọn, có thể duyệt trang tiếp; nếu kết quả không trọn vẹn thì cảnh báo cần quét lại; không đụng tới nhóm ở trang khác.
- **ac-3**: Danh sách nhóm gọn hơn và có màu hơn (padding/gap nhỏ hơn, nhóm có điểm nhấn màu ở viền/header chip, badge màu theo trạng thái) nhưng vẫn đủ thông tin, không tràn ngang ở 1280x800 và 900x600 cả hai theme, giữ trợ năng; toàn bộ test UI/Rust, build và ảnh chụp kiểm chứng đều pass.

## 4. Architectural & Safety Constraints
- Dùng đúng API hiện có `preview`/`apply`; không tự gọi `apply` nếu chưa có preview thành công và xác nhận của người dùng.
- Chỉ gửi lên `preview`/`apply` các `SelectionDto` của nhóm thuộc trang hiện tại có bản được tick; không gửi nhóm trang khác.
- Không xóa/sửa file trực tiếp từ UI; backend vẫn chuyển vào Thùng rác và ghi journal như cũ.
- Sau khi áp dụng trọn vẹn, cập nhật danh sách cục bộ trong `App` (bỏ nhóm đã xử lý, bỏ selection tương ứng) và tăng `dataVersion`/`planVersion`; nếu không trọn vẹn thì đặt `needsRescan` như hành vi cũ.
- Không dùng màu literal trong CSS/TSX ngoài token ở khối theme; giữ test theme/contrast pass.
- Giữ accessible name của checkbox, nút Giữ bản này, Xuất CSV, Xem kế hoạch và text đường dẫn ngắn.

## 5. Assumptions & Risks
- Giả định backend `groups()` không tự cập nhật sau `apply` cho tới lần quét sau (đã kiểm tra executor không xóa dòng `files`), nên UI cần bỏ nhóm cục bộ sau khi áp dụng thành công. Rủi ro: danh sách cục bộ có thể lệch DB nếu người dùng đổi cài đặt/quét lại; khi đó `loadGroups` sẽ đồng bộ lại.
- Rủi ro an toàn: áp dụng trang chỉ dùng đúng selection của trang, có preview + modal xác nhận, mặc định focus Hủy.
