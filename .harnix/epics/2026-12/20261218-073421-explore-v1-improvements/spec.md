# Phạm vi epic: sửa lỗi và cải tiến sau khi dùng thử thực tế, thêm dark theme mặc định

Nguồn: hai báo cáo khám phá (người dùng giả lập) `.harnix/tmp/explore-core.md` (mã L1–L12, B1–B8) và `.harnix/tmp/explore-ui.md` (mã U01–U28, B1–B8). Không có lỗi mất dữ liệu không hoàn tác được; epic này là cứng hóa, sửa lỗi UX và thêm dark theme.

Quy ước cho mọi member:
- Mỗi mục phải được đối chiếu lại với code hiện tại trước khi `ready`. Mục không tái hiện được thì ghi vào quyết định, giữ test bất biến, không sửa mù.
- Test trước (RED) cho mọi thay đổi hành vi; chứng minh RED bằng cách vô hiệu hóa bản sửa nếu test viết sau.
- Cuối mỗi member: cập nhật `CHANGELOG.md` (mục "Chưa phát hành") trước khi commit và nhắc người dùng. Commit từng member CHỈ khi người dùng cho phép lại cho epic này.
- Member dùng `npm run test` (cwd `ui`) làm check-suite; member lõi dùng `cargo test`.

## 1. core-scan-hardening (crates/core: scanner, dedupe, settings, store)
- L10 / B1: bộ lọc đuôi file ở cấp cài đặt. Mặc định chỉ pdf, epub, mobi, azw3, djvu, chm (khớp `docs/09-formats-and-test-data.md`); txt, docx tùy chọn, mặc định tắt. Quét lại xóa dòng DB nằm ngoài bộ lọc (không đụng file trên đĩa). `.jpg`, `.exe`, `.opf` không còn thành nhóm trùng.
- L2 / B2 / U09 (phần core): chuẩn hóa thư mục gốc (đường dẫn tuyệt đối, bỏ `\` cuối, không phân biệt hoa thường trên Windows), gộp gốc chồng nhau trước khi quét; một file vật lý chỉ một dòng; dung lượng thu hồi không bị đếm gấp. Xử lý DB cũ đã có gốc trùng.
- L1: truy vấn CARRY_OVER (`scanner.rs:216-224`) không còn bậc hai khi nhiều file cùng dung lượng. Đo trước/sau (6.000 file cùng size: 11 s phải giảm về cùng bậc với 6.000 file khác size); kết quả quét không đổi.
- L9 / B3: thư mục gốc offline (ổ rút) không làm cả lần quét bị từ chối: bỏ qua có cảnh báo, ghi `roots.online`, đánh dấu file offline, xem trước báo "ổ không sẵn sàng". Không dọn dòng của gốc offline.
- B5: file lỗi khi quét (bị khóa, bị từ chối quyền) có thể xem được kèm lý do (DTO/danh sách), không biến mất im lặng.

## 2. core-apply-hardening (crates/core: executor, rename, classify, service_move, mover)
- L3 / B7: trước khi recycle bản trùng, xác minh bản giữ bằng băm (băm lại bản giữ một lần cho mỗi nhóm), không chỉ size và mtime. Sai lệch thì `skipped`/`blocked`, không mất bản duy nhất.
- L4: đổi tên coi tên trùng sau chuẩn hóa NFC là xung đột và thêm hậu tố như các xung đột khác.
- L5: chủ đề trùng không phân biệt hoa thường và chuẩn hóa Unicode bị từ chối (hiện chỉ cảnh báo `topic_exists`).
- L6: apply đồng thời cùng một lựa chọn không được ghi `done` quá số file (chỉ làm nếu tái hiện được qua service/Tauri; nếu không thì ghi lại).
- L7 / L8 / B4: `recover` báo cả op move; trạng thái lô phân biệt "xong có vấn đề" (`done_with_issues`) và "không làm được gì" (`nothing_done`); lô `interrupted`/`cancelled` hoàn tác không thành `undone` nếu còn op `pending` chưa chạy. Tương thích dữ liệu cũ; UI dịch nhãn ở member 4.
- L11 / B6: cho phép đổi tên khi đường dẫn mới không dài hơn cũ; cờ `truncated` trong `RenameRowDto` khi tên bị cắt.
- L12: `preview_move` chặn thư mục hệ thống (`C:\Windows`, Program Files).

## 3. ui-flow-fixes (ui/: Nghi trùng, Nhóm trùng, Kế hoạch, Quét, App)
- U01: lọc loại ở Nghi trùng tự về "Tất cả" (hoặc báo rỗng) khi nhóm cuối của loại bị loại; chip đúng `aria-pressed`.
- U02 / B1: nút "Giữ bản này" trên từng bản; đổi bản giữ một thao tác; nhãn "Giữ" và lý do luôn đúng.
- U03 / B2: sau áp dụng hoặc hoàn tác, Nhóm trùng tự tải lại (hoặc ẩn file đã xử lý), giữ dấu chọn qua `mergeSelection`.
- U25: `apply` lỗi thì không xóa lựa chọn khi chưa file nào đổi.
- U11: bấm "Bắt đầu quét" hai lần không làm lệch `running`.
- U17 / B7 / U26: nâng state bộ lọc, lựa chọn, quy tắc của Phân loại và Đổi tên lên App (giữ khi đổi màn, dọn dòng không còn tồn tại); không mất kết quả/hủy lô khi rời màn Kế hoạch giữa lúc áp dụng.
- B8 / U21 (phần UI): "Không phải trùng" có xác nhận nhẹ hoặc hoàn tác (chỉ làm nếu core lưu được; nếu cần core thì tách việc sau, ghi vào non-goals).

## 4. ui-polish-a11y (ui/: styles.css, màn hình, strings.ts)
- U06 / U07 / B4: bố cục hẹp (800 px, 480 px): bộ lọc xuống dòng, `.organize-layout` một cột, `.bar` sticky gọn; chip co theo nội dung.
- U04 / U05 / U12 / B3: lỗi theo màn (xóa khi đổi màn hoặc thành công), lỗi đặt cạnh điều khiển gây ra; Enter thêm chủ đề và bộ quy tắc; lỗi ô số nói rõ ô nào.
- U08 / U23 / B5: quản lý focus sau xác nhận Modal và hoàn tác; `role="status"` cho kết quả và "Đã lưu"; focus ring cho `select` và checkbox.
- U10 / U09 / B6: màn Quét có tóm tắt kết quả (file, lỗi, cloud, liên kết, file offline từ member 1); cảnh báo đường dẫn tương đối hoặc đã có; ô lọc đuôi file trong Cài đặt (từ member 1).
- U14 / U15 / U16 / U18 / U20 / U27: Cài đặt có Thử lại khi tải lỗi; không báo lỗi quy tắc trước khi nhập; ô "Bước" cho phép rỗng tạm; thông báo "Đã gán" tự mất; lỗi chung nói rõ hơn; nút Xuất CSV nằm cạnh tiêu đề.
- Nhãn trạng thái lô mới từ member 2 (`done_with_issues`, `nothing_done`) trong `strings.ts`; lô đổi tên hiển thị đúng loại; chuỗi Anh-Việt (U19) thống nhất ở mức thuật ngữ hợp lý.
- Member này kết thúc TRƯỚC dark theme vì cùng sửa `styles.css`.

## 5. ui-dark-theme (ui/)
- Dark là MẶC ĐỊNH ngay lần chạy đầu, không nháy sáng: áp theme bằng thuộc tính `data-theme` trên `<html>` trước khi React render (script nội tuyến trong `ui/index.html`).
- Công tắc Tối / Sáng / Theo hệ thống trong Cài đặt; mặc định Tối; "Theo hệ thống" theo `prefers-color-scheme` và cập nhật khi hệ thống đổi.
- Toàn bộ màu qua biến CSS (token) cho nền, chữ, viền, trạng thái (lỗi/cảnh báo/thành công), nhóm trùng, dấu chọn, modal, bảng, nút, focus ring; không còn màu hard-code ngoài khối token; `color-scheme` đúng để form control gốc cũng tối. Tương tự WCAG AA cho chữ ở cả hai theme.
- Chuỗi trong `strings.ts`; test vitest: mặc định tối, đổi theme, lưu và khôi phục, theo hệ thống (mock `matchMedia`), test quét CSS không còn màu hard-code ngoài token.
- Chụp ảnh từng màn hình ở cả hai theme bằng Chrome (vite dev + mockApi) và báo cáo màn nào lệch.

## Quyết định mặc định (người dùng có thể đổi trước khi duyệt)
- Lưu lựa chọn theme trong `localStorage` (cấu hình thuần giao diện, đọc được trước khi React render), KHÔNG thêm khóa vào bảng `settings` của core. Prompt gốc nói "lưu qua settings"; lệch này nhằm tránh nháy sáng và tránh đổi core cho một tùy chọn UI.
- Thứ tự chạy: core-scan-hardening, core-apply-hardening, ui-flow-fixes, ui-polish-a11y, ui-dark-theme (UI cần DTO mới từ core; dark theme cuối vì cùng sửa `styles.css`).
- 5 member (vượt 4) vì khác check (cargo và npm), khác rủi ro (an toàn dữ liệu ở member 2) và thứ tự bắt buộc ở `styles.css`.

## Ngoài phạm vi (ghi lại, không làm trong epic này)
- U13 (ô ngưỡng tin cậy và gõ đường dẫn đích): cần quyết định sản phẩm.
- U24 / U22 (hiệu năng danh sách vài nghìn dòng chưa đo; tóm tắt file trong Lịch sử): cần đo thật trước.
- B8 core (`bo-cli groups/export`), U28 (lỗi do mock).
- Các mục cần máy thật: R24 (xóa vĩnh viễn), pCloud, NSIS máy sạch, hộp thoại `window.prompt/confirm` của Phân loại và Đổi tên, cross-volume, symlink, hết dung lượng.
