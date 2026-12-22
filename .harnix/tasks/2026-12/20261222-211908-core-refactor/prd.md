# Tách module core và bớt lặp ở lớp lệnh

## Mục tiêu
Tách `topics.rs` theo trách nhiệm và giảm chỗ `mockApi.ts` lệch app thật, không đổi hành vi; chạy lại toàn bộ bảng phủ.

## Ngoài phạm vi
- Không đổi hành vi, DTO hay schema.
- Không thêm công cụ sinh mã.

## Tiêu chí nghiệm thu
- `ac-1`: Không file nào dưới `crates/core/src/service_classify` dài quá 400 dòng và migration nằm ở module riêng; toàn bộ test core đạt mà không sửa test hành vi.
- `ac-2`: Có test đối chiếu mọi lệnh trong `api.ts` với lệnh đăng ký ở `src-tauri/src/lib.rs` và với `mockApi.ts`; thiếu hoặc thừa thì test fail.
- `ac-3`: Chạy lại mọi kịch bản `tools/e2e/ui_*.mjs` trên app thật đều đạt, và `CHANGELOG.md` ghi bản phát hành của epic.

## Giả định và rủi ro
Làm cuối để không xung đột với các task sửa cùng file.

## Nguồn
Báo cáo test UI: `.harnix/tmp/ui-test-report/report.md`.
