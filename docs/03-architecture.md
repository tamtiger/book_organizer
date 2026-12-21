# 03. Kiến trúc

## Lựa chọn stack
| Phương án | Ưu | Nhược |
|---|---|---|
| **Tauri (Rust lõi + React/TS UI)** | Nhẹ, quét và hash rất nhanh, bảo mật tốt | Cần viết Rust; thư viện Rust đọc MOBI/AZW3/DJVU/CHM còn yếu; Win10 cần WebView2 |
| Electron + TypeScript | Nhanh ra bản chạy, nhiều thư viện | Nặng, hash file lớn chậm hơn |
| .NET (WinUI/WPF) | Tích hợp Windows tốt (file ID, Recycle Bin, cloud attributes) | Khác stack web quen thuộc |

**Đề xuất: Tauri**, kèm **spike S1** trước khi cam kết (xem tài liệu 07): chứng minh đọc được metadata các định dạng trong ma trận ở tài liệu 09. Nếu S1 thất bại với định dạng quan trọng, chuyển phần metadata sang tiến trình phụ (sidecar) hoặc đổi sang Electron/.NET. Lõi tách module rõ ràng để đổi được. Trình cài đặt Tauri (NSIS) tự tải WebView2 nếu máy thiếu. **Kết quả S1: đã xác nhận Tauri** (`docs/spikes/s1-metadata.md`: EPUB/PDF/MOBI/AZW3 đọc được bằng thư viện thuần Rust, 99–100% trên file thật). Quyết định ghi ở tài liệu 08.

## Sơ đồ module

Workspace Cargo có hai crate: `crates/core` (`bo_core`, lõi, không phụ thuộc Tauri) và `src-tauri` (`bo_app`, vỏ Tauri). Giao diện React + TypeScript nằm ở `ui/` và nói chuyện với `bo_app` qua IPC.

```
UI (React + TS, ui/src)
   │  IPC: command (invoke) và event (scan-progress / scan-finished / scan-failed)
bo_app (src-tauri/src: lib.rs = lệnh + sự kiện, core.rs = trạng thái quét và khóa ghi)
   │
bo_core (crates/core/src)
 ├─ service/            Service: API cho giao diện, mỗi lệnh mở kết nối riêng
 │    ├─ mod.rs           quét, nhóm trùng, kế hoạch xóa, lịch sử, hoàn tác, khôi phục
 │    ├─ dto.rs           DTO serde (camelCase JSON) trao đổi với giao diện
 │    └─ map.rs           ánh xạ lỗi và chuyển đổi lõi → DTO
 ├─ service_classify/   chủ đề, gợi ý, gán, thumbnail (ctx.rs giữ EmbedCache, suggest.rs, topics.rs)
 ├─ service_move · service_rename · service_export · service_new · service_semantic
 │                      các nhóm chức năng còn lại của Service (di chuyển, đổi tên, CSV, sách mới, đo độ chính xác)
 ├─ scanner             duyệt thư mục, lọc, file ID, phát hiện cloud-only/hardlink, ổ ngoại tuyến
 ├─ hasher              size → hash đầu/cuối 64 KB → hash toàn bộ (BLAKE3), 1 luồng đọc
 ├─ metadata · bookmeta đọc metadata theo ma trận định dạng (tài liệu 09), ghi vào book_meta
 ├─ dedupe · similar · keep · normalize · namehint
 │                      nhóm trùng chắc chắn, nghi trùng theo tên/dung lượng, quy tắc giữ bản, chuẩn hóa tên
 ├─ classify · embed · cluster
 │                      quy tắc + metadata + vector băm từ/n-gram (không cần mô hình tải về), gom cụm
 ├─ planner             thuần: sinh kế hoạch xóa, phát hiện chặn, lưu điều kiện tiên quyết
 ├─ executor · recycle  thực thi xóa qua journal, Thùng rác Windows, hoàn tác, khôi phục sau sập
 ├─ mover/              di chuyển có journal: plan.rs (lập kế hoạch, chuỗi phụ thuộc), apply.rs (thực thi và
 │                      recover_moves), copy_verify.rs (cùng ổ/khác ổ), undo.rs, names.rs (kiểm tra tên đích)
 ├─ rename              quy tắc đổi tên thuần (hàm từ metadata/tên hiện tại → tên mới)
 ├─ settings · control · csv   cài đặt, hủy/tạm dừng cộng tác (ScanControl), xuất CSV
 └─ store               SQLite (schema có phiên bản, migration, WriteBatch)
```

