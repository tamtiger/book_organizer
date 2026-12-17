# 10. Nhiều ổ đĩa, HDD external và pCloud

Người dùng chỉ định thư mục ở nhiều ổ khác nhau, gồm ổ nội bộ, HDD external (USB) và pCloud. Tài liệu này gom các quy định riêng cho tình huống đó.

> **Trạng thái ở v1.0**: nhiều thư mục gốc trên nhiều ổ, nhận diện ổ theo `volume_id`, tìm trùng xuyên ổ, di chuyển khác ổ bằng copy-verify, Thùng rác theo ổ và phát hiện file cloud-only (không đọc nội dung) **đã có**. Phần pCloud (mục "pCloud" và các quy định 3, 5 đến 8) là thiết kế: app chưa nhận diện pCloud riêng, chưa cảnh báo khi thêm cả hai kiểu, chưa có "tải để phân tích" hay nhãn pCloud trong kế hoạch, và **hành vi pCloud thật chưa được kiểm chứng** (spike S3 mới đo ổ external, xem `docs/spikes/s3-drives-pcloud.md`). Nên thử trên một thư mục nhỏ trước.

## Nhận diện ổ đĩa
- Mỗi thư mục gốc lưu `volume_id` (volume GUID/serial), kèm chữ ổ hiện tại chỉ để hiển thị. Ổ external hay đổi chữ cái giữa các lần cắm; nếu theo chữ ổ thì cache và nhật ký sẽ sai.
- Ổ ngoại tuyến (rút ra, hoặc ổ mạng không kết nối): đánh dấu "ngoại tuyến". File thuộc ổ đó **không** bị coi là đã xóa và không bị xóa khỏi DB. Các thao tác liên quan bị chặn cho tới khi ổ trở lại.
- Mất ổ giữa lúc quét hoặc áp dụng: tạm dừng, thông báo, cho tiếp tục khi ổ quay lại; journal cho phép tiếp tục hoặc hoàn tác an toàn.

## HDD external (USB)
- HDD quay chậm, nhất là khi đọc song song: mặc định **1 luồng đọc** (spike S3 đo HDD external: 1 luồng 68 MB/s, 4 luồng 37 MB/s, tức chậm gần một nửa). **Không phát hiện được HDD qua `MediaType` hay `DriveType`** (ổ USB báo Unspecified và `fixed`): coi ổ qua USB là chậm theo mặc định, cho người dùng chỉnh, có thể đo nhanh lúc bắt đầu quét. Tối ưu đọc tuần tự (sắp xếp theo vị trí/đường dẫn).
- Hash đầu/cuối trước, hash toàn bộ sau nhờ phễu để giảm lượng đọc.
- Cache theo file ID giúp lần quét sau nhanh; ổ FAT/exFAT có thể không có file ID ổn định → dự phòng theo (đường dẫn, size, mtime).
- Thùng rác của ổ external nằm trên chính ổ (`$RECYCLE.BIN`), nên cắm sang máy khác vẫn thấy; nhưng hoàn tác trong app cần ổ đang gắn. Kiểm tra từng ổ có hỗ trợ Thùng rác trước khi cho xóa. Spike S3: ổ external của người dùng có Thùng rác bật (`NukeOnDelete = 0`, tối đa khoảng 188 GB, truy vấn thành công); chưa xóa thử thật (cần người dùng đồng ý, làm ở v0.1).
- Cảnh báo trước khi rút ổ khi còn lô đang áp dụng.
- Chỉ số hiệu năng ở tài liệu 01 không cam kết cho HDD; đo và công bố riêng (benchmark ở tài liệu 09).

## Tìm trùng và áp dụng xuyên ổ
- Tìm trùng so toàn bộ các ổ đang trực tuyến. Một nhóm trùng có thể gồm file ở nhiều ổ.
- Quy tắc giữ bản có thể ưu tiên theo ổ ("thư mục ưu tiên" có thể là một ổ hoặc thư mục).
- Xóa một bản trùng: file vào Thùng rác **của ổ chứa nó**. Ổ không có Thùng rác (ổ mạng, một số ổ external) → mục bị chặn xóa, không bao giờ xóa vĩnh viễn (FR-15).
- Dung lượng "có thể thu hồi" tính theo từng ổ để người dùng biết ổ nào được giải phóng.
- **Di chuyển khác ổ** (ví dụ sắp xếp sách từ ổ A sang thư viện ở ổ B) dùng copy → kiểm hash → mới xử lý nguồn (xem tài liệu 03). Thao tác này chậm trên HDD/USB; kế hoạch hiển thị tổng dung lượng và ước lượng thời gian, và nên cảnh báo khi bước đích là ổ chậm.

