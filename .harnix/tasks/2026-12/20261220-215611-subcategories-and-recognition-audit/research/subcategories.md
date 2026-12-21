# Nghiên cứu phân loại con và rà soát nhận dạng

## Nguồn tham khảo
- Fahasa – danh mục Sách Trong Nước, nhóm Kinh tế - Chính trị - Pháp lý:
  - Chứng Khoán - Bất Động Sản - Đầu Tư: https://fahasa.com/sach-trong-nuoc/kinh-te-chinh-tri-phap-ly/chung-khoan-bat-dong-san-dau-tu.html
  - Tài Chính - Ngân Hàng: https://fahasa.com/sach-trong-nuoc/kinh-te-chinh-tri-phap-ly/tai-chinh-ngan-hang.html
  - Sách tiếng Việt: https://fahasa.com/sach-trong-nuoc.html
- BISAC Subject Headings (2026 edition, BISG): https://bisg.org/complete-bisac-subject-headings-list
  - BUSINESS & ECONOMICS / Investments & Securities (BUS036000)
  - BUSINESS & ECONOMICS / Personal Finance / Investing (BUS050020)
  - BUSINESS & ECONOMICS / Finance / General, Management, Marketing, Leadership...
- DDC 23 (khung 10 lớp) và danh mục sách thiếu nhi/nghệ thuật/du lịch phổ biến tại Việt Nam.
- Khảo sát kho thật (bản sao DB 4.751 file, 2.672 assignment): mẫu tiêu đề, subject, folder_hint và các lỗi đang gặp.

## Kết quả khảo sát kho thật
- 2.672 assignment hiện có; 939 assignment chỉ khớp nhờ tên thư mục (nhiều thư mục chung như `Khoa học`, `Ứng Dụng - Khoa Học`, `Other`).
- 57 assignment không còn khớp từ khóa mới; 37 assignment không khớp gì; 73 assignment có chủ đề khác điểm cao hơn.
- Lỗi điển hình:
  - `Microsoft Word - 46 Ly do mua Bao_hiem_nhan_tho.doc`, `Cẩm nang bảo hiểm nhân thọ` từng bị gán `Văn học` do `thọ` khớp nhầm `thơ` (lỗi cũ); nay cần về nhóm tài chính/bảo hiểm.
  - R. L. Stine (`[Những chuyện kì bí] ...`) có metadata subject `Thieu nhi`/`Rung ron`, author `R. L. Stine`, folder `Những Chuyện Kỳ Bí` → cần về `Linh dị - Kinh dị` (thể loại truyện), không phải `Thiếu nhi`.
  - `hop_dong_mo_tk_chung_khoan_vndirect.pdf` đang ở chủ đề cha `Kinh tế - Quản trị`; cần chủ đề con `Đầu tư - Chứng khoán`.
  - Nhiều sách tin học có subject/folder `Khoa học` bị gán nhầm `Khoa học - Toán học` dù tiêu đề rõ ràng về Windows/lập trình/mạng.
  - Subject rác (`Khoa học`, `Thieu nhi`, `Rung ron`, `Tuấn Trần`, `full`, `@.Mỹ`...) chiếm tỷ lệ lớn; cần giảm trọng số subject chung ở chủ đề cha và ưu tiên tín hiệu cụ thể ở chủ đề con/tác giả/tiêu đề.

## Đề xuất cây chủ đề con (dưới các chủ đề chính hiện có)
Giữ 22 chủ đề chính + `Khác` + nhóm `Thể loại truyện` (28 thể loại con). Bổ sung khoảng 55 chủ đề con dưới các chủ đề chính có nhiều sách/nhu cầu phân biệt:

