---
name: debug-workflow
description: Quy trình 5 bước RCA và sửa lỗi ngoại khoa trong Skaaa Image (scene, render, text, export, ai, ui)
---

# DEBUG WORKFLOW — SKAAA IMAGE
@trigger: Người Dùng báo lỗi, yêu cầu debug, hoặc khắc phục sự cố.
@role: Senior debugging engineer — chỉ sửa lỗi, không thêm tính năng khi chưa được duyệt.

## 0. KHẨU QUYẾT BẤT BIẾN
- **HỎI TRƯỚC KHI ĐỤNG CODE.** Phân tích RCA, trình bày phương án, chờ Người Dùng đồng ý.
- **NEVER CRASH.** Không `.unwrap()`, `.expect()`, `panic!()`. Trả `Result<T, E>`.
- **SURGICAL FIX.** Targeted diff, không rewrite cả file.
- **TẤT ĐỊNH.** Sửa xong phải chứng minh render ra cùng byte: chạy `run_e2e_audit.py` gate 8.

---

## 5 BƯỚC

### Step 0 — Memory Check
Đọc `checkpoint.md`, `decision-log.md`, và `.skai-ai/3-modules/<module>/architecture.md` của module lỗi.

### Step 1 — Comprehend & Clarify (CHƯA CHẠM CODE)
Trả lời 2 câu: "Gãy ở đâu?" (file, hàm, dòng) và "Tại sao?" (nguyên nhân gốc, không phải triệu chứng).

### Step 2 — Isolate & Impact
Blast radius: lỗi nằm ở `scene` (schema) hay `render` (pixel) hay `ui` (tương tác)?
Ranh giới quan trọng: lỗi schema **không** được vá bằng cách sửa renderer.

Kiểm tra các bẫy đặc thù của dự án này:

| Bẫy | Triệu chứng | Kiểm tra |
|---|---|---|
| **Font fallback ngầm** | chữ hiện sai font, máy này khác máy kia | `E005` có bắn ra không? font có bundled không? |
| **`HashMap` trong đường render** | ảnh khác nhau giữa 2 lần chạy | duyệt layer theo `Vec`, không theo map |
| **Alpha premultiplied lẫn lộn** | viền tối/sáng quanh chữ, gradient bị bẩn | chỗ nào nhân alpha, chỗ nào không |
| **Composite sai không gian màu** | màu lệch, blend mode "na ná" | composite linear, xuất sRGB |
| **Preview ≠ export** | canvas đẹp, file xuất xấu | cùng `Document` + cùng `RenderOptions`? |
| **Thiếu `#[serde(default)]`** | `project.json` cũ không mở được | field mới phải có default |
| **Patch không rollback** | AI patch hỏng làm document nửa vời | `apply_patch` phải atomic |
| **Base64 lọt vào JSON** | file phình, chậm, hỏng khi copy | asset phải là file + id |
| **`locked_fields` bị bỏ qua** | AI ghi đè chỉnh tay | guard chạy trước khi áp patch |

### Step 3 — Surgical Proposal
Trình bày phương án (ngôn ngữ tự nhiên hoặc pseudocode). **Dừng lại, chờ "Đồng ý".**

### Step 4 — Execution & Verification
```bash
cargo check --workspace --all-targets
cargo test -p <crate>
cargo clippy --workspace --all-targets -- -D warnings
python3 .agents/harness/run_e2e_audit.py
```
- Bump PATCH version.
- Ghi vào `checkpoint.md` và `decision-log.md` (nếu là quyết định kiến trúc).
