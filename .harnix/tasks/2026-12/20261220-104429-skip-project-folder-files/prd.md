# PRD: Bỏ qua file nằm trong thư mục dự án khi quét

## 1. Context & Problem Statement
Khi quét thư mục chứa cả kho sách và các dự án lập trình (ví dụ `MyProject\MyRealEstateProject\artifacts\bin\...\EmptyFiles\document\empty.pdf`, `MyProject\dual-read\be\uploads\...epub`), scanner hiện ghi nhận file build/upload của dự án vào chỉ mục, làm chúng xuất hiện trong nhóm trùng và ảnh hưởng thống kê/lựa chọn bản giữ. Cần tự nhận diện thư mục dự án để bỏ qua, có cấu hình bật/tắt và danh sách thư mục dự án bổ sung.

## 2. Scope & Boundaries
- **In-Scope**:
  - Thêm `skip_project_folders: bool` (mặc định true) và `project_folders: Vec<String>` (mặc định rỗng) vào Settings/DTO; validate, normalize, lưu/đọc qua API; UI Cài đặt có checkbox bật/tắt và textarea danh sách tên thư mục dự án bổ sung.
  - Scanner: trước khi xử lý một thư mục, đọc danh sách entry; nếu thư mục chứa dấu hiệu dự án (`.git`, `.svn`, `.hg`, `package.json`, `Cargo.toml`, `pyproject.toml`, `go.mod`, `pom.xml`, `build.gradle`, `composer.json`, `Gemfile`, `tsconfig.json`, `*.sln`, `*.csproj`, `*.fsproj`, `*.vbproj`, `*.xcodeproj`, `*.xcworkspace`, `CMakeLists.txt`) và `skip_project_folders` bật thì bỏ qua toàn bộ cây con, tăng bộ đếm `skipped_project_dirs`. Ngoài ra bỏ qua thư mục có tên trong `project_folders` (không phân biệt hoa thường) và tăng bộ đếm.
  - Thêm `skippedProjectDirs` vào `ScanResultDto`/TypeScript và hiển thị trong ScanSummary khi lớn hơn 0 ("Thư mục dự án bỏ qua").
  - Không xóa/sửa file trên đĩa; file sách ngoài dự án (như `Other\Y Học, Sức Khỏe\...epub`) vẫn được quét.
- **Out-of-Scope (Non-Goals)**:
  - Không quét đếm số file bên trong thư mục dự án bị bỏ qua; chỉ đếm số thư mục gốc bị bỏ qua.
  - Không thay đổi logic nhóm trùng/chọn bản giữ hay định dạng quét.

## 3. Anchored Acceptance Criteria
- **ac-1**: Khi quét, toàn bộ file nằm trong thư mục dự án lập trình bị bỏ qua (không đưa vào chỉ mục, nhóm trùng hay gợi ý): nhận diện thư mục dự án qua dấu hiệu như `.git`, `.sln`/`.csproj`, `package.json`, `Cargo.toml`, `pyproject.toml` và bỏ qua cả cây con; các ví dụ trong ảnh như `MyRealEstateProject/artifacts/bin/.../EmptyFiles/document/empty.pdf` và `dual-read/be/uploads/...epub` không xuất hiện, còn sách ngoài dự án như `Other\Y Học, Sức Khỏe\...` vẫn được quét bình thường.
- **ac-2**: Có cấu hình trong Cài đặt để bật/tắt tự nhận diện thư mục dự án và thêm danh sách thư mục dự án cần bỏ qua; lưu/đọc qua API, validate và tương thích settings cũ; thống kê quét báo rõ số thư mục đã bỏ qua và không xóa hay sửa file trên đĩa.
- **ac-3**: Hợp đồng DTO Rust và TypeScript khớp; giao diện Cài đặt giải thích rõ tùy chọn bỏ qua thư mục dự án; test Rust, test giao diện, build và kiểm tra tài liệu đều pass.

## 4. Architectural & Safety Constraints
- Scanner vẫn chỉ đọc; việc bỏ qua thư mục không tạo/sửa/xóa file trên đĩa.
- Dữ liệu Settings cũ thiếu trường mới phải nhận mặc định (`skipProjectFolders = true`, `projectFolders = []`).
- Không để lộ đường dẫn đầy đủ trong thông báo lỗi; validate tên thư mục giống danh sách thư mục chưa phân loại.
- Cập nhật test contract Rust/TS, test scanner và test Cài đặt; giữ nguyên mọi test hiện có.