Phạm vi hiển thị: `bo_app` và test tích hợp chỉ dùng API `pub` (các module lõi và `service`); các module `service_*` là `pub(crate)` và được `Service` dùng nội bộ. Công cụ dòng lệnh `bo-cli` (`crates/core/src/bin/bo-cli.rs`) quét rồi hash, không cần giao diện.

## Luồng dữ liệu
1. `scanner` liệt kê file → ghi vào `files` (bỏ qua file không đổi nhờ cache theo file ID). Dòng của file đã biến mất chỉ bị xóa khỏi `files` ở thư mục gốc mà lần duyệt **không gặp lỗi đọc** nào (xem "Phát hiện thay đổi và cache").
2. `hasher` tính hash theo phễu rồi `bookmeta` trích metadata (cả hai chạy nối tiếp sau quét, trong cùng lệnh quét).
3. Nhóm trùng **không lưu**: `dedupe`/`similar` tính từ `files` (và `book_meta`) mỗi lần giao diện hỏi; chỉ lựa chọn "bỏ qua nhóm" được lưu (`dismissals`).
4. Gợi ý chủ đề **không lưu**: `service_classify` tính từ `book_meta`, `topics`, `topic_rules`, `assignments` mỗi lần; chỉ lựa chọn của người dùng (gán, quy tắc nhớ) được lưu.
5. Người dùng duyệt → `planner` (xóa trùng) hoặc `mover` (di chuyển/đổi tên) tạo kế hoạch → `executor`/`mover` thực thi qua journal (`batches`, `ops`).
6. Sau khi thực thi, `files.path` được cập nhật để phản ánh vị trí mới.

## Mô hình dữ liệu (SQLite, theo `crates/core/src/store.rs`)
Phiên bản schema nằm ở `PRAGMA user_version` (hiện là **14**); mở một DB có phiên bản cao hơn bản app thì từ chối thay vì ghi đè. Mỗi migration chạy trong một transaction cùng với việc tăng `user_version`.

| Migration | Thêm |
|---|---|
| V1 | `roots(id, path, volume_id, online)`, `scan_runs(id, started_at, finished_at, status)`, `files(id, root_id, path, name_nfc, size, mtime, ext, volume_id, file_id, link_count, flags, status, error_reason, hash_head, hash_tail, hash_full, last_seen_run)` với chỉ mục theo `size`, `(volume_id, file_id)`, `hash_full` |
| V2 | Journal: `batches(id, created_at, status)` và `ops(id, batch_id, seq, kind, path, group_hash, volume_id, pre_size, pre_mtime, state, reason)` |
| V3 | `files.ctime`, `settings(key, value)`, `dismissals(key)` (nhóm nghi trùng đã bỏ qua) |
| V4 | `book_meta(file_id, title, author, isbn, subject, language, year, format, pages, is_scan, notes, title_src, author_src, year_src, folder_hint, size, mtime)` |
| V5 | `topics(id, name, parent_id, keywords, position)`, `topic_rules(kind, pattern, topic_id)` (quy tắc nhớ theo tác giả/thư mục), `assignments(file_id, topic_id, created_at)` |
| V6 | `ops.dest` (đích của di chuyển/đổi tên) |
| V7 | `rename_rulesets(id, name, rules_json, created_at)` |
| V8 | `files.first_run` (lần quét đầu tiên thấy file, dùng cho "sách mới") |
| V9 | `ops.started_at`, `ops.ended_at` (giây Unix của thao tác xóa) để tìm mục Thùng rác **trong đúng khoảng thời gian của thao tác đó**; NULL với thao tác cũ (tra cứu không có khoảng thời gian) |
| V10 | `classification_exclusions(id, path, path_key, is_folder, created_at)` (loại file/thư mục khỏi Phân loại, không đụng đĩa), `file_tags(file_id, topic_id, created_at)` (thẻ thể loại phụ) và dọn một lần các dòng `files` trùng đường dẫn logic do bản quét cũ để lại |
| V11 | Bổ sung từ khóa mẫu còn thiếu vào các chủ đề mẫu hiện có (theo tên, và theo chủ đề cha với thể loại truyện), giữ nguyên từ khóa riêng của người dùng; không đổi assignment/thẻ/loại trừ |
| V12 | `assignments.source` (`legacy`/`manual`/`template`), tạo chủ đề con dưới các chủ đề cha hiện có, bổ sung từ khóa mẫu, và phân loại lại một lần assignment `legacy` do bộ mẫu cũ tạo (cập nhật assignment + tính lại thẻ phụ, hoặc gỡ nếu không còn khớp; assignment không khớp thuật toán cũ được giữ nguyên và đánh dấu `manual`); không đụng file trên đĩa |
| V13 | Bổ sung từ khóa mẫu mới (tác giả/series trinh thám như Phạm Cao Củng, Maurice Leblanc/Arsène Lupin, Tần Minh…) và phân loại lại assignment `source = 'template'` theo thuật toán/từ khóa hiện tại; giữ nguyên assignment `manual` |
| V14 | Thẻ phụ tự sinh nay chỉ lấy từ khớp trực tiếp tiêu đề; gỡ các thẻ phụ cũ (trên assignment `source = 'template'`) vốn chỉ được sinh từ subject/mô tả nhưng không khớp tiêu đề, giữ nguyên thẻ không thuộc tập tự sinh cũ và các thẻ người dùng tự gắn; không đổi assignment, không đụng file trên đĩa |

