---
description: Quy trình 5 bước RCA và sửa lỗi ngoại khoa trong Skaaa Image
---

# /debug-workflow

### Step 0 — Memory Check
- Đọc `.skai-ai/2-memory/checkpoint.md`, `decision-log.md`.
- Xác định module lỗi ➔ chỉ đọc `.skai-ai/3-modules/<module>/architecture.md`.

### Step 1 — Comprehend & Clarify (CHƯA CHẠM CODE)
- "Gãy ở đâu?" — file, hàm, số dòng.
- "Tại sao?" — nguyên nhân gốc, không mô tả triệu chứng.
- Thiếu dữ liệu ⇒ đề xuất thêm log (`tracing::debug!`), đừng đoán.

### Step 2 — Isolate & Impact
- Blast radius: `scene` (schema) / `raster2d` (pixel) / `render` (composite) / `ui` (tương tác).
- Lỗi schema **không** được vá bằng cách sửa renderer.
- Đối chiếu bảng bẫy: font fallback ngầm, `HashMap` trong đường render, alpha premultiplied lẫn lộn, composite sai không gian màu, preview ≠ export, thiếu `#[serde(default)]`, patch không rollback, base64 lọt vào JSON, `locked_fields` bị bỏ qua.

### Step 3 — Surgical Solution Proposal
Trình bày phương án. **BẮT BUỘC chờ Người Dùng đồng ý** mới gõ code.

### Step 4 — Execution & Verification
- Targeted diff, không rewrite cả file.
- `cargo check --workspace --all-targets`, `cargo test -p <crate>`, `cargo clippy --workspace --all-targets -- -D warnings`.
- `python3 .agents/harness/run_e2e_audit.py` (gate determinism phải xanh).
- Bump PATCH; ghi `checkpoint.md`.
