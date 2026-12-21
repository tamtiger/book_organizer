# PRD: Cải tiến Phân loại: bộ chủ đề mẫu chuẩn, bộ thể loại truyện, đa thể loại, tự gán sách khớp, loại file/thư mục và dọn dữ liệu trùng

## 1. Context & Problem Statement (Bối cảnh & Vấn đề)

Màn **Phân loại** hiện có nút *Tạo chủ đề mẫu* nhưng bộ mẫu `TEMPLATE_VI` chỉ gồm 10 chủ đề chung (Lập trình, Kinh tế, Văn học, Khoa học, Kỹ năng sống, Giáo khoa, Lịch sử, Ngoại ngữ, Y học, Khác). Khi người dùng có kho khoảng 9.500 file (ảnh chụp màn hình cho thấy “Chưa có chủ đề nào” và phần lớn file chưa phân loại), bấm tạo mẫu chỉ sinh 10 chủ đề rỗng: `apply_template` không gán file nào, còn gom cụm tự động cho ra các nhãn rời rạc như “đất, việt, than, động”, “người, đơn, gác, bệnh”, “khóa, học, bách, windows”. Người dùng yêu cầu:

1. Có một **bộ chủ đề mẫu chuẩn** được research kỹ (danh mục sách phổ biến/chuẩn) và **đưa các file khớp vào danh sách đó**, thay vì chỉ tạo chủ đề trống.
2. Có thêm **một bộ phân loại thể loại truyện** riêng (Kiếm hiệp, Tiên hiệp, Huyền huyễn, Khoa huyễn, ...) để phân loại sách truyện chữ theo thể loại, bổ sung đầy đủ các thể loại phổ biến khác.
3. **Cho phép loại một file hoặc cả thư mục không muốn phân loại nữa** khỏi màn Phân loại (ví dụ tài liệu công việc/hành chính lẫn trong kho sách), có thể khôi phục, không ảnh hưởng file trên đĩa.
4. **Sửa lỗi Phân loại cũng bị trùng file**: bản sửa trước (`762792a`) đã ngăn scanner tạo dòng trùng khi quét thư mục cha rồi thư mục con, nhưng các dòng `files` trùng cùng đường dẫn do phiên bản cũ để lại vẫn nằm trong DB và làm danh sách Phân loại (cùng tổng số, gợi ý, gom nhóm) hiện một file hai lần cho tới khi người dùng quét lại đúng cách. Cần tự dọn dữ liệu cũ khi mở DB, giữ dữ liệu người dùng và không đụng đĩa.
5. **Hỗ trợ một truyện/sách thuộc nhiều thể loại**: một file có thể có **1 chủ đề chính + nhiều thẻ thể loại phụ** (ví dụ chính `Tiên hiệp`, thẻ `Huyền huyễn`) mà không nhân bản file; lọc theo chủ đề/thể loại nào cũng thấy file đó.

## 2. Scope & Boundaries (Phạm vi & Ranh giới)

