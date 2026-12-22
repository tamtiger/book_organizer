# Nhật ký thay đổi

Định dạng theo [Keep a Changelog](https://keepachangelog.com/vi/1.1.0/). Mỗi lần hoàn tất một task, thêm mục tương ứng vào phần **Chưa phát hành** trước khi commit.

## [Chưa phát hành]

## [1.1.0] - 2026-12-22

Gom các bản 1.1.0-dev.1 đến 1.1.0-dev.8 bên dưới.

### Sửa sau review
- Đổi bộ lọc hay chủ đề ở Phân loại thì bỏ chọn hết, để không gán nhầm sách đang không hiện.
- "Nghi trùng" không còn gom các tên chung khung nhưng khác chủ đề.
- Tên chỉ thừa một số ở một bên được gom để xem; khác tập vẫn tách.
- Từ khóa như "toán", "luật", "thuế" khớp lại tên không dấu khi nằm trong cụm quen thuộc ("Toan cao cap").
- "Chọn tất cả" và xem trước đổi tên cả thư viện nhanh hơn khoảng 3 lần (đo với 4.751 sách).
- Hoàn tác "gán gợi ý" không còn xóa thẻ bạn đã tự gắn lại sau đó.
- Lịch sử đếm đúng số file của lô đổi tên có hoán đổi.
- Tên file rất dài không còn làm bảng xem trước đẩy trang cuộn ngang.
- Màn Kế hoạch chỉ đúng tên tab "Giống hệt" khi chưa chọn file nào.
- Chữ gõ thêm ở ô thư mục trong lúc đang kiểm đường dẫn không bị xóa.

### Nội bộ
- Tách module phân loại của core theo trách nhiệm, không đổi hành vi.
- Thêm test đối chiếu lệnh giữa giao diện, ứng dụng và bản mô phỏng trình duyệt; thêm `tools/e2e/ui_all.mjs` chạy mọi kịch bản trên app thật.

### Thay đổi (1.1.0-dev.8)
- Lịch sử ghi đúng "Đổi tên" hay "Di chuyển" (kể cả lô cũ), mở lô xem được từng file với đường dẫn trước, sau và trạng thái; hoàn tác hỏi xác nhận.
- Màn Quét hiện số đã làm trên tổng số và phần trăm khi băm, so nội dung và đọc metadata.
- Thư mục không tồn tại hoặc là file bị báo ngay khi thêm.
- Cài đặt gõ được thư mục ưu tiên (đường dẫn hoặc tên thư mục), không chỉ chọn bằng hộp thoại.

### Thay đổi (1.1.0-dev.7)
- Nhóm trùng, Nghi trùng và Kế hoạch gộp thành một màn "Trùng lặp" với ba chế độ xem.
- Nghi trùng không còn gộp các tập hoặc phần khác số, cũng như hai tên chỉ đổi một từ; 20 nhóm mỗi trang; xem lại và khôi phục được nhóm "Đã bỏ qua".
- Nhóm giống hệt có tên khác số tập hoặc phần được cảnh báo và không chọn sẵn bản nào để bỏ (đây là file trùng từng byte, có thể một phần đã tải nhầm).
- Sau khi áp dụng kế hoạch, không còn hiện "Bạn đã chọn giữ bản này" khi bạn chưa chọn.

### Thay đổi (1.1.0-dev.6)
- Màn Phân loại dùng bố cục ba cột: cây chủ đề (ẩn hiện được), bảng sách 100 dòng mỗi trang, khung chi tiết với lý do gợi ý và thao tác trên từng cuốn.
- Nút "Đúng" nhận gợi ý từng cuốn rồi chuyển sang cuốn kế; duyệt được bằng phím mũi tên, Tab và Enter.

### Thay đổi (1.1.0-dev.5)
- Điều hướng chia nhóm Chuẩn bị, Dọn dẹp, Hệ thống.
- Bảng xem trước di chuyển: cột tên, thư mục đang ở, thư mục đích đọc được; bỏ chọn từng dòng; lọc dòng bị chặn.
- Xem trước Di chuyển, Đổi tên và Kế hoạch phân trang 100 dòng; lựa chọn được giữ khi chuyển trang.
- Hoàn tác di chuyển xóa các thư mục rỗng do chính lô đó tạo.
- Cơ sở dữ liệu lên schema v16: bản ứng dụng cũ không mở được dữ liệu đã nâng cấp.

### Sửa (1.1.0-dev.4)
- Mở lại ứng dụng, màn Quét vẫn liệt kê thư mục và mục loại trừ của lần quét gần nhất (có nhãn khi không truy cập được), màn Nhóm trùng hiện lại các nhóm.

### Sửa (1.1.0-dev.3)
- Đổi tên: dòng lấy tên từ tiêu đề rác ("New Microsoft Excel Worksheet", "Microsoft Word - x.doc") hoặc khác xa tên đang có **không còn được chọn sẵn**, có ghi lý do, đếm riêng và lọc được.
- Hoàn tác một lô hoán đổi tên báo đúng số file; "Gỡ gán" báo "Đã gỡ gán", không còn báo "Đã gán".

### Thay đổi (1.1.0-dev.2)
- **Bộ chủ đề mẫu không còn tự gán sách.** Gợi ý chỉ được gán khi bạn bấm **Gán gợi ý cho N sách** và xác nhận; hoàn tác được. Sách ghi rõ **Tự gán** hay **Bạn gán**; gán cũ do bộ mẫu tạo được giữ và hiện là **Tự gán**.
- Độ chính xác và gợi ý "tương tự" chỉ học từ sách bạn tự gán.
- Gợi ý bớt sai: `đ` khác `d`, một từ có dấu không khớp tên không dấu ("Tra Loi" không còn là "trà"), tiêu đề rác của phần mềm văn phòng được thay bằng tên file, từ quá chung chỉ còn mức *cần xem*.
- Cơ sở dữ liệu lên schema v15 (thêm cột `batch`); bản cũ không mở được sau khi đã nâng cấp.

### Sửa (1.1.0-dev.1)
- **Xóa chủ đề, bỏ thư mục khỏi Phân loại và xóa bộ quy tắc đổi tên giờ mới thật sự hỏi trước.** Bản cũ bỏ qua câu hỏi và xóa ngay khi bấm. Hộp thoại nêu rõ đối tượng (và số sách mất liên kết khi xóa chủ đề), mặc định đứng ở **Hủy**; đổi tên chủ đề cũng dùng hộp thoại của ứng dụng.
- Sửa 9 cảnh báo `cargo clippy` có sẵn (không đổi hành vi).

### Đã xóa
- Mã nguồn spike S1 đã lưu trữ (`spikes/archive/s1-metadata`); kết quả vẫn ở `docs/spikes/s1-metadata.md`, mã còn trong lịch sử git.

### Thêm
- Lệnh Tauri `batch_cancel` và nút **Hủy** trên giao diện để dừng giữa chừng một lô áp dụng, di chuyển, đổi tên hoặc hoàn tác; các thao tác đã chạy vẫn hoàn tác được.
- Công cụ `tools/clean_build.py` dọn dung lượng build (mặc định chỉ xem trước, `--apply` để xóa; chỉ đụng vào `target/` của repo) và `tools/check_profile.py` kiểm tra hồ sơ build. Build release qua Tauri tự chạy `clean_build.py --apply` trong `beforeBuildCommand` để dọn artifact và bundle/installer cũ trước khi tạo bản mới; `clean_build.py` dọn thêm `target/debug/bundle` và `target/release/bundle`.
- `tools/check_docs.py` kiểm tra liên kết và đường dẫn trong README và `docs/`.
- Test hợp đồng giữa `ui/src/types.ts` và các DTO Rust; biến `BO_DATA_DIR` (chỉ bản debug) để smoke test không đụng cơ sở dữ liệu thật.
- Migration V9: cột `ops.started_at` và `ops.ended_at` cho nhật ký thao tác.
- Mục "Dọn dung lượng build" trong README; README viết lại theo trạng thái v1.0.
- Cài đặt `scanExtensions` (mặc định pdf, epub, mobi, azw3, djvu, chm; bật thêm txt, docx nếu cần): quét chỉ lập chỉ mục các đuôi này, nên ảnh bìa, `.opf`, `.exe` trùng nhau không còn thành nhóm trùng. Quét lại với bộ lọc hẹp hơn xóa dòng cũ khỏi cơ sở dữ liệu, không đụng file trên đĩa.
- Thư mục gốc offline (ví dụ rút ổ ngoài) không còn làm cả lần quét bị từ chối: các gốc còn lại vẫn được quét, kết quả có `offlineRoots`, cột `roots.online` được ghi, và xem trước hoặc áp dụng file thuộc gốc offline bị chặn với lý do `root_offline`.
- `Service::scan_errors` và lệnh Tauri `scan_errors` liệt kê các file lỗi khi quét (bị khóa, bị từ chối quyền, không đọc được) kèm lý do; màn hình hiển thị sẽ làm ở task giao diện.
- Trạng thái lô mới `done_with_issues` (xong nhưng có op lỗi, bỏ qua hoặc bị chặn; hoàn tác được) và `nothing_done` (không làm được gì; không hoàn tác được); Lịch sử có nhãn "Xong, có vấn đề" và "Không làm được gì". `recover` báo cả các op di chuyển đã đối soát.
- `RenameRowDto.truncated` cho biết tên mới đã bị cắt ngắn; xem trước di chuyển chặn thư mục đích dưới thư mục hệ thống Windows (`dest_system_dir`).
- Nhóm trùng: nút "Giữ bản này" trên từng bản để đổi bản giữ chỉ bằng một thao tác; bản giữ luôn có nhãn "Giữ" và lý do giữ hiển thị đúng với lựa chọn hiện tại.
- Màn Quét có tóm tắt kết quả (file, lỗi, cloud-only, liên kết, gốc offline) và nút "Xem file lỗi" liệt kê file lỗi kèm lý do; cảnh báo đường dẫn tương đối và đường dẫn đã có trong danh sách.
- Cài đặt có mục chọn định dạng quét (`scanExtensions`) và nút Thử lại khi tải cài đặt lỗi.
- Dark theme mặc định, không nháy sáng khi khởi động (`ui/public/theme-init.js` áp theme trước khi React dựng; script ngoài vì CSP của Tauri); công tắc Tối, Sáng, Theo hệ thống trong Cài đặt, lưu trong `localStorage` (khóa `bo-theme`) và tự theo `prefers-color-scheme` khi chọn "Theo hệ thống".
- Toàn bộ màu của giao diện nay là biến CSS (token) cho cả hai theme, tương phản chữ đạt WCAG AA; `--focus-ring` và chữ phụ của theme Sáng đậm hơn một chút để đạt ngưỡng này.
- Lệnh Tauri `list_roots` và `forget_root`: quên một thư mục gốc đang offline (chỉ xóa dòng trong cơ sở dữ liệu, không đụng file trên đĩa); watcher cũng cập nhật cờ `online` của gốc rút ổ.
- `bo-cli` quét theo đuôi file trong Cài đặt như giao diện; cờ `--all-extensions` để quét mọi đuôi.
- Cài đặt liệt kê các thư mục đã quét kèm trạng thái; thư mục không truy cập được có nút "Quên thư mục này" (có xác nhận, chỉ xóa dữ liệu trong ứng dụng, không xóa file trên đĩa).

### Thay đổi
- Tách `mover.rs`, `service.rs`, `service_classify.rs` thành các module con dưới 500 dòng; thu hẹp phạm vi `pub` của các module `service_*`; lưu trữ spike S1 sang `spikes/archive/s1-metadata`.
- Hồ sơ build dev dùng `debug = "line-tables-only"`: một lần build sạch của `bo_core` và `bo_app` giảm từ 1,64 GB xuống 0,84 GB.
- Ghi hash và metadata theo lô (commit mỗi 500 dòng hoặc 1 giây): `extract_pending` ở 5.000 file từ 2,82 giây xuống 0,44 giây.
- Gợi ý, báo cáo phân loại và gom cụm dùng chung bộ nhớ đệm vector embed nên không tính lại ở mỗi trang; PDF chỉ đọc từ đĩa một lần.
- Tiến trình quét bị giới hạn 20 sự kiện mỗi giây (luôn giữ sự kiện cuối).
- Cập nhật tài liệu `docs/02` đến `docs/11` cho khớp code, kể cả rủi ro mở R21 đến R24.

### Sửa
- Bấm Áp dụng đúng lúc đang quét (hoặc bị từ chối trước khi chạy) không còn khóa danh sách và buộc quét lại, nên các dấu chọn thủ công được giữ.
- Lưu Cài đặt, quét xong hoặc hoàn tác không còn dựng lại các màn đang chạy: kết quả, nút Hoàn tác và nút Hủy của Phân loại, Đổi tên và Kế hoạch được giữ; màn ẩn chỉ tải lại khi mở, nên `similar_groups` không chạy thừa.
- Nút Hoàn tác không còn hiện khi lô không làm được gì (`done = 0`); màn kết quả của Kế hoạch có nút "Kế hoạch mới" để quay lại lập kế hoạch.
- Đổi bộ lọc đuôi file không còn xóa chủ đề và ghi chú đã gán: dòng ngoài bộ lọc có dữ liệu người dùng được giữ ẩn (`status = 'filtered'`) và khôi phục khi bật lại đuôi đó rồi quét lại; dòng không có dữ liệu vẫn được dọn.
- Gộp thư mục gốc cũ không còn xóa dữ liệu khi một thư mục con đọc lỗi; tên gốc khác nhau chỉ ở hoa thường Unicode (ví dụ `D:\Đại học` và `d:\đại học`) được coi là cùng một gốc.
- Xem trước và áp dụng di chuyển tới đích chính xác cũng bị chặn ở thư mục hệ thống Windows (kể cả tên 8.3, đuôi dấu chấm, chia sẻ quản trị); hoàn tác lô bị gián đoạn hoặc bị hủy mà không còn op nào xong thì thành `nothing_done`; Hủy có hiệu lực khi đang băm bản giữ.
- `scan_errors` chỉ liệt kê lỗi của lần quét hoàn tất cuối và của gốc còn quét; kiểm tra bản sinh đôi NFC hoạt động cho đích ở gốc ổ đĩa; test quét nhiều file cùng dung lượng không còn phụ thuộc đồng hồ.
- Một lần quét mới không thể chen vào giữa lúc lần quét trước đang phát sự kiện kết thúc: `scan-progress` của lần sau không còn đến trước `scan-finished` của lần trước (lệnh quét lúc đó trả `scan_running`); áp dụng ngay sau khi nhận sự kiện kết thúc vẫn không bị từ chối.
- Chỉ lượt quét do watcher kết thúc mới giữ dấu chọn xóa của người dùng; quét thủ công hoặc lưu thay đổi luật giữ file (thư mục ưu tiên, thứ tự định dạng) áp lại lựa chọn mặc định.
- Lịch sử hiển thị lô `cancelled` ("Đã hủy giữa chừng"), cho phép hoàn tác và chỉ cảnh báo "dở dang" cho lô `interrupted`.
- Băm file không còn O(n²): cập nhật hash theo `id` và chọn nhóm trùng bằng một lượt `GROUP BY` (5.000 file từ 6,77 giây xuống 0,34 giây, kết quả hash không đổi).
- Khôi phục sau sập giữa lúc copy khác ổ và recycle nguồn ghi `failed/source_not_removed` khi bản sao đã khớp size và mtime, nên hoàn tác được; trường hợp không chắc vẫn không xóa gì.
- Bản xem trước đổi tên được lưu bền trong cơ sở dữ liệu, nên `rename_plan_changed` còn hiệu lực sau khi khởi động lại ứng dụng.
- Quét hai thư mục chồng nhau, hoặc cùng một thư mục viết `x`, `x/`, `X`, không còn nhân một file vật lý thành 2 đến 3 dòng và không còn đếm gấp dung lượng thu hồi; gốc chồng nhau từ cơ sở dữ liệu cũ được gộp sau một lần quét hoàn tất (giữ nguyên chủ đề đã gán và metadata).
- Quét lần đầu không còn chậm theo bậc hai khi nhiều file cùng dung lượng (12.000 file thử: 6.000 file cùng dung lượng từ 20,0 giây xuống 1,1 giây).
- Áp dụng xóa trùng xác minh bản giữ bằng băm toàn bộ trước khi đưa bản trùng vào Thùng rác, nên bản giữ bị sửa nội dung nhưng khôi phục cùng size và mtime không còn làm mất bản duy nhất (op bị bỏ qua với lý do `no_surviving_copy`).
- Đổi tên coi tên trùng sau chuẩn hóa NFC và không phân biệt hoa thường là xung đột (thêm hậu tố), kể cả với file sẵn có trên đĩa; chủ đề trùng theo NFC và chữ hoa Unicode (`LẬP TRÌNH` và `Lập trình`) bị từ chối với `topic_exists`.
- Đổi tên không còn bị chặn `path_too_long` khi đường dẫn mới không dài hơn đường dẫn hiện có; hoàn tác lô `interrupted` hoặc `cancelled` đánh dấu các op chưa chạy là `skipped/not_run` thay vì để treo `pending`.
- Nghi trùng: lọc theo loại rồi bấm "Không phải trùng" ở nhóm cuối của loại đó không còn để lại danh sách trống, bộ lọc tự quay về "Tất cả".
- Sau khi áp dụng hoặc hoàn tác (ở Kế hoạch hoặc Lịch sử), Nhóm trùng khóa việc đánh dấu cho đến khi quét lại, kèm nút "Đến màn Quét"; áp dụng lỗi không còn xóa lựa chọn của người dùng.
- Bấm "Bắt đầu quét" hai lần liên tiếp chỉ bắt đầu một lần quét. Rời các màn Phân loại, Đổi tên, Nghi trùng, Kế hoạch rồi quay lại giữ nguyên bộ lọc, lựa chọn và quy tắc đang soạn; rời Kế hoạch giữa lúc áp dụng không làm mất kết quả và nút Hoàn tác.
- Bố cục hẹp (dưới 900 px): Phân loại về một cột, bộ lọc xuống dòng, chip không kéo hết chiều ngang thẻ; `select` và ô đánh dấu có viền focus.
- Banner lỗi tự xóa khi đổi màn; lỗi thêm chủ đề, lưu bộ quy tắc và ô số của Cài đặt hiện cạnh ô gây lỗi; Enter thêm chủ đề và lưu bộ quy tắc.
- Sau khi xác nhận hoặc hoàn tác, focus chuyển tới kết quả và kết quả nằm trong vùng `role=status` cho trình đọc màn hình; nút xác nhận nêu rõ hành động.
- Đổi tên: không báo lỗi quy tắc trống trước khi người dùng nhập, giữ xem trước cũ (mờ) khi quy tắc sai, ô Bước cho phép rỗng tạm; thông báo "Đã gán" tự mất; nút Xuất CSV nằm cạnh tiêu đề Nhóm trùng.
- Thư mục không đọc được chỉ khiến giữ lại các dòng nằm dưới nó; file đã xóa ở nơi khác trong cùng root vẫn được dọn.
- Hủy hoàn tác khi chưa khôi phục file nào không đổi lô thành `partially_undone`; lô bị người dùng hủy có trạng thái riêng `cancelled` (thay vì `interrupted`), hoàn tác được như lô thường.
- Đích di chuyển có khoảng trắng đầu/cuối được kiểm tra và dùng cùng một giá trị đã cắt.
- Quét gặp thư mục không đọc được không còn xóa dòng catalog, metadata và phân loại của cả root.
- Hoàn tác và khôi phục việc xóa khôi phục đúng mục Thùng rác của chính thao tác, không nhầm file cùng tên và cùng dung lượng bị xóa ngoài ứng dụng.
- Hoàn tác xử lý được bản sao mồ côi khi di chuyển liên ổ không recycle được nguồn.
- Áp dụng đổi tên từ chối kế hoạch khác bản đã xem trước (`rename_plan_changed`), và giao diện tự xem trước lại sau lỗi này.
- Kiểm tra đích khi di chuyển tới đường dẫn tùy ý; không còn nuốt lỗi SQLite thành "file không rõ" hoặc tên rỗng; dọn file tạm khi xuất CSV lỗi.
- Sự kiện kết thúc quét được phát sau khi cờ bận đã xóa; thread quét panic vẫn báo `scan_panicked`; lệnh `scan_start` không còn chặn luồng giao diện.
- Quét do watcher không còn đặt lại lựa chọn xóa của người dùng; kế hoạch di chuyển cũ không còn áp dụng sau khi đổi danh sách; hàng bị ẩn không còn bị đổi tên ngầm.
- Cài đặt không gửi `NaN`; phản hồi không theo thứ tự không ghi đè danh sách mới; chặn bấm đúp hoàn tác; không còn màn hình trắng khi khởi động lỗi.
- Hộp thoại xác nhận có focus trap và phím Escape; checkbox nhóm trùng có tên truy cập phân biệt; mọi chuỗi tiếng Việt nằm trong `ui/src/strings.ts`.

## [1.0.0] - 2026-12-14

### Thêm
- Phát hành v1.0: trình cài đặt NSIS cài theo người dùng (chưa ký số, chưa tự cập nhật), tối ưu hiệu năng kho 50.000 sách, tài liệu hướng dẫn sử dụng (`docs/11-user-guide.md`).

Các phiên bản v0.1 đến v0.5 (quét và tìm trùng, xóa qua Thùng rác có hoàn tác, nghi trùng, metadata và phân loại, di chuyển và đổi tên có xem trước, gợi ý theo nội dung và gom cụm, theo dõi thư mục, xuất CSV) được mô tả ở `docs/07-roadmap.md`.