Ghi chú: `flags` là bit (1 = reparse/symlink/junction, 2 = cloud-only); file khóa hoặc không đọc được có `status = 'error'` kèm `error_reason`. `ops.kind` là `delete` hoặc `move` (đổi tên là `move` trong cùng thư mục); `ops.state` đi qua `pending` → `in_progress` → `done`, hoặc `failed`/`skipped`/`undone`/`undo_skipped` kèm `reason`. Các bảng `dup_groups`, `suggestions`, `plans`, `learned_rules` trong bản đề xuất ban đầu **không tồn tại**: nhóm trùng và gợi ý được tính khi cần, loại trừ nằm trong tham số quét, quy tắc học nằm ở `topic_rules`; `classification_exclusions` và `file_tags` là dữ liệu người dùng của Phân loại.

## Quyết định thiết kế chính
- **Pipeline có thể tiếp tục**: kết quả hash và metadata được ghi theo lô nên quét lại chỉ làm phần còn thiếu; journal của áp dụng/di chuyển được đối chiếu lại khi khởi động.
- **Hash chỉ khi cần**: file có dung lượng duy nhất thì không bao giờ phải hash.
- **Executor tách khỏi planner**: planner thuần (không đụng đĩa), dễ test.
- **Hoàn tác dựa vào nhật ký** (src ↔ dst), không dựa vào snapshot.
- **Một luồng đọc khi hash** (spike S3: đọc song song trên HDD external chậm hơn); chưa có chế độ nhiều luồng cho tới khi đo theo từng loại ổ.
- **Đổi tên hàng loạt là một bộ quy tắc thuần** (hàm từ metadata/tên hiện tại → tên mới) chạy trong `planner`; kết quả là các `operations` loại `rename` như mọi thao tác khác, nên có xem trước, journal và hoàn tác. Rename trên cùng thư mục là nguyên tử. Hoán đổi tên giữa hai file (A→B, B→A) và chuỗi phụ thuộc được xử lý bằng tên trung gian tạm.
- **Phân loại không đụng file cho tới khi Áp dụng**: kết quả là đề xuất trong DB; chỉ bước Áp dụng (sau xem trước) mới di chuyển, qua planner/executor/journal.

