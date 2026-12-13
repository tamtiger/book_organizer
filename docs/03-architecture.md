# 03. Kiến trúc (đề xuất)

## Lựa chọn stack
| Phương án | Ưu | Nhược |
|---|---|---|
| **Tauri (Rust lõi + React/TS UI)** | Nhẹ, quét và hash rất nhanh, bảo mật tốt | Cần viết Rust; thư viện Rust đọc MOBI/AZW3/DJVU/CHM còn yếu; Win10 cần WebView2 |
| Electron + TypeScript | Nhanh ra bản chạy, nhiều thư viện | Nặng, hash file lớn chậm hơn |
| .NET (WinUI/WPF) | Tích hợp Windows tốt (file ID, Recycle Bin, cloud attributes) | Khác stack web quen thuộc |

**Đề xuất: Tauri**, kèm **spike S1** trước khi cam kết (xem tài liệu 07): chứng minh đọc được metadata các định dạng trong ma trận ở tài liệu 09. Nếu S1 thất bại với định dạng quan trọng, chuyển phần metadata sang tiến trình phụ (sidecar) hoặc đổi sang Electron/.NET. Lõi tách module rõ ràng để đổi được. Trình cài đặt Tauri đi kèm WebView2 bootstrapper cho Win10. **Kết quả S1: đã xác nhận Tauri** (`docs/spikes/s1-metadata.md`: EPUB/PDF/MOBI/AZW3 đọc được bằng thư viện thuần Rust, 99–100% trên file thật). Quyết định ghi ở tài liệu 08.

## Sơ đồ module

```
UI (React + TS)
   │  IPC (command / event)
Core service (Rust)
 ├─ scanner        duyệt thư mục, lọc, file ID, phát hiện cloud-only/hardlink
 ├─ hasher         size → hash đầu/cuối → hash toàn bộ (BLAKE3)
 ├─ metadata       đọc metadata theo ma trận định dạng (tài liệu 09)
 ├─ dedupe         gom nhóm trùng (có blocking), chấm điểm, chọn bản giữ
 ├─ classifier     quy tắc + metadata + embeddings local (+ cloud tùy chọn)
 ├─ planner        thuần: sinh kế hoạch, phát hiện xung đột, lưu điều kiện tiên quyết
 ├─ executor       thực thi kế hoạch qua journal, Thùng rác, hoàn tác
 └─ store          SQLite (cache, kết quả, nhật ký, cấu hình, migration)
```

## Luồng dữ liệu
1. `scanner` liệt kê file → ghi vào `files` (bỏ qua file không đổi nhờ cache theo file ID).
2. `hasher` tính hash theo phễu; `metadata` trích thông tin song song.
3. `dedupe` đọc `files` + `hashes` → tạo `dup_groups`.
4. `classifier` đọc metadata/nội dung → tạo `suggestions` kèm điểm tin cậy.
5. Người dùng duyệt → `planner` tạo `plan` → `executor` thực thi qua journal và ghi `operations`.
6. Sau khi thực thi, `executor` cập nhật `files.path` trong DB để phản ánh vị trí mới.

## Mô hình dữ liệu (SQLite, rút gọn)
- `scan_runs(id, started_at, finished_at, roots, status)`
- `files(id, scan_run_last, volume_id, file_id, path, size, mtime, ext, hash_head, hash_tail, hash_full, link_count, flags[cloud_only|locked|empty], error_reason, status)`
- `book_meta(file_id, title, author, isbn, year, edition, subjects, lang, source)`
- `dup_groups(id, kind[exact|same_book|name|size], score)` và `dup_members(group_id, file_id, keep, keep_reason)`
- `topics(id, parent_id, name)` và `suggestions(file_id, topic_id, confidence, signals_json, reason)`
- `learned_rules(id, match_type, match_value, topic_id, created_at)`
- `exclusions(id, glob, scope)`
- `plans(id, created_at, status)` và `operations(id, plan_id, seq, type[move|rename|recycle], src, dst, pre_size, pre_mtime, status[pending|in_progress|done|failed|undone|skipped], undo_info, error)`
- `rename_rulesets(id, name, rules_json, created_at)`
- `settings(key, value)` và `schema_version`