- Văn học: Tiểu thuyết; Truyện ngắn - Tản văn; Thơ - Thi ca; Nghiên cứu - Phê bình văn học.
- Thiếu nhi: Sách tranh - Mầm non; Truyện cổ tích - Ngụ ngôn; Truyện thiếu nhi; Kiến thức - Khám phá thiếu nhi.
- Manga - Comic: Manga; Truyện tranh - Comic.
- Kinh tế - Quản trị: Đầu tư - Chứng khoán; Bất động sản; Tài chính - Ngân hàng - Bảo hiểm; Quản trị - Lãnh đạo; Marketing - Bán hàng; Kinh doanh - Khởi nghiệp; Kinh tế học.
- Tâm lý - Kỹ năng sống: Tâm lý học; Phát triển bản thân; Giao tiếp - Đàm phán; Chánh niệm - Thiền.
- Nuôi dạy con - Gia đình: Nuôi dạy con; Gia đình - Hôn nhân; Thai giáo - Chăm sóc trẻ.
- Giáo dục - Giáo trình: Giáo dục - Sư phạm; Giáo trình - Tham khảo; Phương pháp học tập.
- Ngoại ngữ - Từ điển: Tiếng Anh; Tiếng Trung - Nhật - Hàn; Tiếng khác; Từ điển - Ngôn ngữ học.
- Lịch sử - Địa lý: Lịch sử Việt Nam; Lịch sử thế giới; Địa lý - Địa chất; Khảo cổ - Nhân học.
- Chính trị - Pháp lý - Triết học: Chính trị - Tư tưởng; Pháp luật - Pháp lý; Triết học.
- Tôn giáo - Tâm linh: Phật giáo; Tôn giáo khác - Tín ngưỡng; Tâm linh - Huyền học.
- Khoa học - Toán học: Toán học; Vật lý - Thiên văn; Hóa học - Sinh học; Khoa học Trái đất - Môi trường.
- Công nghệ thông tin - Lập trình: Lập trình - Phần mềm; Trí tuệ nhân tạo - Dữ liệu; Mạng - An ninh mạng; Tin học văn phòng - Ứng dụng.
- Kỹ thuật - Công nghệ: Cơ khí - Xây dựng; Điện - Điện tử - Tự động hóa; Công nghệ thực phẩm - Chế biến; Dầu khí - Năng lượng.
- Y học - Sức khỏe: Y học lâm sàng - Dược; Dinh dưỡng - Sống khỏe; Đông y - Y học cổ truyền; Tâm thần - Tâm lý trị liệu.
- Nông nghiệp - Làm vườn - Thú nuôi: Trồng trọt - Làm vườn; Chăn nuôi - Thú nuôi.
- Nấu ăn - Nội trợ: Nấu ăn - Ẩm thực; Đồ uống - Pha chế; Nội trợ - Gia chánh.
- Tiểu sử - Hồi ký: Tiểu sử - Chân dung; Hồi ký - Tự truyện.
- Văn hóa - Nghệ thuật - Du lịch: Văn hóa - Truyền thống; Nghệ thuật - Mỹ thuật; Du lịch - Khám phá.
- Thể thao - Giải trí: Thể thao - Thể dục; Cờ - Trò chơi - Giải trí.
- Thể loại truyện (đã có 28 con): bổ sung từ khóa/tác giả cho Linh dị - Kinh dị (`rùng rợn`, `kỳ bí`, `kì bí`, `những chuyện kỳ bí`, `r. l. stine`, `stephen king`, `darren shan`), Kiếm hiệp (`kim dung`, `cổ long`), Trinh thám (`agatha christie`, `arthur conan doyle`), Phật giáo (`thích nhất hạnh`), Tâm linh (`osho`), Văn học (`nguyễn nhật ánh`).
- Không tách con cho Truyền thông - Báo chí và Tổng hợp - Bách khoa (một mảng hẹp, giữ chủ đề cha).

## Quy tắc nhận dạng đề xuất
1. Chủ đề con được ưu tiên khi cùng điểm với chủ đề cha (tie-break theo độ sâu cây); từ khóa chung vẫn nằm ở cha, từ khóa cụ thể nằm ở con.
2. Thêm tín hiệu `author` cho bộ mẫu (W_AUTHOR = 0.8) để nhận diện tác giả đặc trưng như R. L. Stine, Kim Dung, Osho, Thích Nhất Hạnh...
3. Giảm nhiễu subject/folder:
   - Subject khớp chủ đề cha có con chỉ tính 0.55 (thay vì 0.85); subject khớp chủ đề con/tác giả vẫn 0.85.
   - Folder chỉ khớp từ khóa của chủ đề cha có con bị bỏ qua (trừ khi tên thư mục trùng tên chủ đề); folder khớp chủ đề con/từ khóa cụ thể vẫn 0.55.
4. `apply_template` chỉ tự gán khi điểm đạt ít nhất mức Trung bình (>= ngưỡng low), tránh gán bừa từ khớp yếu.
5. Migration v12:
   - Thêm cột `assignments.source` (`legacy` mặc định cho dòng cũ; `manual` khi người dùng gán; `template` khi bộ mẫu tự gán).
   - Tạo chủ đề con còn thiếu và bổ sung từ khóa mẫu mới (giữ từ khóa riêng).
   - Với assignment `legacy` mà thuật toán cũ (fold dấu, khớp cả thư mục) có thể đã tạo ra: chạy lại thuật toán mới; nếu có chủ đề mới khác thì cập nhật assignment + tính lại thẻ phụ, nếu không còn khớp thì gỡ assignment/thẻ; assignment legacy không khớp thuật toán cũ (thường do người dùng tự gán) được giữ nguyên và đánh dấu `manual`.
6. Lọc/đếm theo chủ đề cha bao gồm cả chủ đề con (và thẻ phụ); `topicCounts` của cha cộng dồn con cháu.
