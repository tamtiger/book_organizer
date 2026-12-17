# Spike S1: đọc metadata, phát hiện PDF scan, thumbnail

Mã nguồn: `spikes/archive/s1-metadata/` (đã lưu trữ) (thư viện `s1_metadata` và chương trình `probe`). Kiểm thử: `cargo test --manifest-path spikes/archive/s1-metadata/Cargo.toml` (8 test với file tổng hợp).

## Phương pháp
- Thư viện Rust (đều thuần Rust, không cần DLL ngoài): `zip` + `roxmltree` (EPUB), `lopdf` (PDF), `mobi` (MOBI/AZW3), `image` (thumbnail). DJVU và CHM chỉ nhận diện bằng magic bytes.
- `probe` chạy **chỉ đọc** trên kho thật của người dùng (ổ E: và D:, bỏ qua thư mục hệ thống), tối đa 100 file mỗi định dạng, giới hạn 150 giây quét thư mục, bỏ qua file lớn hơn 300 MB. Chỉ in số liệu tổng hợp, không in tên file, tiêu đề hay tác giả.
- Máy: Windows 11, Rust 1.100.1 (MSVC), bản release. Kho được quét khoảng 829.000 mục thư mục.

## Kết quả trên file thật (mẫu 100 file mỗi định dạng)

| Định dạng | Số file | Đọc được | Có tiêu đề | Có tác giả | Có ISBN | Có subject | Thời gian TB / lớn nhất | Ghi chú |
|---|---|---|---|---|---|---|---|---|
| PDF | 100 | 99 | 49 | 58 | 0 | 5 | 220 ms / 3,1 s | 1 lỗi đọc metadata; 6 file mã hóa/DRM; kích thước TB 9,7 MB, lớn nhất 161 MB |
| EPUB | 100 | 100 | 100 | 93 | 11 | 28 | 37 ms / 101 ms | 5 file bị nhận nhầm khi nhận diện magic (xem rủi ro) |
| MOBI | 100 | 100 | 100 | 100 | 0 | không có | 44 ms / 162 ms | không có file DRM trong mẫu |
| AZW3 | 100 | 100 | 100 | 100 | 1 | không có | 42 ms / 254 ms | không có file DRM trong mẫu |
| CHM | 100 | (magic) | n/a | n/a | n/a | n/a | 0 ms | chỉ nhận diện, chưa phân tích bên trong |
| DJVU | 4 | (magic) | n/a | n/a | n/a | n/a | 0 ms | chỉ tìm thấy 4 file trong thời gian quét |

PDF scan và thumbnail (mẫu PDF):
- **45 trong 100 PDF là scan** (trang đầu gần như không có chữ và có ảnh). Khớp với nhận định của người dùng rằng kho có nhiều PDF scan.
- Thumbnail trích từ ảnh nhúng ở trang đầu: **43 trong 45 thành công**. 2 lỗi: ảnh 4 bit mỗi thành phần và một bộ lọc ảnh chưa hỗ trợ (cần thêm bộ giải mã, ví dụ CCITT/JBIG2).
- Trang PDF có text (55 file) không có ảnh nhúng để lấy: thumbnail cần bộ dựng trang (ví dụ pdfium, có DLL), chưa thử trong spike này.

Quy ước: "Có ISBN" tính sau khi chuẩn hóa và chỉ nhận chuỗi 10 hoặc 13 chữ số.

## Phát hiện quan trọng
1. **ISBN gần như không dùng được làm tín hiệu chính.** Chỉ 11% EPUB, 1% AZW3 và 0% PDF/MOBI có ISBN. Tầng "cùng sách" của phát hiện trùng nên dựa vào **tiêu đề + tác giả chuẩn hóa**; ISBN chỉ là tín hiệu phụ khi có.
2. **Tác giả/tiêu đề trong PDF thiếu nhiều** (tiêu đề 49%, tác giả 58%). Phân loại PDF phải dựa nhiều vào tên file/thư mục, đúng như giả định hiện tại.
3. **MOBI/AZW3 và EPUB đọc rất tốt** (100% đọc được, gần như đủ tiêu đề và tác giả), và nhanh (dưới 50 ms/file).
4. **PDF tốn thời gian nhất**: `Document::load` nạp cả file vào RAM; file 161 MB mất tới 3 giây. Cần giới hạn kích thước hoặc đọc theo bộ lọc khi quét kho lớn; với metadata thuần túy dùng `load_metadata` (không nạp cả file). Việc phát hiện scan cần đọc trang đầu nên vẫn nạp file.
5. `mobi` có thể panic với file hỏng: đã bọc `catch_unwind`; cần giữ khi tích hợp.

## Rủi ro và hạn chế
- Mẫu chỉ 100 file mỗi định dạng, chọn theo thứ tự duyệt thư mục (không ngẫu nhiên): số liệu mang tính chỉ báo, không phải thống kê chính xác. DJVU chỉ có 4 mẫu, CHM chưa phân tích bên trong.
- Nhận diện magic của EPUB còn lỏng (5 file sai): cần nhận diện theo cấu trúc zip thay vì tìm chữ `mimetype` ở đầu file.
- Chưa đo RAM đỉnh, mới đo thời gian. Chưa thử PDF mã hóa có mật khẩu, PDF hỏng nặng, ảnh scan JBIG2/CCITT.
- Chưa đánh giá đọc văn bản (để phân loại bằng nội dung) cho MOBI/AZW3/CHM.

## Conclusion
**Giữ Tauri (Rust).** Không cần tiến trình phụ (sidecar) hay đổi stack: EPUB, PDF, MOBI và AZW3 đọc được bằng thư viện thuần Rust với tỷ lệ thành công 99–100% trên file thật. DJVU và CHM chỉ cần nhận diện định dạng, vì v1 dựa vào tên file/thư mục cho hai định dạng này (như ma trận ở tài liệu 09). Cập nhật đã áp dụng: ma trận ở tài liệu 09, và tài liệu 04/08 ghi nhận phát hiện về ISBN.

Việc cần làm tiếp (không chặn v0.1):
- Bổ sung bộ giải mã ảnh cho các scan còn thiếu (CCITT/JBIG2, 4 bit).
- Chọn bộ dựng trang cho thumbnail PDF có text (pdfium) khi tới v0.3, hoặc chỉ cần thumbnail cho PDF scan và thiếu metadata.
- Nhận diện EPUB bằng cấu trúc zip; giới hạn RAM/kích thước khi nạp PDF.