## Quyết định thiết kế chính
- **Pipeline có thể tiếp tục**: mỗi bước ghi trạng thái, sập giữa chừng thì chạy lại từ chỗ dừng.
- **Hash chỉ khi cần**: file có dung lượng duy nhất thì không bao giờ phải hash.
- **Executor tách khỏi planner**: planner thuần (không đụng đĩa), dễ test.
- **Hoàn tác dựa vào nhật ký** (src ↔ dst), không dựa vào snapshot.
- **Giới hạn song song theo loại ổ** (HDD thấp hơn SSD) để tránh quá tải đọc.
- **Đổi tên hàng loạt là một bộ quy tắc thuần** (hàm từ metadata/tên hiện tại → tên mới) chạy trong `planner`; kết quả là các `operations` loại `rename` như mọi thao tác khác, nên có xem trước, journal và hoàn tác. Rename trên cùng thư mục là nguyên tử. Hoán đổi tên giữa hai file (A→B, B→A) và chuỗi phụ thuộc được xử lý bằng tên trung gian tạm.
- **Phân loại không đụng file cho tới khi Áp dụng**: kết quả là đề xuất trong DB; chỉ bước Áp dụng (sau xem trước) mới di chuyển, qua planner/executor/journal.

## Thực thi và hoàn tác
- **Write-ahead**: mỗi thao tác ghi `pending` vào `operations` (kèm `undo_info`) **trước** khi chạm đĩa, rồi `in_progress` → `done`.
- **Cùng ổ**: dùng rename nguyên tử.
- **Khác ổ**: copy sang tên tạm ở đích → kiểm tra hash → rename thành tên đích → mới đưa nguồn vào Thùng rác. Sập giữa chừng: lần khởi động sau quét journal, thao tác `in_progress` được kiểm tra trạng thái thực tế rồi tiếp tục hoặc rollback; file tạm mồ côi được dọn.
- **Điều kiện tiên quyết**: trước mỗi thao tác kiểm tra nguồn còn (size, mtime) như `pre_size`/`pre_mtime`; khác thì `skipped`.
- **Hoàn tác từng thao tác**: chỉ thực hiện khi đích còn nguyên (size/mtime/hash như lúc ghi) và nguồn cũ chưa bị chiếm. Nếu không: `skipped` kèm lý do, không ghi đè bất cứ thứ gì. Hoàn tác theo thứ tự ngược `seq`.
- **Xóa = Thùng rác Windows**: dùng IFileOperation với `FOFX_RECYCLEONDELETE` để thất bại thay vì xóa vĩnh viễn. Trước khi lập kế hoạch kiểm tra khả năng vào Thùng rác (ổ có Thùng rác không, file có vượt giới hạn không); mục không đảm bảo được bị chặn (FR-15). Journal ghi đường dẫn gốc, size, hash và thời điểm xóa để tìm lại trong Thùng rác.
- **Hoàn tác xóa (best effort)**: tìm mục trong Thùng rác khớp đường dẫn gốc + size + thời điểm rồi khôi phục qua shell API (verb `undelete`). Nếu người dùng đã dọn Thùng rác hoặc mục không còn: đánh dấu `skipped` với lý do "không còn trong Thùng rác", không báo thành công giả. UI nói rõ hoàn tác xóa chỉ khả thi khi Thùng rác chưa bị dọn.
- Sau mỗi lô: cập nhật `files.path`, đánh dấu nhóm trùng liên quan là đã xử lý.

## Phát hiện thay đổi và cache
- Khóa nhận dạng: (volume_id, file_id NTFS). Di chuyển/đổi tên trong cùng ổ giữ file ID nên không hash lại. Ổ không có file ID (một số ổ mạng/FAT): dự phòng theo đường dẫn.
- `link_count > 1` đánh dấu hardlink.

## Kiểm thử
- Unit test: chuẩn hóa tên, blocking và so khớp gần đúng, planner, xử lý xung đột, máy trạng thái journal.
- Test tích hợp trên fixture tổng hợp (tài liệu 09): file trùng, Unicode, đường dẫn dài, file khóa, hardlink, file rỗng, placeholder cloud giả lập.
- Test hoàn tác: so sánh cây thư mục và hash trước/sau.
- Test sập giữa chừng: tiêm lỗi (fault injection) ở từng bước của executor.
