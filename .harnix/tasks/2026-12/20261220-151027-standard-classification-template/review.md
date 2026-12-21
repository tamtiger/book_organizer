# Cải tiến Phân loại: bộ chủ đề mẫu chuẩn, bộ thể loại truyện, đa thể loại, tự gán sách khớp, loại file/thư mục và dọn dữ liệu trùng

- **ID:** 20261220-151027-standard-classification-template
- **Mode:** full
- **Status:** completed/finishing
- **Created:** 2026-12-20 15:10:27 +07:00
- **Updated:** 2026-12-20 16:33:18 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 8/8 met or waived |
| Required checks | 100% | 8/8 passed |
| Residual risks | 11 | risk-keyword-false-positive: medium, risk-path-case-unicode: medium, risk-excluded-still-in-library: low, risk-dto-sync: low, risk-dup-merge-user-data: medium, risk-dup-merge-too-wide: low, risk-genre-keywords: medium, risk-parent-filter: low, risk-multi-tag-overassign: medium, risk-tag-filter-count: low, risk-no-auto-move-expectation: medium |

## Goal

Thay bộ 10 chủ đề mẫu chung chung bằng bộ chủ đề chuẩn tiếng Việt và bộ thể loại truyện (Kiếm hiệp, Tiên hiệp, Huyền huyễn, Khoa huyễn...) có căn cứ nghiên cứu; khi áp dụng mẫu tự gán sách khớp vào đúng chủ đề/thể loại chính và thẻ thể loại phụ mà không đụng file trên đĩa; cho phép gắn/bỏ thẻ, loại file hoặc thư mục khỏi Phân loại và khôi phục; tự dọn dòng files trùng đường dẫn cũ khi mở DB để Phân loại không còn trùng file; di chuyển file trên đĩa vẫn là bước riêng có xem trước + xác nhận.

## Non-goals

- Không xóa, sửa, đổi tên hay di chuyển file trên đĩa; mọi thao tác chỉ thay đổi dữ liệu phân loại trong DB.
- Không thêm AI/LLM hay gọi dịch vụ mạng ngoài.
- Không thay đổi thuật toán gom cụm hoặc thuật toán gợi ý hiện có ngoài việc tôn trọng mục đã bị loại khỏi Phân loại.
- Không tự động áp dụng bộ mẫu hay tự gán khi người dùng chưa bấm hành động.
- Không xây cây chủ đề nhiều cấp phức tạp hoặc thay đổi mô hình chủ đề hiện có.

## Relevant paths

- `crates/core/src/classify.rs`
- `crates/core/src/scanner_roots.rs`
- `crates/core/src/service_classify/ctx.rs`
- `crates/core/src/service_classify/exclusions.rs`
- `crates/core/src/service_classify/mod.rs`
- `crates/core/src/service_classify/suggest.rs`
- `crates/core/src/service_classify/topics.rs`
- `crates/core/src/store.rs`
- `crates/core/tests/apply_hardening.rs`
- `crates/core/tests/classify.rs`
- `crates/core/tests/clusters.rs`
- `crates/core/tests/embed_cache.rs`
- `crates/core/tests/migration.rs`
- `crates/core/tests/move_service.rs`
- `crates/core/tests/rename_service.rs`
- `crates/core/tests/scan_hardening.rs`
- `crates/core/tests/suggestions.rs`
- `crates/core/tests/topics.rs`
- `docs/05-classification.md`
- `docs/11-user-guide.md`
- `src-tauri/src/core.rs`
- `src-tauri/src/lib.rs`
- `ui/src/api.ts`
- `ui/src/mockApi.ts`
- `ui/src/screens/OrganizeScreen.tsx`
- `ui/src/strings.ts`
- `ui/src/types.ts`
- `ui/tests/clusters.test.tsx`
- `ui/tests/contract.test.ts`
- `ui/tests/fakes.ts`
- `ui/tests/mockapi.test.ts`
- `ui/tests/organize.test.tsx`
- `ui/tests/screens.test.tsx`
- `ui/tests/uifixes.test.tsx`

