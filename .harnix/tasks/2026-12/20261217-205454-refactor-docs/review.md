# Refactor cấu trúc và cập nhật tài liệu

- **ID:** 20261217-205454-refactor-docs
- **Mode:** full
- **Epic:** 20261217-205449-review-v1-fixes
- **Status:** completed/finishing
- **Created:** 2026-12-17 20:54:54 +07:00
- **Updated:** 2026-12-17 22:31:25 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 5/5 met or waived |
| Required checks | 100% | 6/6 passed |

## Goal

Refactor không đổi hành vi (tách module, thu hẹp pub, lưu trữ spike s1) và cập nhật README cùng docs/01..11 khớp code.

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `Cargo.toml` | modified | +1 / -1 |
| `README.md` | modified | +84 / -5 |
| `crates/core/src/lib.rs` | modified | +7 / -6 |
| `crates/core/src/mover.rs` | deleted | +0 / -972 |
| `crates/core/src/mover/apply.rs` | added | - |
| `crates/core/src/mover/copy_verify.rs` | added | - |
| `crates/core/src/mover/mod.rs` | added | - |
| `crates/core/src/mover/names.rs` | added | - |
| `crates/core/src/mover/plan.rs` | added | - |
| `crates/core/src/mover/undo.rs` | added | - |
| `crates/core/src/service.rs` | deleted | +0 / -699 |
| `crates/core/src/service/dto.rs` | added | - |
| `crates/core/src/service/map.rs` | added | - |
| `crates/core/src/service/mod.rs` | added | - |
| `crates/core/src/service_classify.rs` | deleted | +0 / -717 |
| `crates/core/src/service_classify/ctx.rs` | added | - |
| `crates/core/src/service_classify/mod.rs` | added | - |
| `crates/core/src/service_classify/suggest.rs` | added | - |
| `crates/core/src/service_classify/topics.rs` | added | - |
| `crates/core/src/service_move.rs` | modified | +3 / -17 |
| `crates/core/src/service_rename.rs` | modified | +2 / -6 |
| `docs/02-requirements.md` | modified | +10 / -3 |
| `docs/03-architecture.md` | modified | +82 / -38 |
| `docs/04-duplicate-detection.md` | modified | +4 / -4 |
| `docs/05-classification.md` | modified | +5 / -5 |
| `docs/06-ux-flow.md` | modified | +6 / -3 |
| `docs/07-roadmap.md` | modified | +11 / -2 |
| `docs/08-risks-open-questions.md` | modified | +14 / -6 |
| `docs/09-formats-and-test-data.md` | modified | +2 / -2 |
| `docs/10-multi-drive-and-pcloud.md` | modified | +2 / -0 |
| `docs/11-user-guide.md` | modified | +10 / -4 |
| `docs/spikes/s1-metadata.md` | modified | +1 / -1 |
| `spikes/archive/s1-metadata/Cargo.lock` | added | - |
| `spikes/archive/s1-metadata/Cargo.toml` | added | - |
| `spikes/archive/s1-metadata/src/bin/probe.rs` | added | - |
| `spikes/archive/s1-metadata/src/lib.rs` | added | - |
| `spikes/archive/s1-metadata/tests/formats.rs` | added | - |
| `spikes/s1-metadata/Cargo.lock` | deleted | +0 / -1238 |
| `spikes/s1-metadata/Cargo.toml` | deleted | +0 / -16 |
| `spikes/s1-metadata/src/bin/probe.rs` | deleted | +0 / -164 |
| `spikes/s1-metadata/src/lib.rs` | deleted | +0 / -207 |
| `spikes/s1-metadata/tests/formats.rs` | deleted | +0 / -195 |
| `tools/check_docs.py` | added | - |
| `ui/tests/contract.test.ts` | modified | +1 / -1 |

## Acceptance criteria

- [x] `ac-1` (met): Tách mover.rs, service.rs và service_classify.rs thành các module con có tệp nhỏ hơn 500 dòng mỗi tệp; mọi test hiện có chạy xanh mà không đổi hành vi (chỉ được sửa đường dẫn import trong test) và API công khai mà src-tauri dùng không đổi.
- [x] `ac-2` (met): Thu hẹp pub trong crates/core/src/lib.rs: module chỉ dùng nội bộ chuyển thành pub(crate) hoặc #[doc(hidden)] (testing); src-tauri và test vẫn biên dịch; gộp ánh xạ DTO lặp trong service.rs/service_move.rs thành hàm dùng chung.
- [x] `ac-3` (met): spikes/s1-metadata được chuyển sang spikes/archive/s1-metadata, Cargo.toml exclude và mọi liên kết trong docs/ trỏ đúng; spikes/s3-drives giữ nguyên.
- [x] `ac-4` (met): README.md phản ánh v1.0: bỏ dòng giai đoạn tài liệu, mục lục có tài liệu 11, có yêu cầu hệ thống, cách build/chạy/test/e2e, cấu trúc thư mục, đóng gói NSIS; mọi lệnh trong README đã chạy thử hoặc đối chiếu với Cargo.toml, package.json, tauri.conf.json.
- [x] `ac-5` (met): docs/01..11 khớp code: cập nhật 03-architecture (module sau refactor, migration V9, batch_cancel, cache embed, WriteBatch, BO_DATA_DIR), 07-roadmap (trạng thái), 08-risks (rủi ro review đã xử lý/còn lại) và các chỗ lệch tìm thấy; có script tools/check_docs.py kiểm liên kết tương đối và đường dẫn tệp nhắc trong README/docs, chạy exit 0.

## Required checks

- [x] `check-suite` (full): Toàn bộ test dự án — pass (2026-12-17 22:31:07 +07:00)
- [x] `chk-docs` (focused): Kiểm liên kết tài liệu — pass (2026-12-17 22:29:48 +07:00)
- [x] `chk-lint` (full): Clippy sạch — pass (2026-12-17 22:31:09 +07:00)
- [x] `chk-fmt` (full): Định dạng rustfmt — pass (2026-12-17 22:31:11 +07:00)
- [x] `chk-core` (focused): Test lõi bo_core — pass (2026-12-17 22:30:35 +07:00)
- [x] `chk-ui` (focused): Test UI vitest (contract test đọc Rust sau khi tách module) — pass (2026-12-17 22:30:50 +07:00)

## Evidence

- skipped (2026-12-17 22:29:35 +07:00): Task contract revised at persisted replan: Test hợp đồng UI đọc nguồn Rust nên phải chạy lại sau khi tách module
- `chk-docs` — pass (2026-12-17 22:29:48 +07:00): python tools/check_docs.py — exit 0
- `chk-core` — pass (2026-12-17 22:30:35 +07:00): cargo test -p bo_core — exit 0
- `chk-ui` — pass (2026-12-17 22:30:50 +07:00): npm test — exit 0
- `check-suite` — pass (2026-12-17 22:31:07 +07:00): cargo test — exit 0
- `chk-lint` — pass (2026-12-17 22:31:09 +07:00): cargo clippy --workspace --all-targets -- -D warnings — exit 0
- `chk-fmt` — pass (2026-12-17 22:31:11 +07:00): cargo fmt --check — exit 0
