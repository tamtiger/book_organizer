# PRD: Ưu tiên thư mục theo tên trong danh sách ưu tiên

## 1. Context & Problem Statement
Hiện `preferredRoots` chỉ khớp theo tiền tố đường dẫn đầy đủ, nên người dùng phải thêm từng đường dẫn cho mọi thư mục chủ đề như `Selfhelp`. Cần cho phép nhập tên thư mục (ví dụ `Selfhelp`) để mọi file nằm trong thư mục có tên đó ở bất kỳ cấp nào đều được ưu tiên.

## 2. Scope & Boundaries
- **In-Scope**:
  - Mở rộng `preferred_index` trong `crates/core/src/keep.rs`: một mục ưu tiên khớp nếu đường dẫn file bắt đầu bằng đường dẫn ưu tiên (như cũ) hoặc nếu tên thư mục ưu tiên (không chứa dấu phân cách đường dẫn) trùng với một thư mục thành phần trong đường dẫn (không phân biệt hoa thường, trọn tên thư mục).
  - Cập nhật nhãn/trợ giúp trong Cài đặt, tài liệu `docs/04-duplicate-detection.md` và test Rust/UI.
- **Out-of-Scope (Non-Goals)**:
  - Không đổi DTO/Settings hay thêm trường cài đặt mới.
  - Không đổi thứ tự các tiêu chí giữ bản khác (thư mục đã phân loại, định dạng, tên file, metadata, dung lượng, ngày, đường dẫn).

## 3. Anchored Acceptance Criteria
- **ac-1**: Danh sách thư mục ưu tiên khớp file khi đường dẫn bắt đầu bằng đường dẫn ưu tiên (như cũ) hoặc khi tên một thư mục bất kỳ trong đường dẫn trùng tên thư mục ưu tiên (không phân biệt hoa thường, khớp trọn tên thư mục); file khớp được ưu tiên hơn file không khớp.
- **ac-2**: Không phá vỡ thứ tự ưu tiên hiện có (đường dẫn ưu tiên vẫn đứng trên thư mục đã phân loại/định dạng); validate vẫn nhận tên thư mục hợp lệ; giao diện Cài đặt giải thích rõ có thể nhập đường dẫn hoặc tên thư mục; test Rust, test giao diện và kiểm tra tài liệu pass.

## 4. Architectural & Safety Constraints
- So khớp không phân biệt hoa thường, chuẩn hóa `/` thành `\`; tên thư mục chỉ khớp trọn một thành phần, không khớp tiền tố một phần (ví dụ `Self` không khớp `Selfhelp`).
- Không thay đổi API/DTO, schema Settings hay dependency.
- Giữ nguyên mọi test hiện có và thông báo lý do tiếng Việt.