## Relevant specs

- `docs/02-requirements.md`
- `docs/05-classification.md`
- `docs/11-user-guide.md`

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `crates/core/src/classify.rs` | modified | +766 / -91 |
| `crates/core/src/scanner_roots.rs` | modified | +182 / -1 |
| `crates/core/src/service/mod.rs` | modified | +2 / -2 |
| `crates/core/src/service_classify/ctx.rs` | modified | +23 / -1 |
| `crates/core/src/service_classify/exclusions.rs` | added | - |
| `crates/core/src/service_classify/mod.rs` | modified | +50 / -1 |
| `crates/core/src/service_classify/suggest.rs` | modified | +12 / -1 |
| `crates/core/src/service_classify/topics.rs` | modified | +270 / -21 |
| `crates/core/src/store.rs` | modified | +27 / -1 |
| `crates/core/tests/apply_hardening.rs` | modified | +5 / -5 |
| `crates/core/tests/classify.rs` | modified | +81 / -8 |
| `crates/core/tests/migration.rs` | modified | +81 / -0 |
| `crates/core/tests/move_service.rs` | modified | +7 / -3 |
| `crates/core/tests/rename_service.rs` | modified | +3 / -2 |
| `crates/core/tests/scan_hardening.rs` | modified | +42 / -1 |
| `crates/core/tests/suggestions.rs` | modified | +9 / -4 |
| `crates/core/tests/topics.rs` | modified | +386 / -34 |
| `docs/03-architecture.md` | modified | +3 / -2 |
| `docs/05-classification.md` | modified | +14 / -3 |
| `docs/11-user-guide.md` | modified | +6 / -3 |
| `src-tauri/src/core.rs` | modified | +26 / -5 |
| `src-tauri/src/lib.rs` | modified | +36 / -5 |
| `src-tauri/tests/core.rs` | modified | +7 / -2 |
| `ui/src/api.ts` | modified | +16 / -1 |
| `ui/src/mockApi.ts` | modified | +143 / -6 |
| `ui/src/screens/OrganizeScreen.tsx` | modified | +191 / -30 |
| `ui/src/strings.ts` | modified | +15 / -1 |
| `ui/src/styles.css` | modified | +11 / -5 |
| `ui/src/types.ts` | modified | +33 / -0 |
| `ui/tests/fakes.ts` | modified | +6 / -1 |
| `ui/tests/mockapi.test.ts` | modified | +29 / -0 |
| `ui/tests/newbooks.test.tsx` | modified | +1 / -0 |
| `ui/tests/organize.test.tsx` | modified | +91 / -3 |
| `ui/tests/polish.test.tsx` | modified | +1 / -0 |
| `ui/tests/rename.test.tsx` | modified | +1 / -0 |
| `ui/tests/review-ui.test.tsx` | modified | +1 / -0 |
| `ui/tests/screens.test.tsx` | modified | +6 / -1 |
| `ui/tests/theme.test.tsx` | modified | +1 / -1 |
| `ui/tests/uifixes.test.tsx` | modified | +1 / -0 |

## Acceptance criteria

