# Implementation Plan: Phân loại con và rà soát lại nhận dạng

## Execution Slices
- [x] [check-classify] Slice 1: Thêm mô hình chủ đề con (TEMPLATE_CHILDREN_VI, TopicDef.parent_id), tín hiệu author, giảm nhiễu subject/folder chung, tie-break chủ đề con; test classify/semantic/topics.
- [x] [check-classify] Slice 2: Backend lọc/đếm theo cây chủ đề cha-con (suggestions topicId + topicCounts) và apply_template tạo/merge chủ đề con, chỉ tự gán khi đủ tin cậy.
- [x] [check-classify] Slice 3: Migration v12 (assignments.source, tạo chủ đề con, merge từ khóa, phân loại lại legacy assignment an toàn + tính lại thẻ phụ) và test migration.
- [x] [chk-docs] Slice 4: Cập nhật docs/03, docs/05, docs/11; rà soát trên bản sao DB thật (trước/sau) và kiểm tra không mất dữ liệu/không đụng đĩa.
- [x] [check-suite] Slice 5: Chạy toàn bộ check (classify, migration, docs, fmt, lint, ui suite, full cargo test).

## Patterns to Mirror
- `crates/core/src/classify.rs`: `PreparedTopics`, `suggest_matches_prepared`, `effective_title`, `choose_semantic`.
- `crates/core/src/service_classify/topics.rs`: `apply_template`, `merge_template_keywords`, `refresh_template_keywords`.
- `crates/core/src/store.rs`: migration blocks v10/v11 trong `Store::init`.
- `crates/core/tests/topics.rs`, `migration.rs`, `classify.rs`: test hồi quy kiểu service/migration.

## NOT Building
- Không đổi UI component (UI đã render chủ đề con dưới chủ đề cha); không thêm màn hình quản lý cây mới.
- Không xóa/ghi đè file trên đĩa; không đổi MovePanel/journal.
- Không sửa cơ chế gom cụm tự động.

## Guardrails & Invariants
- Mọi thay đổi DB chỉ trong transaction; giữ dữ liệu người dùng (chủ đề, từ khóa riêng, assignment không do mẫu cũ, thẻ, loại trừ).
- Migration idempotent theo `user_version`; test v10/v11 nâng lên v12.
- Không in secret/đường dẫn tuyệt đối trong tài liệu/task; không commit/push khi chưa duyệt.

## Verification Matrix
| Criterion | Check ID | Command | Scope |
|---|---|---|---|
| ac-1, ac-2, ac-3, ac-4 | check-classify | `cargo test -p bo_core --test classify --test semantic --test topics --test suggestions --test migration` | focused |
| ac-1, ac-2, ac-3, ac-4 | check-suite | `cargo test` | full |
| ac-1, ac-2, ac-3, ac-4 | check-fmt | `cargo fmt --check` | focused |
| ac-1, ac-2, ac-3, ac-4 | check-lint | `cargo clippy --workspace --all-targets` | full |
| ac-2 | check-ui-suite | `npm --prefix ui run test` | focused |
| ac-4 | check-docs | `python tools/check_docs.py` | focused |
