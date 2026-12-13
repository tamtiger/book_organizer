# PRD: Đóng gói trình cài đặt NSIS theo người dùng và phiên bản 1.0.0

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Đóng gói trình cài đặt NSIS theo người dùng và phiên bản 1.0.0

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**:
  - Đóng gói trình cài đặt NSIS theo người dùng và phiên bản 1.0.0
- **Out-of-Scope (Non-Goals)**:
  - (Chưa có non-goals bổ sung)

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: Phiên bản 1.0.0 đồng bộ ở tauri.conf.json, các Cargo.toml và ui/package.json; cấu hình đóng gói NSIS cài theo người dùng hiện tại (không cần quản trị), có mô tả, nhà phát hành, hồ sơ release tối ưu.
- **ac-2**: `tauri build --bundles nsis` tạo được trình cài đặt `Book Organizer_1.0.0_x64-setup.exe` (đã build thành công, khoảng 4,8 MiB).
- **ac-3**: Quyền hộp thoại lưu file (`dialog:allow-save`) được cấp trong capability để xuất CSV hoạt động; cấu hình không mở thêm quyền nào khác.
- **ac-4**: Toàn bộ test giao diện, test Rust, rustfmt và clippy đều sạch sau khi đổi cấu hình.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Bảo đảm ranh giới kiến trúc và tính toàn vẹn của mã nguồn.
- Giữ vững các invariant hiện tại, tuân thủ TDD và phòng ngừa hồi quy (regression).
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/ của dự án, và không để lọt rò rỉ bảo mật.

## Giả định
- (assumed) WebView2 có sẵn hoặc được trình cài đặt tải về; ảnh hưởng nếu sai: máy cũ thiếu WebView2 và không có mạng.
- Worktree sạch trước khi bắt đầu; không có thay đổi của người dùng cần giữ ngoài các đường dẫn của task.
