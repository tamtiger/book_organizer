# Tách module core và bớt lặp ở lớp lệnh

- **ID:** 20261222-211908-core-refactor
- **Mode:** full
- **Epic:** 20261222-211848-ui-test-roadmap
- **Status:** completed/finishing
- **Created:** 2026-12-22 21:18:48 +07:00
- **Updated:** 2026-12-22 22:56:08 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 3/3 met or waived |
| Required checks | 100% | 6/6 passed |

## Goal

Tách `topics.rs` theo trách nhiệm và giảm chỗ `mockApi.ts` lệch app thật, không đổi hành vi; chạy lại toàn bộ bảng phủ.

## Non-goals

- Không đổi hành vi, DTO hay schema.
- Không thêm công cụ sinh mã.

## Relevant paths

- `crates/core/src/service_classify`
- `tools/e2e`
- `ui/src/api.ts`
- `ui/src/mockApi.ts`

## Relevant specs

- `.harnix/spec/guides/common.md`

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `CHANGELOG.md` | modified | +8 / -0 |
| `Cargo.lock` | modified | +2 / -2 |
| `crates/core/Cargo.toml` | modified | +1 / -1 |
| `crates/core/src/service_classify/ctx.rs` | modified | +0 / -99 |
| `crates/core/src/service_classify/mod.rs` | modified | +3 / -1 |
| `crates/core/src/service_classify/semantic_index.rs` | added | - |
| `crates/core/src/service_classify/topics.rs` | deleted | +0 / -842 |
| `crates/core/src/service_classify/topics/assign.rs` | added | - |
| `crates/core/src/service_classify/topics/crud.rs` | added | - |
| `crates/core/src/service_classify/topics/migrations.rs` | added | - |
| `crates/core/src/service_classify/topics/mod.rs` | added | - |
| `crates/core/src/service_classify/topics/template.rs` | added | - |
| `src-tauri/Cargo.toml` | modified | +1 / -1 |
| `src-tauri/tauri.conf.json` | modified | +1 / -1 |
| `tools/e2e/ui_all.mjs` | added | - |
| `ui/package-lock.json` | modified | +2 / -2 |
| `ui/package.json` | modified | +1 / -1 |
| `ui/tests/commands.test.ts` | added | - |

## Acceptance criteria

- [x] `ac-1` (met): Không file nào dưới `crates/core/src/service_classify` dài quá 400 dòng và migration nằm ở module riêng; toàn bộ test core đạt mà không sửa test hành vi.
- [x] `ac-2` (met): Có test đối chiếu mọi lệnh trong `api.ts` với lệnh đăng ký ở `src-tauri/src/lib.rs` và với `mockApi.ts`; thiếu hoặc thừa thì test fail.
- [x] `ac-3` (met): Chạy lại mọi kịch bản `tools/e2e/ui_*.mjs` trên app thật đều đạt, và `CHANGELOG.md` ghi bản phát hành của epic.

## Required checks

- [x] `chk-1` (focused): Test core sau khi tách — pass (2026-12-22 22:52:29 +07:00)
- [x] `chk-2` (focused): Test hợp đồng lệnh và mock — pass (2026-12-22 22:52:36 +07:00)
- [x] `chk-3` (focused): Chạy toàn bộ kịch bản app thật — pass (2026-12-22 22:53:59 +07:00)
- [x] `chk-suite` (full): Toàn bộ test Rust — pass (2026-12-22 22:55:14 +07:00)
- [x] `chk-ui` (full): Toàn bộ test UI và kiểm tra kiểu — pass (2026-12-22 22:55:37 +07:00)
- [x] `chk-lint` (full): Clippy và định dạng — pass (2026-12-22 22:55:49 +07:00)

## Evidence

- `chk-1` — pass (2026-12-22 22:52:29 +07:00): cargo test -p bo_core --test topics --test suggestions --test migration --test classify --test semantic — exit 0
- `chk-2` — pass (2026-12-22 22:52:36 +07:00): npm --prefix ui run test -- tests/contract.test.ts tests/mockapi.test.ts — exit 0
- `chk-3` — pass (2026-12-22 22:53:59 +07:00): node tools/e2e/ui_all.mjs — exit 0
- `chk-suite` — pass (2026-12-22 22:55:14 +07:00): cargo test — exit 0
- `chk-ui` — pass (2026-12-22 22:55:37 +07:00): bash -c npm --prefix ui run test && npm --prefix ui run build — exit 0
- `chk-lint` — pass (2026-12-22 22:55:49 +07:00): bash -c cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check — exit 0
