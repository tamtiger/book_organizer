# PRD: Phân loại con và rà soát lại nhận dạng

## 1. Bối cảnh & Vấn đề
Kho sách thật (4.751 file, 2.672 assignment) đang có nhiều lỗi nhận dạng:
- `bảo hiểm nhân thọ` từng bị gán `Văn học` do lỗi bỏ dấu cũ (`thọ` ≈ `thơ`).
- R. L. Stine (`Những chuyện kì bí`) bị gán `Thiếu nhi` vì metadata subject ghi `Thieu nhi`/`Rung ron`, dù tác giả và series là kinh dị.
- `hop_dong_mo_tk_chung_khoan_vndirect.pdf` mới dừng ở chủ đề cha `Kinh tế - Quản trị`, chưa có chủ đề con `Đầu tư - Chứng khoán`.
- Nhiều sách tin học có subject/folder `Khoa học` bị gán nhầm `Khoa học - Toán học`; 939 assignment chỉ dựa vào tên thư mục, nhiều thư mục quá chung.
- Người dùng cần cây chủ đề chi tiết hơn (chủ đề con) và dữ liệu cũ được rà soát/sửa lại, không chỉ gợi ý cho sách mới.

## 2. Phạm vi
### Trong phạm vi
- Bổ sung bộ chủ đề con cho các chủ đề chính theo nghiên cứu Fahasa/BISAC/DDC và kho thật (`research/subcategories.md`).
- Tạo chủ đề con bằng `apply_template` và migration v12 cho DB cũ; giữ chủ đề/từ khóa người dùng.
- Cây chủ đề: lọc/đếm theo chủ đề cha bao gồm chủ đề con và thẻ phụ; ưu tiên chủ đề con khi cùng điểm với cha.
- Cải thiện nhận dạng: tín hiệu tác giả cho bộ mẫu; giảm nhiễu subject/folder chung ở chủ đề cha; chỉ tự gán khi đủ tin cậy.
- Migration v12 thêm `assignments.source`, tạo chủ đề con, và phân loại lại an toàn các assignment `legacy` do bộ mẫu cũ tạo sai (tính lại thẻ phụ); không đụng file trên đĩa.
- Cập nhật tài liệu 03, 05, 11 và test hồi quy.

### Ngoài phạm vi
- Không xóa/ghi đè file trên đĩa, không đổi luồng MovePanel/journal.
- Không thay đổi giao diện thành cây khác: UI hiện đã render chủ đề con dưới chủ đề cha; chỉ cần backend trả đúng dữ liệu/counts/lọc.
- Không thêm OCR/LLM hay kết nối ngoài.

## 3. Tiêu chí nghiệm thu
- **ac-1**: Bộ chủ đề con được định nghĩa cho các chủ đề chính theo `research/subcategories.md`, tạo tự động qua `apply_template` và migration v12; giữ nguyên chủ đề người dùng đã tạo và từ khóa riêng.
- **ac-2**: Sách khớp chủ đề con cụ thể được gán vào chủ đề con; lọc/đếm theo chủ đề cha gồm cả chủ đề con (và thẻ phụ); các ví dụ được phân loại đúng: hợp đồng mở tài khoản chứng khoán → `Đầu tư - Chứng khoán`, bảo hiểm nhân thọ → nhóm tài chính/bảo hiểm (không còn `Văn học`), R. L. Stine → `Linh dị - Kinh dị`.
- **ac-3**: Rà soát nhận dạng giảm gán sai do subject/folder chung, thêm tín hiệu tác giả/series, và phân loại lại an toàn assignment cũ do bộ mẫu trước tạo sai trên bản sao DB thật; không đụng file trên đĩa.
- **ac-4**: Migration v12 idempotent, không mất dữ liệu; docs/03, docs/05, docs/11 cập nhật; toàn bộ check pass.

## 4. Ràng buộc & An toàn
- Mọi thao tác phân loại chỉ ghi DB; không tạo/xóa/di chuyển file.
- Không làm mất assignment/thẻ/ghi chú người dùng; assignment legacy không khớp thuật toán cũ được giữ nguyên.
- Giữ tương thích DTO/API hiện có; test cũ cập nhật có lý do khi số lượng chủ đề mẫu thay đổi.
- Migration chạy trong transaction, tăng `user_version` lên 12; mở DB mới hơn bị từ chối.