- [x] `ac-1` (met): Bộ chủ đề mẫu Phân loại được thay bằng danh mục chuẩn tiếng Việt có căn cứ nghiên cứu (Fahasa/BISAC/DDC), gồm tên chủ đề, từ khóa Việt–Anh được fold dấu, không trùng tên sau chuẩn hóa và phủ các nhóm sách phổ biến trong thư viện cá nhân; kèm một bộ thể loại truyện riêng dưới chủ đề cha Thể loại truyện (Kiếm hiệp, Tiên hiệp, Huyền huyễn, Khoa huyễn, Đô thị, Dị giới, Dị năng, Hệ thống, Võng du, Xuyên không, Trọng sinh, Xuyên nhanh, Linh dị - Kinh dị, Trinh thám, Quân sự, Lịch sử, Cung đấu - Cổ đại, Quan trường, Ngôn tình, Đam mỹ, Bách hợp, Light Novel, Mạt thế, Điền văn, Nữ cường, Hài hước, Thám hiểm - Phiêu lưu, Vô hạn lưu).
- [x] `ac-2` (met): Khi áp dụng bộ chủ đề mẫu, app tạo các chủ đề còn thiếu và tự gán các sách chưa có chủ đề nào khớp tín hiệu từ khóa (tiêu đề/mô tả/thư mục) vào đúng chủ đề mẫu; không ghi đè gán hiện có, không sửa file trên đĩa, áp dụng lại không nhân đôi và trả về số chủ đề đã tạo/số sách đã gán.
- [x] `ac-3` (met): Người dùng có thể loại một file hoặc cả thư mục khỏi Phân loại (ẩn bền khỏi gợi ý, gom nhóm, thống kê và tự gán mẫu) mà không xóa file trên đĩa; có thể khôi phục lại trong Cài đặt/Phân loại, và quét lại không tự đưa mục đã loại trở lại.
- [x] `ac-4` (met): Giao diện Phân loại có hành động tạo/áp dụng bộ mẫu kèm thông báo kết quả, hiển thị phân cấp chủ đề cha Thể loại truyện cùng các thể loại con trong danh sách lọc và ô gán, hành động loại file/thư mục khỏi Phân loại, làm mới danh sách chủ đề/gợi ý/tổng số; API, mock API, strings và các màn liên quan được đồng bộ.
- [x] `ac-5` (met): Có test hồi quy Rust và UI cho bộ mẫu, gán khớp, không ghi đè, idempotent, loại/khôi phục file-thư mục và quét lại; tài liệu docs/05-classification.md và docs/11-user-guide.md cập nhật đúng hành vi; cargo test, npm test, npm build, cargo fmt --check và tools/check_docs.py đều pass.
- [x] `ac-6` (met): Dữ liệu Phân loại không còn hiển thị trùng cùng một file do các dòng files cũ cùng đường dẫn (khác root hoặc khác hoa/thường); khi mở DB cũ, migration dọn một lần gộp assignment/book_meta sang dòng sống sót và xóa dòng trùng mà không đụng file trên đĩa; test hồi quy chứng minh Phân loại và nhóm trùng chỉ còn một dòng.
- [x] `ac-7` (met): Một file có thể có 1 chủ đề chính (assignments) + nhiều thẻ thể loại phụ (file_tags) mà không nhân bản file; SuggestionDto trả tagIds; lọc theo chủ đề và topicCounts tính cả chủ đề chính lẫn thẻ phụ; gỡ gán xóa cả chính lẫn thẻ; xóa chủ đề cascade thẻ; thêm/bỏ thẻ qua API tag_files chỉ khi file đã có chủ đề chính; dữ liệu cũ giữ nguyên.
- [x] `ac-8` (met): Giao diện hiển thị badge chủ đề chính + các thẻ phụ, cho gắn/bỏ thẻ (theo dòng hoặc hàng loạt file đã chọn), lọc theo thẻ hoạt động; mock API/API/types/strings đồng bộ; test UI xác nhận gắn/bỏ thẻ gọi đúng API và danh sách/tổng số cập nhật; hành vi di chuyển file trên đĩa vẫn là bước riêng qua xem trước + áp dụng, không tự chạy khi gán/áp dụng mẫu.

## Required checks