## Thực thi và hoàn tác
- **Write-ahead**: mỗi thao tác ghi `pending` vào `ops` **trước** khi chạm đĩa, rồi `in_progress` (đã commit) → `done`. Với thao tác xóa, `started_at`/`ended_at` ghi lại khoảng thời gian của thao tác (migration V9).
- **Cùng ổ**: dùng rename nguyên tử (`MoveFileExW` không kèm `REPLACE_EXISTING`); không bao giờ ghi đè.
- **Khác ổ**: copy sang tên tạm `.bo-<op>.part` ở đích → kiểm tra hash → rename thành tên đích → mới đưa nguồn vào Thùng rác. Sập giữa chừng: lần khởi động sau `recover` quét journal, thao tác `in_progress` được đối chiếu với đĩa rồi tiếp tục hoặc rollback; file tạm mồ côi được dọn. Trường hợp cả hai bản cùng tồn tại sau sập (đã copy nhưng chưa đưa nguồn vào Thùng rác) hiện chỉ ghi `failed/both_exist` và **chưa hoàn tác được** (xem tài liệu 08).
- **Nguồn không vào được Thùng rác sau khi copy** (`failed/source_not_removed`): cả hai file còn, bản ở đích chưa được theo dõi. Hoàn tác thao tác này đưa **bản sao ở đích** vào Thùng rác, chỉ khi nguồn vẫn còn và không đổi (không để mất bản cuối cùng); nếu không thì giữ nguyên để thử lại.
- **Điều kiện tiên quyết**: trước mỗi thao tác kiểm tra nguồn còn (size, mtime) như `pre_size`/`pre_mtime`; khác thì `skipped`.
- **Đích di chuyển được kiểm tra**: thư mục đích phải là đường dẫn đầy đủ; `preview_move_to`/`apply_move_to` (đích chính xác theo từng file) cũng kiểm tra từng đích (lỗi `bad_dest`) thay vì nhận đường dẫn tùy ý.
- **Đổi tên gắn với bản xem trước**: dịch vụ nhớ (trong bộ nhớ) khóa yêu cầu và dấu vết (digest) kế hoạch của lần xem trước gần nhất; nếu lúc Áp dụng cùng yêu cầu cho ra kế hoạch khác (metadata, tên file hoặc dữ liệu đã đổi) thì từ chối với mã `rename_plan_changed`, người dùng phải xem trước lại. Dấu vết này mất khi khởi động lại app (xem tài liệu 08).
- **Hoàn tác từng thao tác**: chỉ thực hiện khi đích còn nguyên (size/mtime/hash như lúc ghi) và nguồn cũ chưa bị chiếm. Nếu không: `skipped`/`undo_skipped` kèm lý do, không ghi đè bất cứ thứ gì. Hoàn tác theo thứ tự ngược `seq`.
- **Xóa = Thùng rác Windows**: dùng `IFileOperation` với `FOFX_RECYCLEONDELETE` để thất bại thay vì xóa vĩnh viễn. Trước khi lập kế hoạch kiểm tra khả năng vào Thùng rác (ổ có Thùng rác không, file có vượt giới hạn không); mục không đảm bảo được bị chặn (FR-15). Journal ghi đường dẫn gốc, size, hash và thời gian của thao tác để tìm lại trong Thùng rác.
- **Hoàn tác xóa (best effort)**: tìm mục trong `$Recycle.Bin\<SID>\$I*` khớp đường dẫn gốc + size + thời gian của **chính thao tác đó** (cửa sổ `started_at`..`ended_at`, nên không nhầm sang mục Thùng rác cũ cùng đường dẫn), rồi khôi phục bằng `MoveFileExW` không ghi đè. Nếu người dùng đã dọn Thùng rác hoặc mục không còn: `skipped` với lý do "không còn trong Thùng rác", không báo thành công giả. UI nói rõ hoàn tác xóa chỉ khả thi khi Thùng rác chưa bị dọn.
- **Hủy giữa lô**: áp dụng, di chuyển, đổi tên và hoàn tác nhận `ScanControl`; hủy dừng **giữa hai file**, file đã xử lý được giữ và hoàn tác được (lệnh `batch_cancel`).
- Sau mỗi lô: cập nhật `files.path`, đánh dấu nhóm trùng liên quan là đã xử lý.

## Phát hiện thay đổi và cache
- Khóa nhận dạng: (volume_id, file_id NTFS). Di chuyển/đổi tên trong cùng ổ giữ file ID nên không hash lại. Ổ không có file ID (một số ổ mạng/FAT): dự phòng theo đường dẫn.
- `link_count > 1` đánh dấu hardlink.
- **Dọn dòng đã biến mất**: sau quét, `DELETE FROM files WHERE last_seen_run != <lần quét này>` chỉ áp dụng cho thư mục gốc mà lần duyệt không gặp lỗi đọc thư mục/metadata nào. Duyệt dở dang (lỗi, ổ ngoại tuyến) không xóa dòng, nên không kéo theo xóa `book_meta`/`assignments` (khóa ngoại `ON DELETE CASCADE`).
- **Ghi theo lô**: hash và metadata được ghi qua `WriteBatch` (`store.rs`): một transaction cho tối đa 500 dòng hoặc 1 giây, rồi mới commit (một lần fsync); khi lỗi hoặc hủy, phần đã ghi vẫn được commit vì mỗi dòng là một kết quả hợp lệ.
- **Cache vector embed**: `Service` giữ `EmbedCache` (trong bộ nhớ) khóa theo đúng văn bản đã embed, nên đổi tiêu đề/tên file chỉ làm hụt đúng cuốn đó, không cần vô hiệu thủ công; mục không dùng ở lần nạp gần nhất bị bỏ. Các trang gợi ý/báo cáo liên tiếp dùng lại vector thay vì tính lại. Kết quả phân loại không đổi.
- **PDF đọc một lần**: file PDF trong giới hạn kích thước được đọc một lần vào bộ nhớ, dùng cho cả lượt đọc metadata nhẹ lẫn phân tích đầy đủ; file vượt giới hạn không qua phân tích đầy đủ và vẫn đọc theo đường dẫn.