- **In-Scope**:
  - Thay `TEMPLATE_VI` bằng bộ chủ đề mẫu tiếng Việt có căn cứ nghiên cứu (Fahasa là trục chính, đối chiếu BISAC và DDC), 22 nhóm + `Khác`, từ khóa Việt–Anh được fold dấu.
  - Thêm bộ mẫu thể loại truyện riêng `TEMPLATE_FICTION_VI`: chủ đề cha `Thể loại truyện` (không từ khóa, không tự gán) và 28 chủ đề con thể loại (danh sách mục 3).
  - `apply_template` tạo các chủ đề mẫu còn thiếu (gồm chủ đề cha và thể loại con), không sửa/xóa chủ đề hiện có; tự gán các file chưa có assignment khớp tín hiệu từ khóa mẫu: chủ đề chính là gợi ý điểm cao nhất, thẻ phụ là các chủ đề/thể loại khác khớp trực tiếp trong tiêu đề hoặc mô tả (subject), không thêm thẻ chỉ vì tên thư mục; trả về `{ topics, createdTopics, assigned, tagged }`; idempotent.
  - Hỗ trợ đa thể loại: bảng `file_tags` cho thẻ phụ, giữ `assignments` là chủ đề chính; `SuggestionDto` có `tagIds`; lọc theo chủ đề và `topicCounts` tính cả chủ đề chính lẫn thẻ phụ; gỡ gán xóa cả chính lẫn thẻ; xóa chủ đề cascade thẻ; thêm API `tag_files` (thêm/bỏ thẻ) và UI gắn/bỏ thẻ.
  - UI hỗ trợ cây chủ đề 2 cấp: chủ đề cha `Thể loại truyện` hiển thị như nhãn nhóm, các thể loại con hiển thị thành nút lọc riêng và `<optgroup>` trong ô gán; không lọc chủ đề cha như chủ đề thường (tránh 0 file gây hiểu nhầm).
  - Dọn một lần các dòng `files` trùng đường dẫn logic (cùng đường dẫn sau khi fold hoa/thường và chuẩn hóa `/`/`\`) từ DB cũ trong migration schema v10: giữ một dòng sống sót, gộp assignment/book_meta cần thiết rồi xóa dòng trùng; không đụng đĩa.
  - Bảng loại trừ phân loại bền trong DB (cùng migration schema v10) cho file hoặc thư mục; ẩn khỏi gợi ý, gom nhóm, báo cáo, thống kê và tự gán mẫu; có API liệt kê/khôi phục; quét lại không làm mất loại trừ.
  - UI màn Phân loại: nút dùng bộ chủ đề mẫu (hiển thị cả khi đã có chủ đề), thông báo kết quả; nút loại file/bỏ thư mục trên từng dòng sách; danh sách mục đã loại kèm khôi phục; badge chủ đề chính + thẻ, nút gắn/bỏ thẻ; đồng bộ API, Tauri command, mock API, strings, types.
  - Test hồi quy Rust + UI; cập nhật `docs/05-classification.md` và `docs/11-user-guide.md`.

- **Out-of-Scope (Non-Goals)**:
  - Không xóa, sửa, đổi tên hay di chuyển file trên đĩa trong lúc gợi ý/gán/áp dụng mẫu/loại trừ; mọi thao tác phân loại chỉ thay đổi dữ liệu trong DB. Việc tạo thư mục đích và đưa file vào đó trên đĩa vẫn là bước riêng **Di chuyển**: xem trước kế hoạch rồi bấm Áp dụng (có journal và hoàn tác), không tự động chạy khi áp dụng bộ mẫu.
  - Không thêm AI/LLM hay gọi dịch vụ mạng ngoài lúc chạy app.
  - Không thay đổi thuật toán gom cụm/gợi ý hiện có ngoài việc lọc mục đã bị loại khỏi Phân loại, thêm bộ từ khóa mẫu và trả thêm danh sách ứng viên để gắn thẻ.
  - Không tự động áp dụng bộ mẫu hay tự gán khi người dùng chưa bấm hành động.
  - Không xây cây chủ đề quá 2 cấp hoặc thay đổi schema `topics` hiện có.
  - Không xóa assignment/thẻ cũ khi loại file/thư mục; chỉ ẩn khỏi các phép tính Phân loại để bảo toàn dữ liệu và khôi phục được.
  - Không gộp các file khác đường dẫn (kể cả hardlink hay bản sao thật); chỉ dọn các dòng cùng đường dẫn logic của cùng một file.
  - Không nhân bản file cho nhiều thể loại; mỗi file vẫn một dòng, một chủ đề chính và nhiều thẻ phụ. Không gắn thẻ khi file chưa có chủ đề chính.

## 3. Research & Template Decision (Danh mục đề xuất)

Nguồn đã xem (chi tiết trong `research/standard-classification.md`, truy cập 2026-12-20):

- BISG — *Complete BISAC Subject Headings List, 2026 Edition*: 54 mục lớn, cập nhật hàng năm, chuẩn ngành xuất bản/bán sách nhưng quá chi tiết cho danh sách phẳng cá nhân.
- Thư viện Quốc gia Việt Nam — DDC 23 tiếng Việt: 10 lớp chính, chuẩn thư viện nhưng quá thô và hàn lâm với thư viện cá nhân.
- Fahasa — danh mục *Sách Trong Nước*: 22 nhóm sách tiếng Việt quen thuộc, bao phủ rộng; dưới *Khoa học kỹ thuật* có Y học, Tin học, Toán học, Cơ khí, Điện - Điện tử...; dưới *Kinh tế* có Quản trị - Lãnh đạo, Marketing - Bán hàng, Tài chính - Ngân hàng...
- Các trang truyện chữ tiếng Việt (MeTruyenChu, XTruyen, MeCungTruyen, SSTruyen, TruyenHot): danh mục thể loại truyện chữ phổ biến gồm Tiên Hiệp, Kiếm Hiệp, Ngôn Tình, Đam Mỹ, Bách Hợp, Quan Trường, Võng Du, Khoa Huyễn, Hệ Thống, Huyền Huyễn, Dị Giới, Dị Năng, Quân Sự, Lịch Sử, Xuyên Không, Xuyên Nhanh, Trọng Sinh, Trinh Thám, Linh Dị, Mạt Thế, Cung Đấu, Gia Đấu, Cổ Đại, Điền Văn, Nữ Cường, Light Novel, Hài Hước, Thám Hiểm, Đô Thị, Kỳ Huyễn.

**Quyết định — bộ chủ đề chung `TEMPLATE_VI`:** lấy Fahasa làm trục chính, chuẩn hóa/hợp nhất/tách nhẹ theo BISAC/DDC thành 22 chủ đề + `Khác`, **mỗi chủ đề đều có bộ từ khóa Việt–Anh riêng** (engine tự fold dấu/hoa-thường; từ khóa thể loại truyện cụ thể không đặt trong `Văn học` để tránh tranh chấp với bộ thể loại truyện):

1. Văn học — `văn học`, `tiểu thuyết`, `truyện ngắn`, `tản văn`, `thơ`, `thi ca`, `văn học kinh điển`, `tác phẩm kinh điển`, `bút ký`, `phê bình văn học`, `literature`, `fiction`, `novel`, `poetry`, `classic`, `short story`, `essay`
2. Thiếu nhi — `thiếu nhi`, `sách thiếu nhi`, `truyện thiếu nhi`, `văn học thiếu nhi`, `nhi đồng`, `mầm non`, `mẫu giáo`, `sách tranh`, `truyện cổ tích`, `đồng dao`, `children`, `children's books`, `kids`, `picture book`, `fairy tale`
3. Manga - Comic — `manga`, `comic`, `truyện tranh`, `manhwa`, `manhua`, `graphic novel`, `anime`, `comics`
4. Kinh tế - Quản trị — `kinh tế`, `kinh doanh`, `quản trị`, `lãnh đạo`, `marketing`, `bán hàng`, `tài chính`, `ngân hàng`, `chứng khoán`, `bất động sản`, `đầu tư`, `khởi nghiệp`, `làm giàu`, `kế toán`, `kiểm toán`, `thuế`, `nhân sự`, `việc làm`, `thương mại`, `business`, `economics`, `management`, `leadership`, `finance`, `accounting`, `investment`, `sales`, `startup`, `entrepreneur`
5. Tâm lý - Kỹ năng sống — `tâm lý`, `tâm lý học`, `kỹ năng sống`, `phát triển bản thân`, `đắc nhân tâm`, `thói quen`, `giao tiếp`, `thuyết phục`, `nghị lực`, `thành công`, `hạnh phúc`, `chánh niệm`, `tự giúp`, `rèn luyện nhân cách`, `self help`, `self-help`, `psychology`, `habits`, `mindset`, `mindfulness`, `confidence`, `success`, `personal development`
6. Nuôi dạy con - Gia đình — `nuôi dạy con`, `nuôi con`, `dạy con`, `làm cha mẹ`, `cẩm nang làm cha mẹ`, `cha mẹ`, `gia đình`, `hôn nhân`, `tình mẫu tử`, `tình phụ tử`, `parenting`, `family`, `marriage`, `child care`, `baby care`
7. Giáo dục - Giáo trình (gồm giáo khoa, tham khảo, luyện thi) — `giáo dục`, `giáo trình`, `sư phạm`, `giảng dạy`, `dạy học`, `giáo khoa`, `sách giáo khoa`, `tham khảo`, `luyện thi`, `ôn thi`, `đề thi`, `bài tập`, `học tập`, `textbook`, `study guide`, `exam`, `education`, `teaching`
8. Ngoại ngữ - Từ điển — `ngoại ngữ`, `tiếng anh`, `tiếng nhật`, `tiếng hàn`, `tiếng trung`, `tiếng hoa`, `tiếng pháp`, `tiếng đức`, `tiếng tây ban nha`, `ielts`, `toeic`, `toefl`, `jlpt`, `topik`, `hsk`, `ngữ pháp`, `từ vựng`, `từ điển`, `dictionary`, `english`, `japanese`, `korean`, `chinese`, `french`, `language study`, `grammar`, `vocabulary`
9. Lịch sử - Địa lý — `lịch sử`, `địa lý`, `địa lý học`, `lịch sử việt nam`, `lịch sử thế giới`, `khảo cổ`, `cổ sử`, `history`, `geography`, `archaeology`
10. Chính trị - Pháp lý - Triết học — `chính trị`, `pháp luật`, `pháp lý`, `luật`, `hiến pháp`, `triết học`, `tư tưởng`, `mác lê nin`, `hồ chí minh`, `đảng`, `nhà nước`, `chủ nghĩa`, `politics`, `political`, `law`, `legal`, `philosophy`
11. Tôn giáo - Tâm linh (gồm phong thủy, kinh dịch) — `tôn giáo`, `tâm linh`, `phật giáo`, `phật học`, `kinh phật`, `công giáo`, `thiên chúa`, `kinh thánh`, `hồi giáo`, `kinh dịch`, `phong thủy`, `tướng số`, `religion`, `buddhism`, `christianity`, `bible`, `islam`, `spirituality`, `feng shui`
12. Khoa học - Toán học — `khoa học`, `khoa học tự nhiên`, `toán học`, `toán`, `vật lý`, `hóa học`, `sinh học`, `thiên văn`, `vũ trụ`, `địa chất`, `khí tượng`, `môi trường`, `science`, `mathematics`, `math`, `physics`, `chemistry`, `biology`, `astronomy`, `geology`, `environment`
13. Công nghệ thông tin - Lập trình — `lập trình`, `tin học`, `công nghệ thông tin`, `công nghệ phần mềm`, `python`, `java`, `javascript`, `typescript`, `rust`, `golang`, `c++`, `c#`, `sql`, `database`, `cơ sở dữ liệu`, `thuật toán`, `cấu trúc dữ liệu`, `machine learning`, `trí tuệ nhân tạo`, `chatgpt`, `gemini`, `windows`, `linux`, `máy tính`, `mạng máy tính`, `an ninh mạng`, `lập trình web`, `developer`, `programming`, `software`, `computer`, `algorithm`, `data science`, `cybersecurity`, `devops`
14. Kỹ thuật - Công nghệ — `kỹ thuật`, `công nghệ`, `cơ khí`, `điện`, `điện tử`, `tự động hóa`, `xây dựng`, `kiến trúc`, `thiết kế xây dựng`, `công nghệ thực phẩm`, `dầu khí`, `giao thông`, `engineering`, `technology`, `mechanical`, `electrical`, `electronics`, `automation`, `architecture`, `construction`, `food technology`
15. Y học - Sức khỏe — `y học`, `y khoa`, `y dược`, `dược học`, `bệnh học`, `chẩn đoán`, `điều trị`, `giải phẫu`, `sinh lý`, `dinh dưỡng`, `sức khỏe`, `chăm sóc sức khỏe`, `tâm thần`, `nha khoa`, `đông y`, `medicine`, `medical`, `health`, `nutrition`, `anatomy`, `nursing`, `disease`, `therapy`, `dental`
16. Nông nghiệp - Làm vườn - Thú nuôi — `nông nghiệp`, `nông lâm ngư nghiệp`, `làm vườn`, `trồng trọt`, `chăn nuôi`, `thú nuôi`, `thú cưng`, `cây cảnh`, `hoa lan`, `bonsai`, `nuôi chim`, `nuôi cá`, `thủy sản`, `lâm nghiệp`, `gardening`, `farming`, `pets`, `pet care`, `agriculture`, `aquaculture`
17. Nấu ăn - Nội trợ — `nấu ăn`, `ẩm thực`, `món ăn`, `công thức nấu`, `nội trợ`, `nữ công gia chánh`, `làm bánh`, `đồ uống`, `cà phê`, `pha chế`, `cooking`, `cookbook`, `recipe`, `food`, `beverage`, `baking`
18. Tiểu sử - Hồi ký — `tiểu sử`, `hồi ký`, `tự truyện`, `chân dung nhân vật`, `biography`, `autobiography`, `memoir`
19. Văn hóa - Nghệ thuật - Du lịch (gồm âm nhạc, mỹ thuật, thời trang, nhiếp ảnh) — `văn hóa`, `văn hóa học`, `nghệ thuật`, `mỹ thuật`, `hội họa`, `điêu khắc`, `nhiếp ảnh`, `thời trang`, `âm nhạc`, `du lịch`, `danh lam thắng cảnh`, `culture`, `art`, `painting`, `photography`, `fashion`, `music`, `travel`, `tourism`
20. Thể thao - Giải trí (gồm thể dục, trò chơi, sở thích) — `thể thao`, `thể dục`, `bóng đá`, `bóng rổ`, `cầu lông`, `bơi lội`, `võ thuật`, `cờ vua`, `cờ vây`, `trò chơi`, `board game`, `giải trí`, `sở thích`, `sports`, `fitness`, `football`, `soccer`, `martial arts`, `chess`, `recreation`, `hobby`, `hobbies`, `puzzle`, `humor`
21. Truyền thông - Báo chí — `truyền thông`, `báo chí`, `tạp chí`, `truyền thông đại chúng`, `journalism`, `media`, `communication`, `newspaper`, `magazine`
22. Tổng hợp - Bách khoa — `bách khoa`, `từ điển bách khoa`, `tổng hợp`, `kiến thức chung`, `encyclopedia`, `general knowledge`, `reference`, `miscellany`
23. Khác — không có từ khóa (fallback thủ công)

**Quyết định — bộ thể loại truyện `TEMPLATE_FICTION_VI`:** chủ đề cha `Thể loại truyện` (không từ khóa) + 28 chủ đề con:

1. Kiếm hiệp — võ hiệp, võ lâm, giang hồ, hiệp khách, kiếm khách, võ công, nội công, wuxia
2. Tiên hiệp — tu tiên, tu chân, tu luyện, tu đạo, luyện đan, tông môn, tiên nhân, xianxia, cultivation
3. Huyền huyễn — huyền ảo, kỳ huyễn, ma pháp, phép thuật, đấu khí, đấu kỹ, xuanhuan, fantasy
4. Khoa huyễn — khoa học viễn tưởng, viễn tưởng, tinh tế, tương lai, phi thuyền, robot, mecha, sci-fi, science fiction, cyberpunk
5. Đô thị — hiện đại, thành phố, tổng tài, đời thường, urban
6. Dị giới — dị thế, thế giới khác, dị thế đại lục, isekai, other world
7. Dị năng — siêu năng lực, siêu năng, năng lực đặc biệt, siêu anh hùng, dị năng giả, esper, superpower
8. Hệ thống — nhiệm vụ hệ thống, level up, thăng cấp, bảng nhiệm vụ, system
9. Võng du — game online, trò chơi ảo, thế giới game, e-sports, esports, thể thao điện tử, virtual reality
10. Xuyên không — xuyên việt, xuyên qua, xuyên thời gian, time travel, transmigration
11. Trọng sinh — trùng sinh, sống lại, làm lại cuộc đời, reincarnation, rebirth
12. Xuyên nhanh — nhanh xuyên, xuyên qua thế giới, quick transmigration
13. Linh dị - Kinh dị — linh dị, kinh dị, ma quái, quỷ dị, quỷ ám, hồn ma, horror, ghost, supernatural
14. Trinh thám — điều tra, phá án, suy luận, thám tử, mystery, detective, crime, thriller
15. Quân sự — quân đội, chiến tranh, quân nhân, chiến trường, military, war
16. Lịch sử — dã sử, cổ đại, triều đại, lịch sử trung hoa, historical fiction, ancient (không dùng từ đơn “lịch sử” để tránh tranh chấp với sách lịch sử thường)
17. Cung đấu - Cổ đại — hậu cung, cung đình, hoàng cung, gia đấu, trạch đấu, cổ trang
18. Quan trường — quan chức, chốn quan trường, công sở, quan tham
19. Ngôn tình — tình cảm, lãng mạn, tình yêu, sủng, ngược tâm, ngọt sủng, romance
20. Đam mỹ — boy love, bl, nam x nam, nam nhân x nam nhân
21. Bách hợp — girl love, gl, nữ x nữ
22. Light Novel — lightnovel, tiểu thuyết nhẹ, novel nhật
23. Mạt thế — tận thế, xác sống, zombie, sinh tồn, đại dịch, apocalypse, post-apocalyptic
24. Điền văn — sinh hoạt, thường ngày, nông thôn, slice of life
25. Nữ cường — nữ chính mạnh mẽ, đại nữ chủ, nữ thần, strong female lead
26. Hài hước — hài, hóm hỉnh, comedy, humor
27. Thám hiểm - Phiêu lưu — thám hiểm, phiêu lưu, mạo hiểm, adventure, exploration
28. Vô hạn lưu — vô hạn, luân hồi, infinite flow

Từ khóa mỗi chủ đề gồm cụm tiếng Việt có dấu (engine tự fold dấu) và tiếng Anh; ưu tiên cụm từ đủ nghĩa, tránh từ đơn quá chung gây gán nhầm; từ khóa thể loại cụ thể không đặt trong `Văn học` để tránh hai chủ đề tranh chấp. Danh sách tên/từ khóa được ghi rõ trong `crates/core/src/classify.rs` và giải thích nguồn trong `docs/05-classification.md`.

## 4. Cách hoạt động (Luồng phân loại và di chuyển)

1. **Gợi ý (chỉ đọc/ghi DB):** với mỗi sách/truyện, engine lấy metadata (subject/title), tên thư mục, quy tắc đã học và độ tương đồng nội dung; so khớp từ khóa của các chủ đề/thể loại theo trọng số noisy-or (subject 0.85, title 0.65, folder 0.55, rule 0.9–0.95, semantic tối đa 0.85); chủ đề điểm cao nhất là gợi ý chính, kèm mức tin cậy và lý do. Gợi ý **không di chuyển file**.
2. **Áp dụng bộ chủ đề mẫu (chỉ ghi DB):** tạo chủ đề/thể loại còn thiếu; với file chưa có chủ đề, gán chủ đề chính theo gợi ý tốt nhất và thêm thẻ phụ cho các chủ đề/thể loại khác khớp trực tiếp ở tiêu đề/mô tả; không đụng file trên đĩa, không tạo thư mục.
3. **Người dùng duyệt/sửa trong DB:** lọc theo chủ đề/thể loại (gồm cả thẻ phụ), gắn/bỏ chủ đề chính, gắn/bỏ thẻ, bỏ file/thư mục khỏi Phân loại hoặc khôi phục; tất cả chỉ đổi dữ liệu phân loại.
4. **Di chuyển file trên đĩa (bước riêng, có xem trước):** chọn sách đã có chủ đề chính, chọn thư mục đích, bấm *Xem trước di chuyển* để xem kế hoạch; chỉ sau khi bấm *Áp dụng di chuyển* và xác nhận app mới tạo thư mục đích (nếu chưa có) và đưa file vào đó, có journal và hoàn tác. Thẻ phụ không tạo thêm bản sao file và không ảnh hưởng thư mục đích (dùng chủ đề chính).

## 5. Anchored Acceptance Criteria (Tiêu chí Nghiệm thu Cốt lõi)

- **ac-1**: Bộ chủ đề mẫu Phân loại được thay bằng danh mục chuẩn tiếng Việt có căn cứ nghiên cứu (Fahasa/BISAC/DDC), gồm tên chủ đề, từ khóa Việt–Anh được fold dấu, không trùng tên sau chuẩn hóa và phủ các nhóm sách phổ biến trong thư viện cá nhân; kèm một bộ thể loại truyện riêng dưới chủ đề cha Thể loại truyện (Kiếm hiệp, Tiên hiệp, Huyền huyễn, Khoa huyễn, Đô thị, Dị giới, Dị năng, Hệ thống, Võng du, Xuyên không, Trọng sinh, Xuyên nhanh, Linh dị - Kinh dị, Trinh thám, Quân sự, Lịch sử, Cung đấu - Cổ đại, Quan trường, Ngôn tình, Đam mỹ, Bách hợp, Light Novel, Mạt thế, Điền văn, Nữ cường, Hài hước, Thám hiểm - Phiêu lưu, Vô hạn lưu).
- **ac-2**: Khi áp dụng bộ chủ đề mẫu, app tạo các chủ đề còn thiếu (gồm chủ đề cha Thể loại truyện và các con) và tự gán các sách chưa có chủ đề nào: chủ đề chính theo gợi ý tốt nhất, thẻ phụ cho các chủ đề/thể loại khác khớp trực tiếp tiêu đề/mô tả (không thêm thẻ chỉ từ tên thư mục); không ghi đè gán/thẻ hiện có, không sửa file trên đĩa, áp dụng lại không nhân đôi và trả về số chủ đề đã tạo/số sách đã gán/số thẻ đã gắn.
- **ac-3**: Người dùng có thể loại một file hoặc cả thư mục khỏi Phân loại (ẩn bền khỏi gợi ý, gom nhóm, thống kê và tự gán mẫu) mà không xóa file trên đĩa; có thể khôi phục lại trong Cài đặt/Phân loại, và quét lại không tự đưa mục đã loại trở lại.
- **ac-4**: Giao diện Phân loại có hành động tạo/áp dụng bộ mẫu kèm thông báo kết quả, hiển thị phân cấp chủ đề cha Thể loại truyện cùng các thể loại con trong danh sách lọc và ô gán, hành động loại file/thư mục khỏi Phân loại, làm mới danh sách chủ đề/gợi ý/tổng số; API, mock API, strings và các màn liên quan được đồng bộ.
- **ac-5**: Có test hồi quy Rust và UI cho bộ mẫu, gán khớp, không ghi đè, idempotent, loại/khôi phục file-thư mục và quét lại; tài liệu `docs/05-classification.md` và `docs/11-user-guide.md` cập nhật đúng hành vi; `cargo test`, `npm test`, `npm build`, `cargo fmt --check` và `tools/check_docs.py` đều pass.
- **ac-6**: Dữ liệu Phân loại không còn hiển thị trùng cùng một file do các dòng `files` cũ cùng đường dẫn (khác root hoặc khác hoa/thường); khi mở DB cũ, migration dọn một lần gộp assignment/book_meta sang dòng sống sót và xóa dòng trùng mà không đụng file trên đĩa; test hồi quy chứng minh Phân loại và nhóm trùng chỉ còn một dòng.
- **ac-7**: Một file có thể có 1 chủ đề chính (`assignments`) + nhiều thẻ thể loại phụ (`file_tags`) mà không nhân bản file; `SuggestionDto` trả `tagIds`; lọc theo chủ đề và `topicCounts` tính cả chủ đề chính lẫn thẻ phụ; gỡ gán xóa cả chính lẫn thẻ; xóa chủ đề cascade thẻ; thêm/bỏ thẻ qua API `tag_files` chỉ khi file đã có chủ đề chính; dữ liệu cũ giữ nguyên.
- **ac-8**: Giao diện hiển thị badge chủ đề chính + các thẻ phụ, cho gắn/bỏ thẻ (theo dòng hoặc hàng loạt file đã chọn), lọc theo thẻ hoạt động; mock API/API/types/strings đồng bộ; test UI xác nhận gắn/bỏ thẻ gọi đúng API và danh sách/tổng số cập nhật; hành vi di chuyển file trên đĩa vẫn là bước riêng qua xem trước + áp dụng, không tự chạy khi gán/áp dụng mẫu.

## 6. Architectural & Safety Constraints (Ràng buộc Kiến trúc & An toàn)

- **Chỉ đổi DB, không đụng đĩa khi phân loại:** mọi thao tác phân loại/loại trừ/dọn trùng chỉ ghi bảng `topics`, `assignments`, `file_tags`, `classification_exclusions`, `files`, `book_meta`; không mở/ghi/xóa đường dẫn file thật. Việc tạo thư mục đích và đưa file vào đó trên đĩa chỉ xảy ra ở luồng **Di chuyển** sau xem trước + xác nhận + journal/undo hiện có.
- **Cây chủ đề 2 cấp:** dùng cột `topics.parent_id` sẵn có; chủ đề cha `Thể loại truyện` có `keywords` rỗng nên `suggest` không bao giờ trả về cha; `apply_template` tìm/tạo cha trước rồi tạo/tìm từng con theo `(parent_id, name)` chuẩn hóa NFC/lowercase; không sửa/xóa chủ đề hiện có. UI render cha thành nhãn nhóm, con thành nút lọc và `<optgroup>`, không cho chọn cha trong bộ lọc/gán.
- **Đa thể loại:** `assignments` vẫn là chủ đề chính (PK `file_id`); bảng mới `file_tags (file_id, topic_id, created_at, PRIMARY KEY(file_id, topic_id))` lưu thẻ phụ với FK `ON DELETE CASCADE`; không có thẻ trùng chủ đề chính; không có thẻ khi chưa có chủ đề chính; `assign(topic_id=None)` xóa cả chủ đề chính lẫn thẻ; `assign(topic_id=Some(t))` xóa thẻ trùng `t`; `tag_files` thêm/bỏ thẻ theo `file_ids + topic_id + add`; `suggestions` lọc theo `topic_id` khớp chủ đề chính hoặc thẻ, `topicCounts` cộng cả hai; `clusters`/`classification_report` vẫn dựa trên chủ đề chính.
- **Tự gán đa thể loại:** refactor `classify.rs` để trả danh sách ứng viên có điểm (`suggest_matches`), `suggest` vẫn chọn ứng viên tốt nhất như cũ; khi áp dụng mẫu, chủ đề chính = ứng viên điểm cao nhất, thẻ phụ = các ứng viên khác có lý do khớp trực tiếp `title` hoặc `subject` (bỏ qua khớp chỉ từ `folder`), loại trùng chủ đề chính, chỉ áp dụng cho file chưa có assignment.
- **Migration cộng thêm:** `SCHEMA_VERSION` tăng từ 9 lên 10; trong một transaction migration v10 tạo bảng `classification_exclusions`, bảng `file_tags` và chạy hàm Rust dọn dòng `files` trùng đường dẫn; không sửa/xóa bảng khác; DB cũ tự nâng cấp khi mở.
- **Quy tắc dọn trùng:** khóa logic của file là đường dẫn sau khi thay `/` thành `\` (bỏ dấu phân cách cuối nếu có) rồi `fold_case` Unicode; chỉ gộp nhóm có từ 2 dòng trở lên. Chọn dòng sống sót theo thứ tự ưu tiên: có assignment (assignment mới nhất) > có `book_meta.notes` không rỗng > có `hash_full` > `id` nhỏ nhất. Gộp assignment còn thiếu (assignment mới nhất nếu nhiều), gộp `file_tags` không trùng (giữ tối đa một thẻ cho mỗi topic), chuyển `book_meta` nếu dòng sống sót chưa có hoặc chép notes nếu đang trống, chép hash nếu thiếu, rồi xóa dòng trùng; không gộp các đường dẫn khác nhau.
- **Lọc tập trung:** `load_ctx` (dùng bởi `suggestions`, `clusters`, `classification_report`) nạp loại trừ, chủ đề chính và thẻ phụ; bỏ qua file khớp loại trừ trước khi embed/tạo centroid; `apply_template` dùng cùng hàm lọc để không tự gán mục đã loại. File bị loại vẫn nằm trong bảng `files` và vẫn tham gia tìm trùng.
- **So khớp đường dẫn Windows:** dùng `fold_case` Unicode; file khớp khi bằng nhau sau fold; thư mục khớp chính nó hoặc cây con theo biên thư mục (`under_any`), không so chuỗi con. Khóa duy nhất lưu dạng đã fold để tránh trùng hoa/thường.
- **An toàn dữ liệu người dùng:** `apply_template` không sửa/xóa chủ đề hiện có; không ghi đè assignment/thẻ đã có; `apply_template` idempotent (gọi lại không tạo thêm chủ đề/assignment/thẻ trùng). Loại trừ không xóa assignment/thẻ cũ; khôi phục làm mục hiện lại. Dọn trùng chỉ gộp dữ liệu người dùng vào dòng sống sót, không xóa notes/assignment/thẻ nếu chỉ một dòng có.
- **Hiệu năng:** tận dụng engine `suggest`/`fold_tokens` hiện có; không thêm phụ thuộc mạng/model; `apply_template` một lượt qua danh sách file hiện có, không gọi lặp theo từng chủ đề; migration dọn trùng chỉ chạy một lần khi nâng cấp DB.
- **Tương thích API:** đổi kiểu trả về `apply_template` và thêm `tagIds` vào `SuggestionDto` phải đồng bộ `service_classify`, `src-tauri` command, `ui/src/api.ts`, `ui/src/types.ts`, `mockApi.ts`, fakes/tests; giữ nguyên tên command Tauri `apply_template`, thêm command `tag_files`, `classification_exclusions`, `exclude_file`, `exclude_folder`, `restore_classification_exclusion`.
- **Không hồi quy:** các luồng gán thủ công, gán theo thư mục, ghi nhớ tác giả/thư mục, gom cụm, báo cáo độ chính xác, xuất CSV, đổi tên/di chuyển vẫn hoạt động; các mục đã loại không xuất hiện trong các truy vấn Phân loại; di chuyển file vẫn cần xem trước và xác nhận.

## 7. Assumptions (Giả định & ảnh hưởng)

- **validated** — Bộ mẫu hiện tại có 10 chủ đề và `apply_template` chỉ tạo chủ đề khi bảng `topics` rỗng, không gán file (kiểm tra `crates/core/src/classify.rs`, `service_classify/topics.rs`, test `topics.rs`).
- **validated** — Scanner mới đã gộp dòng cha/con khi quét chồng lấn nhưng dữ liệu cũ có thể còn dòng `files` trùng cùng path (kiểm tra `scanner_roots.rs`, test `scan_hardening.rs`; chưa có bước dọn khi mở DB).
- **validated** — App chỉ chạy native Windows và đường dẫn so khớp không phân biệt hoa/thường; helper `fold_case`/`under_any` đã có trong `scanner_roots.rs`.
- **validated** — Schema `topics` đã có `parent_id`, `TopicDto` có `parentId`; `add_topic` đã hỗ trợ tạo chủ đề con; UI hiện render danh sách phẳng nên cần bổ sung nhóm cha/con. Di chuyển file hiện có `MovePanel` + planner/executor + journal/undo, chỉ chạy sau xem trước và xác nhận.
- **assumed** — Người dùng muốn “remove folder hoặc file” là ẩn khỏi Phân loại (không xóa file trên đĩa, không xóa khỏi kho quét/tìm trùng); nếu sai, cần thêm cơ chế quên khỏi kho riêng.
- **assumed** — Người dùng muốn giữ nguyên bước xem trước + xác nhận trước khi di chuyển file thật trên đĩa (không tự động di chuyển ngay khi gán/áp dụng mẫu) theo nguyên tắc an toàn của app; nếu muốn thêm nút “Phân loại + di chuyển” riêng thì làm task sau.
- **assumed** — Bộ từ khóa mẫu sẽ gán đúng cho phần lớn sách phổ biến nhưng có thể còn một số gán nhầm/sót trên kho thật 9.504 file; người dùng có thể gỡ gán/loại khỏi Phân loại, và tên/từ khóa có thể tinh chỉnh sau mà không đổi schema.
- **unknown** — Chưa truy cập trực tiếp DB người dùng để đo độ phủ từ khóa (không cần cho thiết kế; nếu cần tinh chỉnh, sẽ đo trên bản sao/do người dùng cung cấp sau khi triển khai).

## 8. Validation & Rollback

- Kiểm tra bắt buộc: `check-rust` (test classify/topics/suggestions/clusters), `check-duplicates` (test migration/scan_hardening/topics), `check-ui` (organize/clusters tests), `check-docs`, `check-ui-build`, `check-fmt`, `check-suite` (`cargo test`), `check-ui-suite` (`npm run test` trong `ui`).
- Test hồi quy chính:
  - Danh mục mẫu: đúng 23 chủ đề chung + bộ thể loại truyện có cha `Thể loại truyện` và 28 con, tên duy nhất sau NFC/lowercase (kể cả trong cùng cha), từ khóa fold không rỗng, cha không có từ khóa, fixture sách tiếng Việt/Anh khớp đúng chủ đề/thể loại, không khớp nhầm từ con (ví dụ “java” trong “javanese”), sách lịch sử/quân sự thường không bị gán nhầm vào thể loại truyện.
  - `apply_template`: tạo + gán sách khớp (title/subject/folder, có/không dấu, hoa/thường) vào chủ đề chung và thể loại con; chủ đề chính là gợi ý tốt nhất; thẻ phụ được thêm cho các chủ đề/thể loại khác khớp title/subject, không thêm thẻ nếu chỉ khớp folder; không gán chủ đề cha; không gán sách không khớp; giữ assignment/thẻ thủ công; không tạo trùng khi gọi lần hai; giữ nguyên chủ đề người dùng đã tạo (kể cả cha/con cùng tên); file trên đĩa không đổi.
  - Đa thể loại: gắn thẻ cho file đã có chủ đề chính; bỏ thẻ; không cho gắn thẻ khi chưa có chủ đề chính; không thẻ trùng chủ đề chính; `suggestions` trả `tagIds`, lọc theo thẻ và `topicCounts` cộng cả chính + thẻ; gỡ gán xóa cả thẻ; xóa chủ đề cascade thẻ; migration dọn trùng gộp thẻ không trùng.
  - Loại trừ: loại file ẩn khỏi suggestions/clusters/report và không được tự gán; loại thư mục ẩn cả cây con nhưng không ẩn thư mục anh em tên gần giống; khôi phục hiện lại; quét lại vẫn giữ loại trừ; assignment/thẻ cũ còn nguyên khi khôi phục; thao tác không đổi file trên đĩa.
  - Dọn trùng: DB schema cũ (v9) có 2 dòng `files` cùng đường dẫn (khác root/hoa-thường, có thể mang assignment/notes/thẻ ở hai dòng) mở bằng bản mới → còn 1 dòng, giữ assignment/notes/thẻ theo quy tắc ưu tiên, suggestions chỉ có 1 mục, groups/report đếm đúng, file trên đĩa nguyên vẹn; hai file khác đường dẫn không bị gộp.
  - UI: bấm dùng bộ mẫu gọi API, hiển thị thông báo số chủ đề/sách đã gán/thẻ đã gắn, reload topics + suggestions; hiển thị nhãn nhóm Thể loại truyện + các thể loại con (không có nút lọc cha 0 file) và optgroup khi gán; badge thẻ phụ, gắn/bỏ thẻ gọi API đúng và reload; bấm bỏ file/folder gọi API đúng, reload; danh sách đã loại hiển thị và khôi phục gọi API đúng.
- Rollback: các thay đổi nằm trong commit của task; migration v10 chỉ thêm bảng và dọn dữ liệu trùng theo quy tắc đã test; không có thao tác phá hủy dữ liệu file. Nếu phát hiện lỗi migration, dừng ở bước verify và sửa test/migration trước khi phát hành.

## 9. Documentation

- `docs/05-classification.md`: ghi nguồn Fahasa/BISAC/DDC và nguồn thể loại truyện; danh sách 22+Khác và 28 thể loại con; cơ chế gợi ý/áp dụng mẫu (chỉ file chưa có chủ đề, tín hiệu title/subject/folder, cha không tự gán, chủ đề chính + thẻ phụ), ngữ nghĩa loại trừ (DB-only, reversible, không xóa assignment/file), cơ chế dọn dòng `files` trùng đường dẫn khi nâng cấp DB, và nguyên tắc phân loại chỉ ghi DB còn di chuyển file là bước riêng có xem trước + xác nhận.
- `docs/11-user-guide.md`: hướng dẫn dùng bộ chủ đề mẫu và bộ thể loại truyện + gán sách khớp; cách lọc/gán theo thể loại con; gắn/bỏ thẻ thể loại phụ; cách bỏ file/thư mục khỏi Phân loại, khôi phục, lưu ý không xóa file trên đĩa; nêu rõ muốn đưa file vào thư mục trên đĩa thì dùng *Di chuyển* (xem trước rồi áp dụng); ghi chú mở app bản mới tự dọn dòng trùng cũ trong Phân loại (không cần quét lại, không đụng đĩa).