- [x] `check-rust` (focused): Test hồi quy Rust cho bộ chủ đề mẫu, tự gán, loại/khôi phục và gom nhóm — pass (2026-12-20 16:29:26 +07:00)
- [x] `check-ui` (focused): Test hồi quy UI cho hành động dùng bộ mẫu, gán sách khớp và loại/khôi phục mục khỏi Phân loại — pass (2026-12-20 16:30:28 +07:00)
- [x] `check-suite` (full): Toàn bộ test Rust workspace — pass (2026-12-20 16:32:45 +07:00)
- [x] `check-ui-suite` (focused): Toàn bộ test UI — pass (2026-12-20 16:31:54 +07:00)
- [x] `check-docs` (focused): Kiểm tra tài liệu, liên kết và code fence — pass (2026-12-20 16:12:03 +07:00)
- [x] `check-ui-build` (focused): Kiểm tra TypeScript và build Vite của UI — pass (2026-12-20 16:30:18 +07:00)
- [x] `check-fmt` (focused): Kiểm tra định dạng mã Rust — pass (2026-12-20 16:28:56 +07:00)
- [x] `check-duplicates` (focused): Test hồi quy dọn dòng files trùng đường dẫn cũ và không hiển thị trùng trong Phân loại/nhóm trùng — pass (2026-12-20 16:29:18 +07:00)

## Decisions

- **dec-template-source** — Dùng danh mục Sách Trong Nước của Fahasa làm trục chính, bổ sung/tách nhóm theo BISAC và DDC thành bộ chủ đề mẫu tiếng Việt khoảng 22 nhóm + Khác.
  - _Why:_ Fahasa quen thuộc với sách tiếng Việt và bao phủ rộng; BISAC quá chi tiết (54 mục) còn DDC 10 lớp quá thô cho thư viện cá nhân. Nguồn ghi trong research/standard-classification.md và docs/05-classification.md.
- **dec-template-apply** — apply_template tạo các chủ đề mẫu còn thiếu (không sửa/xóa chủ đề hiện có), tự gán các file chưa có assignment khớp tín hiệu từ khóa mẫu (title/subject/folder) vào chủ đề mẫu, bỏ qua mục đã loại khỏi Phân loại, và trả DTO gồm topics, created, assigned.
  - _Why:_ Đưa sách khớp vào danh sách chủ đề mẫu như người dùng yêu cầu; không phá dữ liệu đã có; áp dụng lại không nhân đôi; mọi thay đổi chỉ trong DB.
- **dec-exclusion-semantics** — Loại file hoặc thư mục khỏi Phân loại bằng bảng loại trừ bền trong DB; lọc ở load_ctx để ẩn khỏi gợi ý, gom nhóm, báo cáo, thống kê và tự gán mẫu; có khôi phục; không xóa file trên đĩa và không xóa assignment cũ.
  - _Why:_ Giữ nguyên nguyên tắc app chỉ đọc/ghi DB khi phân loại, không mất dữ liệu và khôi phục được; tránh xóa nhầm file hoặc assignment.
- **dec-exclusion-ui** — Đặt nút bỏ file/bỏ thư mục theo từng dòng sách và danh sách mục đã loại kèm nút khôi phục ngay trong màn Phân loại.
  - _Why:_ Thao tác tại nơi người dùng nhìn thấy mục không muốn phân loại, không cần thêm màn hình mới.
- **dec-legacy-dup-cleanup** — Dọn dòng files trùng cùng đường dẫn (sau fold hoa/thường và chuẩn hóa dấu phân cách) một lần trong migration schema v10 khi mở DB cũ; giữ một dòng sống sót, gộp assignment/book_meta còn thiếu rồi xóa dòng trùng.
  - _Why:_ Lỗi quét cha/con cũ để lại nhiều dòng files cùng một file nên Phân loại hiện trùng; scanner mới đã ngăn tạo mới nhưng dữ liệu cũ cần được dọn tự động khi mở app, không bắt người dùng quét lại và không đụng file trên đĩa.