## pCloud
pCloud có hai kiểu dùng, hành vi khác nhau:

| | pCloud Drive (ổ ảo, thường `P:`) | pCloud Sync (thư mục thật được đồng bộ) |
|---|---|---|
| Bản chất | Ổ ảo; file tải theo yêu cầu khi mở/đọc | Thư mục thường trên ổ máy; pCloud đồng bộ nền |
| Rủi ro khi quét | Hash toàn bộ **kích hoạt tải file về**, rất chậm và tốn dung lượng/băng thông | Ít rủi ro đọc; nhưng thay đổi hàng loạt kích hoạt đồng bộ hàng loạt |
| File ID NTFS | Thường không ổn định/không có | Có (ổ NTFS thật) |
| Thùng rác | Xóa trên ổ ảo có thể không qua Thùng rác Windows → mục bị chặn xóa nếu không xác nhận được | Xóa cục bộ vào Thùng rác Windows, pCloud đồng bộ thành xóa trên cloud (vào thùng rác pCloud) |

Quy định:
1. **Mặc định không đọc nội dung file chưa tải về máy** trên pCloud Drive. Chỉ liệt kê tên, dung lượng, ngày sửa; hash chỉ với file đã có sẵn trên máy.
2. Với file chưa tải: chỉ làm được nghi trùng theo tên/dung lượng và phân loại theo tên file/thư mục. **Không bao giờ coi là trùng chắc chắn** nếu chưa hash nội dung.
3. Tùy chọn "tải để phân tích" theo từng thư mục/lô, có cảnh báo tổng dung lượng và băng thông, có thể hủy; file tải xong được hash rồi có thể giải phóng cache theo cài đặt của pCloud.
4. **Xóa trong thư mục pCloud Sync**: xóa cục bộ vào Thùng rác Windows → pCloud đồng bộ, file chuyển vào thùng rác của pCloud (thời hạn giữ theo gói pCloud của bạn, hai thùng rác độc lập). Hoàn tác trong app khôi phục từ Thùng rác Windows; pCloud sau đó đồng bộ lại file. Nếu bạn đã dọn Thùng rác Windows nhưng thùng rác pCloud còn, app không khôi phục được; cần khôi phục thủ công trên pCloud. UI nói rõ điều này.
5. **Di chuyển trong pCloud Sync**: đổi tên/di chuyển trong cùng thư mục gốc đồng bộ chỉ là thao tác rename trên cloud (nhẹ); di chuyển **giữa thư mục pCloud và ngoài pCloud** là xóa trên cloud + tải lên mới (nặng, tốn băng thông, tốn thời gian). Kế hoạch gắn nhãn các mục kiểu này và hiển thị tổng dung lượng sẽ phải tải lên/xóa trên cloud.
6. **Selective Sync theo thư mục**: người dùng chỉ đồng bộ một số thư mục lên pCloud. Một thư mục nằm trong vùng đồng bộ thì xóa/di chuyển trong đó lan lên cloud; ngoài vùng đồng bộ thì không. Kế hoạch hiển thị mục nào nằm trong vùng pCloud (biểu tượng/nhãn) để người dùng biết thao tác nào sẽ lan lên cloud. Di chuyển từ thư mục ngoài đồng bộ vào thư mục đồng bộ sẽ tải lên pCloud (tốn băng thông và dung lượng tài khoản).
7. Di chuyển/xóa hàng loạt trong pCloud sẽ kích hoạt đồng bộ nhiều file: hiển thị số file và dung lượng, cho chia lô nhỏ, và giới hạn tốc độ thao tác (throttle) để không làm pCloud quá tải.
8. Phát hiện thư mục pCloud qua đường dẫn mặc định, thuộc tính file offline/recall, và cho người dùng đánh dấu thủ công "đây là thư mục pCloud".
9. Không gọi API/cloud của pCloud; app chỉ làm việc với hệ thống file cục bộ. Không gửi dữ liệu ra ngoài (NFR-3).
10. Spike S3 (trước v0.1): xác minh hành vi pCloud Drive thực tế trên máy của bạn: file ID, thuộc tính offline, tốc độ đọc, hành vi khi đọc 64 KB đầu có tải nguyên file không.

## Quyết định về pCloud (đã chốt)
- Người dùng dùng **pCloud Sync theo từng thư mục** (Selective Sync); pCloud đồng bộ với file local, không phải bản sao lưu riêng. Xóa cục bộ lan sang cloud.
- Một file có bản local và bản cloud là **cùng một file**, không phải trùng.
- Không thêm đồng thời thư mục pCloud Sync và ổ ảo pCloud Drive (`P:`) của cùng tài khoản: app sẽ thấy cùng file hai lần. App cảnh báo khi phát hiện cả hai.
