# PRD: Tối ưu hiệu năng kho lớn

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)
Review v1: hash và metadata ghi từng dòng ở chế độ autocommit (hàng chục nghìn fsync ở 50.000 sách) (M4); mỗi trang gợi ý và mỗi báo cáo embed lại toàn thư viện (~0,4 giây ở 50.000 sách) (M5); PDF lớn bị parse hai lần (m6).

## 2. Scope & Boundaries (Phạm vi & Ranh giới)
- **In-Scope**: M4, M5, m6 trong `crates/core` (`hasher.rs`, `bookmeta.rs`, `store.rs`, `service_classify.rs`, `service_semantic.rs`, `metadata.rs`), kèm số đo trước/sau.
- **Out-of-Scope (Non-Goals)**: đổi thuật toán phân loại/gom cụm, đổi DTO, UI, throttle sự kiện (đã xong ở member trước).

## 3. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)
- **ac-1**: M4 batch commit, kết quả không đổi.
- **ac-2**: M5 cache embed có vô hiệu hóa đúng, kết quả không đổi.
- **ac-3**: m6 parse PDF một lần.

## 4. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)
- Không đổi kết quả phân loại, gom cụm hay hash. Test hiện có giữ xanh.
- Tính bền dữ liệu: chỉ hạ `synchronous` xuống mức an toàn với WAL (NORMAL) nếu test độ bền/khôi phục hiện có xanh; giữ nguyên với nhật ký thao tác file (ops/journal) để undo không mất.
- Cache không được trả dữ liệu cũ sau khi quét, gán chủ đề, sửa metadata hoặc đổi chủ đề/luật.
- Đo trước/sau bằng `tests/perf.rs` (hoặc benchmark tương đương) và ghi số vào evidence.

## 5. Assumptions & Premortem
- M4, M5: validated (đọc `hasher.rs:123-126`, `service_classify.rs:487-493`). m6: assumed (cần xác nhận khi đọc `metadata.rs`).
- Premortem: cache trả gợi ý cũ sau khi người dùng gán chủ đề; hạ synchronous làm mất nhật ký khi sập nguồn. Check bắt: test vô hiệu cache sau mỗi loại thay đổi; test khôi phục hiện có; `check-suite`.