- **dec-fiction-template** — Thêm bộ mẫu thể loại truyện riêng gồm chủ đề cha Thể loại truyện (không từ khóa, không tự gán) và 28 chủ đề con thể loại; apply_template tạo cha và các con còn thiếu, không sửa chủ đề hiện có; UI hiển thị cha như nhãn nhóm và con là nút lọc/optgroup trong ô gán.
  - _Why:_ Người dùng yêu cầu thêm bộ phân loại thể loại truyện (Kiếm hiệp, Tiên hiệp, Huyền huyễn, Khoa huyễn...); schema topics đã có parent_id nên dùng cây 2 cấp, tách khỏi chủ đề chung Văn học để file truyện vào đúng thể loại và tránh lẫn với sách văn học/lịch sử/quân sự thường.
- **dec-multi-tag** — Mỗi file có 1 chủ đề chính trong assignments và nhiều thẻ thể loại phụ trong bảng file_tags (PK file_id + topic_id); không nhân bản file; lọc và topicCounts tính cả chính lẫn thẻ; gỡ gán xóa cả thẻ; thêm/bỏ thẻ bằng tag_files chỉ khi file đã có chủ đề chính.
  - _Why:_ Đáp ứng truyện/sách thuộc nhiều thể loại mà vẫn giữ 1 dòng file, 1 chủ đề chính cho di chuyển/đổi tên {topic}; thẻ phụ chỉ để lọc/hiển thị, không tạo bản sao hay thư mục phụ.
- **dec-auto-multi-tag** — Khi áp dụng bộ mẫu, chủ đề chính là ứng viên điểm cao nhất; thẻ phụ là các chủ đề/thể loại khác khớp trực tiếp title hoặc subject (không thêm thẻ chỉ vì folder), loại trùng chủ đề chính, chỉ áp dụng cho file chưa có assignment.
  - _Why:_ Truyện 'Tiên hiệp + Huyền huyễn' vào đúng cả hai thể loại mà không gán nhầm chỉ từ tên thư mục chung; giữ nguyên dữ liệu người dùng đã có.
- **dec-classify-no-auto-move** — Phân loại/gợi ý/áp dụng mẫu/gắn thẻ/loại trừ chỉ ghi DB, không tạo thư mục hay đưa file vào thư mục trên đĩa; di chuyển file trên đĩa vẫn là luồng Di chuyển riêng trong MovePanel: xem trước kế hoạch rồi bấm Áp dụng mới tạo thư mục đích và chuyển file (có journal/hoàn tác).
  - _Why:_ Giữ nguyên nguyên tắc an toàn của app (FR-12b: không có di chuyển ngầm, phải xem trước và áp dụng); tránh tự động di chuyển hàng nghìn file khi người dùng chỉ muốn phân loại thử.

## Residual risks