## Lệnh và sự kiện IPC (`src-tauri/src/lib.rs`)
- **Quét**: `scan_start`, `scan_cancel`. Sự kiện `scan-progress` (tối đa 20 lần/giây, giới hạn ở phía Rust), `scan-finished`, `scan-failed`. Cờ "đang quét" được xóa **trước** khi phát sự kiện kết thúc để người nghe có thể áp dụng hoặc quét tiếp ngay; thread quét panic thì phát `scan-failed` với mã `scan_panicked`. Chưa có lệnh tạm dừng (lõi `ScanControl` có `pause`/`resume` nhưng giao diện chỉ có Hủy).
- **Nhóm trùng và kế hoạch xóa**: `groups`, `preview`, `apply`, `history`, `undo`, `similar_groups`, `dismiss_similar`.
- **Thư mục gốc**: `list_roots` trả `{id, path, online}`; `forget_root(rootId)` chỉ xóa dòng DB của gốc đang offline (lỗi `root_online` nếu gốc còn truy cập được); `scan_errors` liệt kê lỗi của lần quét hoàn tất cuối. Dòng `files` ngoài bộ lọc đuôi có chủ đề hoặc ghi chú được giữ với `status = 'filtered'` (ẩn khỏi nhóm trùng, kế hoạch, thống kê).
- **Hủy lô**: `batch_cancel` (trả `false` khi không có lô chạy). `apply`, `apply_move`, `apply_rename` và `undo` giữ khóa ghi và công bố điều khiển của lô để `batch_cancel` dừng được; hai lô không chạy cùng lúc (lỗi `busy`), và không áp dụng khi đang quét (`scan_running`).
- **Cài đặt, tiện ích**: `get_settings`, `save_settings`, `reveal`, `export_csv`, `mark_new_reviewed`, `thumbnail`.
- **Chủ đề và phân loại**: `get_topics`, `apply_template`, `add_topic`, `rename_topic`, `delete_topic`, `assign`, `assign_folder`, `suggestions`, `clusters`, `classification_report`.
- **Di chuyển và đổi tên**: `preview_move`, `apply_move`, `rename_preview`, `apply_rename`, `get_rulesets`, `save_ruleset`, `delete_ruleset`.
- Thông báo lỗi bằng tiếng Việt, không chứa đường dẫn file; mỗi lỗi có `code` (ví dụ `busy`, `scan_running`, `scan_panicked`, `bad_dest`, `rename_plan_changed`).
- **Theo dõi thư mục**: một thread của `bo_app` gọi `watch_tick` mỗi phút; quét lại thư mục của lần quét gần nhất khi đủ số phút trong Cài đặt, bỏ qua thư mục ổ rời đang vắng.
- **Thư mục dữ liệu**: `bo.db` nằm trong `app_data_dir` của Tauri; riêng bản debug đọc biến `BO_DATA_DIR` để đổi (dùng cho smoke test, bản release bỏ qua).
- `types.ts` (giao diện) phải khớp DTO Rust; `ui/tests/contract.test.ts` đọc cả hai phía và báo lệch.

## Kiểm thử
- Unit test: chuẩn hóa tên, blocking và so khớp gần đúng, planner, xử lý xung đột, máy trạng thái journal.
- Test tích hợp trên fixture tổng hợp (tài liệu 09): file trùng, Unicode, đường dẫn dài, file khóa, hardlink, file rỗng, placeholder cloud giả lập.
- Test hoàn tác: so sánh cây thư mục và hash trước/sau.
- Test sập giữa chừng: tiêm lỗi (fault injection) ở từng bước của executor.
