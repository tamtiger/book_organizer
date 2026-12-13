# Vector nội dung cục bộ, tín hiệu ngữ nghĩa và báo cáo độ chính xác

- **ID:** 20261214-022948-core-embed-signal
- **Mode:** full
- **Epic:** 20261214-022947-v04-semantic
- **Status:** completed/finishing
- **Created:** 2026-12-14 02:29:48 +07:00
- **Updated:** 2026-12-14 02:35:02 +07:00

**Verdict:** PASS — all acceptance criteria met or waived

## Summary

| Item | Progress | Details |
| --- | --- | --- |
| Acceptance criteria | 100% | 5/5 met or waived |
| Required checks | 100% | 5/5 passed |
| Residual risks | 1 | r-residual: low |

## Goal

Vector nội dung cục bộ, tín hiệu ngữ nghĩa và báo cáo độ chính xác

## Artifacts

- [`prd.md`](./prd.md) — outcome, scope, acceptance criteria narrative.
- [`plan.md`](./plan.md) — implementation checklist and slices.

## Code impact

| File | Status | Changes |
| --- | --- | --- |
| `crates/core/src/classify.rs` | modified | +35 / -0 |
| `crates/core/src/embed.rs` | added | - |
| `crates/core/src/lib.rs` | modified | +2 / -0 |
| `crates/core/src/service.rs` | modified | +1 / -0 |
| `crates/core/src/service_classify.rs` | modified | +130 / -61 |
| `crates/core/src/service_semantic.rs` | added | - |
| `crates/core/tests/classify.rs` | modified | +1 / -0 |
| `crates/core/tests/embed.rs` | added | - |
| `crates/core/tests/semantic.rs` | added | - |

## Acceptance criteria

- [x] `ac-1` (met): Vector nội dung cục bộ: `embed` băm từ và n-gram ký tự của tiêu đề/chủ đề thành vector thưa chuẩn hóa, không phụ thuộc thư viện ngoài; kết quả xác định, không phân biệt dấu/hoa thường, bỏ từ vô nghĩa; `cosine` và `Centroid` (kể cả bỏ-một-phần-tử) khớp phép tính tường minh; sách liên quan gần nhau hơn sách không liên quan.
- [x] `ac-2` (met): Tín hiệu `semantic` trong `suggest`: chỉ tính khi chủ đề có đủ ví dụ (từ 3 sách đã gán), độ mạnh tăng theo độ giống giữa ngưỡng sàn và ngưỡng đầy, kết hợp noisy-or với các tín hiệu khác, và lý do nêu số sách, tên chủ đề và phần trăm giống.
- [x] `ac-3` (met): `suggestions` dùng nội dung các sách đã gán tay làm ví dụ: sách chưa gán được gợi ý đúng chủ đề kèm lý do `semantic`; chủ đề ít ví dụ hoặc sách lạ thì không gán bừa.
- [x] `ac-4` (met): `classification_report` đo độ chính xác và độ phủ bằng cách bỏ-một-cuốn (không dùng nhãn của chính nó, không dùng quy tắc học), trả số sách đã gán, số dự đoán chắc chắn, số đúng, accuracy, coverage và thống kê theo mức; DTO camelCase.
- [x] `ac-5` (met): Toàn bộ test Rust, rustfmt và clippy đều sạch.

## Required checks

- [x] `check-1` (focused): Test vector nội dung (ac-1) — pass (2026-12-14 02:33:40 +07:00)
- [x] `check-2` (focused): Test tín hiệu, gợi ý và báo cáo (ac-2..ac-4) — pass (2026-12-14 02:33:44 +07:00)
- [x] `check-3` (focused): rustfmt (ac-5) — pass (2026-12-14 02:33:46 +07:00)
- [x] `check-4` (focused): clippy (ac-5) — pass (2026-12-14 02:33:57 +07:00)
- [x] `check-5` (full): Toàn bộ test workspace (ac-5) — pass (2026-12-14 02:34:42 +07:00)

## Decisions

- **d-hashed-embed** — Dùng vector băm n-gram thay vì mô hình ONNX tải về
  - _Why:_ Không cần tải mô hình hay kết nối ngoài, tức thì trên CPU, học từ chính sách người dùng đã gán; có thể thay bằng mô hình thần kinh sau mà không đổi nơi gọi
- **d-leave-one-out** — Đo bằng bỏ-một-cuốn trên sách đã gán tay
  - _Why:_ Có số liệu độ chính xác thật mà không cần tập mẫu riêng

## Residual risks

- **r-residual** (low) — Vector băm n-gram kém mô hình thần kinh ở đồng nghĩa; độ chính xác chỉ đo trên sách đã gán tay; tính vector theo yêu cầu chưa đo trên kho lớn (v1.0)

## Evidence

- `check-1` — pass (2026-12-14 02:33:40 +07:00): cargo test -p bo_core --test embed — exit 0
- `check-2` — pass (2026-12-14 02:33:44 +07:00): cargo test -p bo_core --test semantic — exit 0
- `check-3` — pass (2026-12-14 02:33:46 +07:00): cargo fmt --all --check — exit 0
- `check-4` — pass (2026-12-14 02:33:57 +07:00): cargo clippy --workspace --all-targets -j 2 -- -D warnings — exit 0
- `check-5` — pass (2026-12-14 02:34:42 +07:00): cargo test — exit 0