- **risk-keyword-false-positive** (medium) — Từ khóa quá rộng có thể tự gán nhầm một số sách; giảm thiểu bằng từ khóa cụm từ, ưu tiên tín hiệu subject/title và cho phép người dùng gỡ gán hoặc loại khỏi Phân loại.
- **risk-path-case-unicode** (medium) — Đường dẫn Windows không phân biệt hoa thường và có dấu tiếng Việt; so khớp loại trừ phải dùng fold Unicode và biên thư mục (không so chuỗi con) để tránh ẩn nhầm hoặc sót mục.
- **risk-excluded-still-in-library** (low) — Mục bị loại khỏi Phân loại vẫn nằm trong kho và vẫn tham gia tìm trùng; nếu muốn bỏ hẳn khỏi kho phải dùng cơ chế quên thư mục/khác.
- **risk-dto-sync** (low) — Kiểu trả về của apply_template thay đổi nên phải đồng bộ service, Tauri commands, API/UI, mock API và toàn bộ test dùng chủ đề mẫu.
- **risk-dup-merge-user-data** (medium) — Hai dòng trùng có thể mang assignment hoặc notes khác nhau; chọn dòng sống sót ưu tiên dòng có assignment mới nhất/non-empty notes và test riêng việc bảo toàn dữ liệu khi gộp, tránh xóa oan.
- **risk-dup-merge-too-wide** (low) — Gộp theo đường dẫn đã fold có thể gộp nhầm nếu chạy trên hệ tệp phân biệt hoa/thường; app chỉ hỗ trợ Windows nên chấp nhận, và chỉ gộp khi toàn bộ đường dẫn sau chuẩn hóa trùng nhau.
- **risk-genre-keywords** (medium) — Từ khóa thể loại truyện có thể trùng với chủ đề chung (Lịch sử, Quân sự) hoặc quá rộng (fantasy, ngôn tình); giảm thiểu bằng từ khóa chuyên biệt, loại bớt từ chung khỏi Văn học, ưu tiên tiêu đề/thư mục và test sách lịch sử/quân sự thường không bị gán nhầm vào thể loại truyện.
- **risk-parent-filter** (low) — Chủ đề cha Thể loại truyện không có assignment/gợi ý; UI phải hiển thị cha như nhãn nhóm (không phải nút lọc 0 file) và dùng optgroup khi gán, có test UI cho phân cấp này.
- **risk-multi-tag-overassign** (medium) — Tự gắn nhiều thẻ có thể gắn quá nhiều thể loại nếu tiêu đề/mô tả chứa nhiều từ khóa; giảm thiểu bằng chỉ xét khớp trực tiếp title/subject, không xét folder, và người dùng có thể bỏ thẻ; test kiểm tra trường hợp nhiều thể loại và trường hợp chỉ khớp folder.
- **risk-tag-filter-count** (low) — Lọc/đếm theo thẻ làm một file xuất hiện ở nhiều bộ lọc chủ đề và tổng topicCounts có thể lớn hơn tổng số file; cần ghi rõ trong docs/11 và test UI/Rust để tránh hiểu nhầm.
- **risk-no-auto-move-expectation** (medium) — Người dùng có thể mong áp dụng phân loại sẽ tự tạo thư mục và chuyển file ngay; kế hoạch giữ bước Di chuyển riêng có xem trước + xác nhận, cần xác nhận lại nếu người dùng muốn thêm nút 'Phân loại + di chuyển' ở task sau.

## Evidence

- skipped (2026-12-20 15:48:32 +07:00): Task contract revised at persisted replan: Bổ sung yêu cầu đa thể loại (1 chủ đề chính + nhiều thẻ phụ) và làm rõ phân loại chỉ ghi DB, di chuyển file trên đĩa là bước riêng có xem trước + xác nhận theo yêu cầu người dùng.
- `check-duplicates` — pass (2026-12-20 16:29:18 +07:00): cargo test -p bo_core --test migration --test scan_hardening --test topics — exit 0 _(1 earlier rerun not shown; see task.json for full history)_
- `check-rust` — pass (2026-12-20 16:29:26 +07:00): cargo test -p bo_core --test classify --test topics --test suggestions --test clusters — exit 0 _(1 earlier rerun not shown; see task.json for full history)_
- `check-docs` — pass (2026-12-20 16:12:03 +07:00): python tools/check_docs.py — exit 0
- `check-fmt` — pass (2026-12-20 16:28:56 +07:00): cargo fmt --check — exit 0 _(1 earlier rerun not shown; see task.json for full history)_
- `check-ui-build` — pass (2026-12-20 16:30:18 +07:00): npm build — exit 0 _(2 earlier reruns not shown; see task.json for full history)_
- `check-ui` — pass (2026-12-20 16:30:28 +07:00): npm test -- tests/organize.test.tsx tests/clusters.test.tsx — exit 0 _(2 earlier reruns not shown; see task.json for full history)_
- `check-ui-suite` — pass (2026-12-20 16:31:54 +07:00): npm test — exit 0 _(3 earlier reruns not shown; see task.json for full history)_
- `check-suite` — pass (2026-12-20 16:32:45 +07:00): cargo test — exit 0 _(1 earlier rerun not shown; see task.json for full history)_
