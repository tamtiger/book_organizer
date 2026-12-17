# PRD: Sửa các lỗi còn lại trong core

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Sửa các lỗi còn lại trong core

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**:
  - Sửa các lỗi còn lại trong core
- **Out-of-Scope (Non-Goals)**:
  - (Chưa có non-goals bổ sung)

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: Sửa các lỗi còn lại trong core

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Bảo đảm ranh giới kiến trúc và tính toàn vẹn của mã nguồn.
- Giữ vững các invariant hiện tại, tuân thủ TDD và phòng ngừa hồi quy (regression).
- Mọi thay đổi tuân thủ AGENTS.md và các guide trong .harnix/spec/guides/ của dự án, và không để lọt rò rỉ bảo mật.
