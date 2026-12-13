# Spike S3: ổ external và pCloud Sync trên máy thật

Mã nguồn: `spikes/s3-drives/src/probe.py` (chỉ đọc) và test `spikes/s3-drives/tests/test_probe.py` (11 test). Báo cáo của `probe` chỉ có số liệu tổng hợp: không in tên file hay đường dẫn.

## Phương pháp
- Chạy `probe.py` trên ổ external của người dùng (ổ `E:`, HDD cắm USB, NTFS): thông tin volume, cấu hình và truy vấn Thùng rác, file ID, mẫu tối đa 500 file (thuộc tính offline/recall/reparse/hardlink), đọc thử 64 KB đầu của 5 file, và so tốc độ đọc 1 luồng với 4 luồng (6 file mỗi lần, 8 MB mỗi file, hai tập file khác nhau).
- Không ghi, tạo, đổi tên hay xóa gì trên ổ (test kiểm tra mã nguồn không có lệnh ghi hoặc xóa, và cây thư mục thử không đổi sau khi quét).
- Thông tin loại đĩa lấy bằng `Get-PhysicalDisk`.

## Kết quả trên ổ external (một lần đo)
| Hạng mục | Kết quả |
|---|---|
| Loại đĩa (Windows) | `BusType` USB, `MediaType` **Unspecified** (cầu nối USB không cho biết HDD hay SSD); `GetDriveType` báo **fixed**, không phải removable |
| Hệ thống file | NTFS; hỗ trợ file ID, hardlink, reparse point |
| File ID | Có và ổn định giữa hai lần đọc |
| Thùng rác | Thư mục `$RECYCLE.BIN` có trên ổ; `NukeOnDelete = 0` (không xóa thẳng); dung lượng tối đa khoảng 188 GB; truy vấn Thùng rác thành công |
| Mẫu 500 file | 0 file offline/recall/reparse/sparse/hardlink; 156 file từ 4 MB trở lên; file lớn nhất khoảng 9,5 GB |
| Đọc 64 KB đầu | 5 file: thuộc tính và kích thước cấp phát **không đổi**; trung bình 32 ms mỗi file |
| Đọc song song | **1 luồng: 68 MB/s; 4 luồng: 37 MB/s** (tỷ lệ 0,54): đọc song song làm chậm ổ gần một nửa |

Hạn chế của số đo: một lần đo, 6 file mỗi lần, tập file khác nhau giữa hai lần; cache hệ điều hành có thể làm số liệu lệch. Chưa thử đọc ngẫu nhiên và các kiểu tải khác.

## Chưa kiểm chứng
- **pCloud Sync/Drive:** người dùng chọn bỏ qua trong spike này. Mọi giả định ở tài liệu 10 về pCloud (file ID, thuộc tính offline, đọc 64 KB đầu có tải cả file không, hành vi khi xóa/di chuyển) vẫn là giả định.
- **Xóa thật vào Thùng rác trên ổ external:** spike chỉ đọc cấu hình và truy vấn Thùng rác, không xóa thử một file vì sẽ phải ghi lên ổ của người dùng. Cấu hình cho thấy sẽ vào Thùng rác, nhưng cần một lần thử có sự đồng ý của người dùng ở v0.1.
- Ổ mạng và ổ FAT/exFAT chưa được thử.

## Conclusion
1. **Thùng rác có vẻ dùng được trên ổ external** của người dùng (cấu hình cho phép, `NukeOnDelete = 0`, truy vấn thành công), nên FR-15 (xóa vào Thùng rác, chặn khi không đảm bảo) khả thi cho ổ này. Vẫn cần xác nhận bằng một lần xóa thử có đồng ý của người dùng, và phải kiểm tra từng ổ lúc chạy.
2. **Đọc song song làm chậm HDD external** (4 luồng chỉ còn 0,54 so với 1 luồng), xác nhận quy tắc "1 luồng đọc cho ổ xoay" ở tài liệu 10.
3. **Không phát hiện được HDD bằng cách thông thường** trên ổ này: `MediaType` là Unspecified và Windows báo `fixed`. Không được dựa vào `DriveType` hay `MediaType`. Đề xuất: coi ổ qua USB là chậm (1 luồng) theo mặc định, cho người dùng đổi, và cân nhắc đo tốc độ nhanh lúc bắt đầu quét để tự chọn.
4. File ID NTFS hoạt động trên ổ external, nên cache theo file ID (FR-3) khả thi ở đây.
5. **pCloud chưa kiểm chứng**: tài liệu 10 giữ nguyên phần pCloud là giả định; cần chạy lại `probe.py` với đường dẫn thư mục pCloud Sync khi có.
