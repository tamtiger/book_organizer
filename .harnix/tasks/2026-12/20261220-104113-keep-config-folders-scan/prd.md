# PRD: Cấu hình thư mục chưa phân loại và ưu tiên bản scan

## 1. Context & Problem Statement
Quy tắc chọn bản giữ hiện dùng danh sách thư mục chưa phân loại cố định trong `crates/core/src/keep.rs` và luôn cộng điểm cho tên có dấu hiệu `scan`. Người dùng cần tự điều chỉnh danh sách thư mục chưa phân loại (ví dụ thêm `Selfhelp`, bỏ `Other`) và chọn ưu tiên bản có dấu hiệu scan hay bản gốc không scan ngay trong Cài đặt, không cần sửa code.

## 2. Scope & Boundaries
- **In-Scope**:
  - Thêm hai trường cài đặt mới: `uncategorizedFolders` (danh sách tên thư mục chưa phân loại) và `preferScanNames` (bool, mặc định `true`).
  - Backend `KeepRules` dùng danh sách thư mục và chiều ưu tiên scan từ Settings khi xếp hạng bản giữ và khi tạo lý do giữ.
  - Validate, chuẩn hóa và lưu/đọc hai trường qua service; giữ tương thích dữ liệu Settings cũ bằng giá trị mặc định.
  - Cập nhật `SettingsDto` TypeScript, mock API, giao diện Cài đặt, chuỗi tiếng Việt và test liên quan.
- **Out-of-Scope (Non-Goals)**:
  - Không đổi thuật toán hash/nhóm trùng, API ngoài `SettingsDto`, hay backend Tauri ngoài việc truyền DTO hiện có.
  - Không thêm thư viện UI hoặc dependency mới.
  - Không đổi tự động nhận diện thư mục dự án hay ưu tiên theo tên thư mục (thuộc task khác trong epic).

## 3. Anchored Acceptance Criteria
- **ac-1**: Cài đặt có danh sách thư mục chưa phân loại do người dùng cấu hình (mặc định gồm Other, Downloads, Inbox, Chưa phân loại, Tải về...), lưu/đọc qua API và validate; khi xếp hạng bản giữ, file không nằm trong các thư mục này được ưu tiên hơn file nằm trực tiếp trong thư mục chưa phân loại.
- **ac-2**: Cài đặt có lựa chọn chiều ưu tiên tên file scan (mặc định ưu tiên bản có dấu hiệu scan như hiện tại, có thể chọn ưu tiên bản không scan); backend xếp hạng theo lựa chọn và lý do giữ phản ánh đúng chiều đã chọn.
- **ac-3**: Tương thích ngược: settings cũ chưa có trường mới vẫn load với mặc định; DTO Rust và TypeScript khớp hợp đồng; test Rust, test giao diện và build đều pass.

## 4. Architectural & Safety Constraints
- `Settings` vẫn là nguồn dữ liệu duy nhất; `KeepRules` là struct thuần không đọc DB/UI.
- Trường mới có `#[serde(default)]`/default tường minh để JSON cũ không có trường vẫn deserialize đúng.
- Giá trị mặc định phải giữ hành vi hiện tại của task trước: danh sách thư mục chưa phân loại như `GENERIC_FOLDERS`, `preferScanNames = true`.
- Validation trả lỗi tiếng Việt rõ ràng, không lưu giá trị sai; không làm rò rỉ đường dẫn hay dữ liệu người dùng.
- Cập nhật test hợp đồng Rust/TS, test Settings UI và bảo toàn toàn bộ test hiện có.
