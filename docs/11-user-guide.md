# 11. Hướng dẫn sử dụng (v1.0)

Book Organizer giúp bạn dọn kho sách trên nhiều ổ đĩa: tìm file trùng, xếp sách theo chủ đề, đổi tên hàng loạt và di chuyển file. **Không có thay đổi nào lên file của bạn cho tới khi bạn xem trước và bấm nút áp dụng**, và mọi thay đổi đều hoàn tác được trong mục Lịch sử.

## Cài đặt
- Chạy file cài đặt `Book Organizer_1.0.0_x64-setup.exe`. Trình cài đặt cài **cho riêng người dùng hiện tại**, không cần quyền quản trị.
- Máy cần WebView2 (có sẵn trên Windows 11; trình cài đặt tự tải nếu thiếu).
- Trình cài đặt **chưa được ký số** (chưa có chứng chỉ), nên Windows SmartScreen có thể cảnh báo "Windows protected your PC": chọn *More info → Run anyway*.
- Ứng dụng **không tự cập nhật**; muốn lên phiên bản mới, chạy file cài đặt mới (dữ liệu được giữ).
- Dữ liệu (danh sách đã quét, chủ đề, lịch sử) nằm trong file `bo.db` ở thư mục dữ liệu ứng dụng của người dùng (`%APPDATA%\com.bookorganizer.app\`); gỡ cài đặt không xóa sách của bạn.

## Quét thư mục
1. Mở **Thư mục và quét**, bấm *Chọn thư mục…* (thêm nhiều thư mục, có thể ở nhiều ổ, kể cả ổ cứng rời hoặc thư mục pCloud).
2. Thêm mẫu loại trừ nếu cần (mỗi dòng một mẫu, ví dụ `**/*.tmp`).
3. Bấm *Bắt đầu quét*. Quét chỉ đọc. Lần quét lại chỉ xử lý file đã đổi nên nhanh hơn nhiều. Bấm *Hủy quét* để dừng giữa chừng: kết quả đã quét được giữ lại. Nếu một thư mục bị lỗi đọc giữa chừng (ví dụ ổ rớt), app **không** xóa khỏi danh sách các file của thư mục đó.
4. Quét xong, app đọc metadata (tiêu đề, tác giả, năm, chủ đề nhúng) và phát hiện PDF scan. Màn Quét hiện tóm tắt (số file, lỗi, file cloud-only, liên kết, thư mục không truy cập được); *Xem file lỗi* liệt kê file bị khóa hoặc không đọc được kèm lý do.

**Định dạng quét.** Trong **Cài đặt** chọn các đuôi file cần quét (mặc định pdf, epub, mobi, azw3, djvu, chm; có thể bật thêm txt, docx). Ảnh bìa, `.opf`, `.exe` không bị tính là trùng. Nếu bạn bỏ một định dạng rồi quét lại, các dòng của định dạng đó biến khỏi danh sách; riêng sách đã có chủ đề hoặc ghi chú được **giữ ẩn** và khôi phục nguyên vẹn khi bạn bật lại định dạng và quét lại. File trên đĩa không bao giờ bị đụng tới.

**Bỏ qua thư mục dự án.** Khi quét, app tự bỏ qua cả cây con của các thư mục có dấu hiệu dự án lập trình (`.git`, `.sln`/`.csproj`, `package.json`, `Cargo.toml`, `pyproject.toml`...) và các thư mục build/artifact/upload đi kèm (`node_modules`, `target`, `bin`, `obj`, `debug`, `release`, `artifacts`, `dist`, `build`, `.vs`, `uploads`...) để file build/upload không lọt vào kho sách. Trong **Cài đặt → Bỏ qua thư mục dự án** có thể tắt tự nhận diện hoặc thêm tên thư mục dự án cần bỏ qua; file sách ngoài dự án không bị ảnh hưởng và app không xóa/sửa file trên đĩa. Sau khi bật/tắt hoặc cập nhật, cần quét lại để danh sách sạch các file cũ.

**Đổi phạm vi quét cha/con.** Nếu bạn đã quét thư mục cha rồi sau đó quét riêng một thư mục con, lần quét sau tự gộp các dòng cũ của thư mục cha nằm trong thư mục con vào thư mục con mới, nên mỗi file không còn bị tính hai lần trong nhóm trùng; các file của thư mục cha nằm ngoài thư mục con vẫn được giữ nguyên. Quét lại thư mục con để áp dụng.

**Thư mục không truy cập được.** Nếu một ổ bị rút, các thư mục còn lại vẫn được quét; thư mục của ổ đó được đánh dấu không truy cập được và mọi thao tác trên file của nó bị chặn. Thư mục nằm trong thư mục khác được gộp thành một. Nếu bạn cố ý xóa hẳn một thư mục, vào **Cài đặt → Thư mục đã quét** và bấm *Quên thư mục này* (chỉ xóa dữ liệu của app về nó, không xóa file trên đĩa; chỉ dùng được cho thư mục không truy cập được).

## File trùng chắc chắn
Mục **Nhóm trùng** liệt kê các file giống nhau từng byte. Mỗi nhóm có một bản được đề xuất giữ (theo thư mục ưu tiên và định dạng ưu tiên trong Cài đặt). Tick các bản muốn bỏ, sang **Kế hoạch** để xem trước, rồi *Áp dụng*: file đi vào **Thùng rác Windows** (khôi phục được cả từ Thùng rác lẫn từ Lịch sử). File nằm trên ổ không có Thùng rác bị chặn, không bị xóa vĩnh viễn.

## Nghi trùng
Mục **Nghi trùng** gợi ý các sách tên gần giống, cùng sách khác định dạng hoặc khác phiên bản. Mục này **chỉ để xem và so sánh**; bạn có thể bỏ qua một nhóm.

## Phân loại theo chủ đề
Mục **Phân loại**:
- *Tạo chủ đề* thủ công hoặc bấm **Dùng bộ chủ đề mẫu**: app tạo bộ chủ đề chuẩn tiếng Việt (22 nhóm sách phổ biến + `Khác`, dựa trên danh mục Fahasa, đối chiếu BISAC/DDC) kèm các **chủ đề con** chi tiết (ví dụ Kinh tế - Quản trị → Đầu tư - Chứng khoán, Bất động sản, Tài chính - Ngân hàng - Bảo hiểm...; Công nghệ thông tin - Lập trình → Lập trình - Phần mềm, Trí tuệ nhân tạo - Dữ liệu, Mạng - An ninh mạng, Tin học văn phòng - Ứng dụng...) và bộ thể loại truyện riêng dưới nhãn **Thể loại truyện** (Kiếm hiệp, Tiên hiệp, Huyền huyễn, Khoa huyễn, Đô thị, Dị giới, Dị năng, Hệ thống, Võng du, Xuyên không, Trọng sinh, Xuyên nhanh, Linh dị - Kinh dị, Trinh thám, Quân sự, Lịch sử, Cung đấu - Cổ đại, Quan trường, Ngôn tình, Đam mỹ, Bách hợp, Light Novel, Mạt thế, Điền văn, Nữ cường, Hài hước, Thám hiểm - Phiêu lưu, Vô hạn lưu).
- Khi áp dụng bộ mẫu, app tự gán **chủ đề chính** theo gợi ý tốt nhất (ưu tiên chủ đề con cụ thể khi cùng điểm) cho sách chưa có chủ đề và thêm **thẻ thể loại phụ** cho các chủ đề/thể loại khác khớp trực tiếp **tiêu đề** (không sinh thẻ chỉ từ subject/mô tả hay tên thư mục, không thêm chủ đề cha của chủ đề chính). Thao tác này chỉ đổi dữ liệu phân loại trong app, **không tạo thư mục và không di chuyển file trên đĩa**. Bấm lại không nhân đôi chủ đề hay gán; từ khóa mẫu mới được bổ sung vào chủ đề mẫu hiện có, không xóa từ khóa bạn tự thêm.
- App gợi ý chủ đề dựa trên metadata, tiêu đề, tác giả (kể cả vài tác giả đặc trưng trong bộ mẫu), thư mục, tác giả đã học và **các sách đã gán có tiêu đề tương tự** (cần ít nhất 3 sách trong chủ đề). Từ khóa phân biệt dấu tiếng Việt (vẫn nhận tên file không dấu), ưu tiên cụm từ dài, và dùng tên file khi tiêu đề thiếu hoặc là chữ giữ chỗ. Subject/thư mục chung ở chủ đề cha bị giảm trọng số để tiêu đề/tác giả/chủ đề con thắng. Mỗi gợi ý ghi rõ lý do và mức: *cao*, *trung bình*, *thấp* (cần bạn xem); gợi ý ngữ nghĩa đơn thuần tối đa ở mức *trung bình* và điểm thấp không hiện chủ đề đoán bừa. Ngưỡng chỉnh trong Cài đặt.
- Chọn sách, chọn chủ đề, bấm gán. Có thể nhớ theo tác giả hoặc thư mục để lần sau tự gợi ý. Mỗi sách có một chủ đề chính và có thể có nhiều thẻ thể loại phụ: dùng ô **Gắn thẻ thể loại** và nút **Gắn thẻ** cho sách đã chọn, bấm × trên badge để bỏ thẻ. Lọc theo một chủ đề cha sẽ thấy cả sách thuộc chủ đề con/cháu; số cạnh chủ đề cha cộng cả cây con. Lọc theo một thể loại sẽ thấy cả sách có chủ đề chính hoặc thẻ phụ là thể loại đó. Gỡ gán sẽ xóa cả chủ đề chính lẫn thẻ phụ.
- **Bỏ khỏi phân loại**: trên từng dòng sách có nút **Bỏ khỏi phân loại** (ẩn file đó) và **Bỏ thư mục** (ẩn cả thư mục chứa file, có hộp xác nhận). Mục bị ẩn không còn trong gợi ý, gom nhóm, báo cáo hay tự gán mẫu nhưng **không bị xóa trên đĩa** và vẫn tham gia tìm trùng; mở mục **Mục đã loại khỏi Phân loại** ở cột trái và bấm **Khôi phục** để hiện lại. Quét lại không làm mất danh sách loại trừ.
- *Nhóm tự động*: gom các sách chưa có chủ đề thành nhóm giống nhau, mỗi nhóm có từ khóa đặc trưng; đặt tên rồi bấm *Tạo chủ đề và gán* để gán cả nhóm.
- App hiển thị **độ chính xác** gợi ý, đo trên chính các sách bạn đã gán (bỏ từng cuốn ra thử). Gán càng nhiều, số đo càng đáng tin.
- PDF scan có ảnh bìa (trang đầu) để bạn nhận ra sách bằng mắt.
- Khi mở app bản mới, dữ liệu phân loại cũ có thể được tự dọn một lần các dòng file trùng đường dẫn do lỗi quét trước đây (gộp chủ đề/thẻ/ghi chú sang dòng còn lại, không cần quét lại và không đụng file trên đĩa); từ khóa mẫu mới và chủ đề con được bổ sung vào chủ đề mẫu hiện có mà không xóa từ khóa riêng, và các assignment cũ do bộ mẫu trước tạo sai được phân loại lại một lần theo thuật toán mới (assignment bạn tự gán mà thuật toán cũ không thể tạo ra được giữ nguyên; các lần cập nhật từ khóa/nhận diện sau chỉ phân loại lại assignment có nguồn `template`, không đụng assignment `manual`).

### Di chuyển file theo chủ đề
Chọn sách đã có chủ đề, đặt **thư mục đích** (ổ nào cũng được), xem trước kế hoạch *trước → sau* (xung đột, khác ổ đĩa, đường dẫn quá dài), bỏ chọn dòng không muốn, rồi *Áp dụng*. Chỉ lúc bấm áp dụng app mới tạo thư mục đích (nếu chưa có) và đưa file vào đó; thẻ phụ không tạo thêm bản sao hay thư mục. Cùng ổ: đổi tên tức thì. Khác ổ: sao chép, kiểm tra hash, rồi mới đưa bản gốc vào Thùng rác. Không bao giờ ghi đè file có sẵn (tên trùng được thêm ` (2)`). Danh sách dòng xem trước dài cũng hiện từng đợt (*Hiện thêm dòng*); dòng chưa hiện vẫn được di chuyển nếu đang được chọn. Nếu bản sao khác ổ đã xong nhưng không đưa được bản gốc vào Thùng rác, cả hai bản còn đó; *Hoàn tác* trong Lịch sử đưa bản sao ở đích vào Thùng rác (chỉ khi bản gốc còn nguyên).

## Đổi tên hàng loạt
Mục **Đổi tên**:
1. Chọn file (tìm theo đường dẫn, *Chọn tất cả* theo kết quả tìm).
2. Xếp các quy tắc, áp lần lượt từ trên xuống: *Làm sạch* (gạch dưới, `(1)`, `- Copy`, ngoặc, khoảng trắng), *Hoa/thường*, *Tìm và thay* (có regex), *Mẫu từ metadata*, *Đánh số*. Nút *Mẫu chuẩn* đặt tên theo `Tên sách - Tác giả (năm)`.
3. Mẫu dùng `{title}` `{author}` `{year}` `{isbn}` `{topic}` `{name}`; phần trong `[ ]` bị bỏ nếu thiếu dữ liệu, ví dụ `{title}[ - {author}][ ({year})]`.
4. Bảng xem trước hiện tên cũ → tên mới, trạng thái (đổi, không đổi, thiếu dữ liệu, bị chặn, thêm hậu tố vì trùng). Bỏ tick dòng nào bạn không muốn.
5. *Áp dụng đổi tên* (có hộp xác nhận). Tên hoán đổi lẫn nhau và dây chuyền được xử lý an toàn. Lưu bộ quy tắc để dùng lại.
6. Bảng xem trước dài chỉ hiện từng đợt dòng ("Hiển thị n / t dòng"); bấm *Hiện thêm dòng* để xem tiếp. Các dòng chưa hiện **vẫn được đổi tên** nếu đang được chọn.
7. Nếu dữ liệu đã thay đổi kể từ lúc xem trước (ví dụ vừa quét lại hoặc sửa metadata), app từ chối và báo "Dữ liệu đã thay đổi kể từ lúc xem trước": hãy xem trước lại rồi áp dụng.

## Sách mới và theo dõi thư mục
- Sách xuất hiện sau lần quét đầu tiên được gắn nhãn **mới**; lọc *Sách mới* trong mục Phân loại; bấm *Đã xem hết sách mới* để xóa danh sách.
- Trong **Cài đặt → Theo dõi thư mục**, đặt số phút (5 đến 1440; 0 là tắt) để app đang mở tự quét lại thư mục của lần quét gần nhất. Thư mục ổ rời đang vắng mặt được bỏ qua.

## Xuất CSV
Nút *Xuất danh sách CSV* (mục Phân loại, theo bộ lọc hiện tại) và *Xuất nhóm trùng CSV* (mục Nhóm trùng) lưu file `.csv` mở được bằng Excel (UTF-8 có BOM). Ô bắt đầu bằng `=`, `+`, `-`, `@` được thêm dấu nháy để Excel không chạy như công thức.

## Lịch sử và hoàn tác
Mục **Lịch sử** liệt kê mọi lô đã áp dụng (xóa, di chuyển, đổi tên) và cho *Hoàn tác* cả lô. Lô có thể ở trạng thái *Xong*, *Xong, có vấn đề* (một số file bị bỏ qua hoặc lỗi; vẫn hoàn tác được) hoặc *Không làm được gì* (không có gì để hoàn tác). Sau khi áp dụng ở màn Kế hoạch, nút *Kế hoạch mới* đưa bạn về lập kế hoạch tiếp.

## Giao diện tối và sáng
Giao diện **tối** là mặc định. Trong **Cài đặt** chọn *Tối*, *Sáng* hoặc *Theo hệ thống*; lựa chọn được nhớ trên máy này.

Trong lúc áp dụng, di chuyển, đổi tên hoặc hoàn tác một lô lớn, nút *Hủy lô đang chạy* dừng lô giữa hai file: các file đã xử lý được giữ nguyên và vẫn hoàn tác được trong Lịch sử. Khi một lô đang chạy, lô khác (hoặc quét) bị từ chối cho tới khi nó xong. Nếu app bị tắt đột ngột giữa chừng, lần mở sau tự đối chiếu nhật ký và đưa mọi thứ về trạng thái nhất quán.

## Hiệu năng đo được
Đo bằng benchmark trên 50.000 sách nạp sẵn vào cơ sở dữ liệu (bản release, máy phát triển; phần quét và băm file phụ thuộc ổ đĩa nên đo riêng trên máy của bạn): một trang gợi ý khoảng 0,4 giây, gom cụm khoảng 0,4 giây (ca xấu nhất tiêu đề khác nhau hoàn toàn: 0,65 giây), báo cáo độ chính xác khoảng 0,3 giây, nghi trùng khoảng 0,7 giây. Chạy lại: `BO_BENCH_FILES=50000 cargo test --release -p bo_core --test perf -- --ignored --nocapture`.

## Giới hạn đã biết
- Chưa có OCR: PDF scan được phân loại qua tên file, thư mục và những gì bạn đã gán; thumbnail giúp duyệt nhanh.
- Gợi ý theo nội dung dùng vector băm ký tự (không phải mô hình ngôn ngữ), nên không hiểu đồng nghĩa; bù lại chạy tức thì, không tải gì và không gửi dữ liệu ra ngoài.
- Chưa tra cứu ISBN trực tuyến, chưa có AI đám mây (dự kiến sau v1).
- Trình cài đặt chưa ký số và không tự cập nhật.
- Quét chỉ có *Hủy*, chưa có tạm dừng. App chưa nhận diện riêng thư mục pCloud hay thư viện Calibre và không cảnh báo về chúng: tự loại trừ thư viện Calibre và đừng thêm đồng thời ổ ảo pCloud Drive lẫn thư mục pCloud Sync của cùng tài khoản.
- Nếu app bị tắt đột ngột đúng lúc đang chuyển file sang ổ khác (đã sao chép nhưng chưa đưa bản gốc vào Thùng rác), cả hai bản còn nguyên nhưng thao tác ghi là lỗi và chưa hoàn tác được trong app; hãy tự xóa bản thừa.
- Chưa kiểm thử trên nhiều ổ vật lý thật và Thùng rác thật ngoài các bài kiểm thử tự động; hãy thử trên một thư mục nhỏ trước khi áp dụng cho cả kho.
