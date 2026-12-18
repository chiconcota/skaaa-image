---
trigger: always_on
---
# SKAAA SYSTEM RULES (skaaa-system-rules.md)
@target: Skaaa Image | @engine: Rust + egui + CPU raster (no browser engine)

> **Tham chiếu gốc:** 7 khẩu quyết, luật Never Crash, trần **700 dòng/file** (`python3 .agents/harness/audit.py`) và SemVer tuân theo [AGENTS.md](../../AGENTS.md). Không lặp lại ở đây.

## 1. Quy Trình Phát Triển (AI Workflow Protocol)
1. **Context:** đọc `.skai-ai/2-memory/checkpoint.md` & `1-overview/system_map.md`.
2. **Isolate Memory:** chỉ đọc `.skai-ai/3-modules/[module]/` liên quan.
3. **Schema First:** thiết kế `skai-scene` struct + `serde` + validate trước khi viết renderer. Mọi field mới phải có `#[serde(default)]` để tương thích ngược.
4. **Round-trip Test:** mọi thay đổi Scene IR phải có test `parse → render → patch → render` và so sánh pixel hash.
5. **Documentation Loop:** cập nhật `3-modules/` + `decision-log.md` khi kiến trúc đổi.

## 2. Ranh Giới Crate (L0 ➔ L5)
- **L0:** `crates/scene` (`Document`, `Layer`, `Transform`, `Content`, validate, patch) — cấm `egui`/`wgpu`/`image`.
- **L1:** `crates/raster2d` (gradient, stroke, mask, blend), vendor `crates/text`, `crates/geom`, `crates/color`.
- **L2:** `crates/render` (`Document` → RGBA8), `crates/export` (encode file).
- **L3:** `crates/ai` (`AiProvider`, prompt, validator, patch, MCP).
- **L4:** `crates/ui` (`egui` editor).
- **L5:** `apps/skaaa` (desktop + CLI).

## 3. Ba Cấm Kỵ Tuyệt Đối
1. **Cấm** AI sinh HTML/CSS/JS/shader để app parse. Chỉ JSON Scene IR.
2. **Cấm** nhúng browser engine (`cef`, `webkit`, `blitz`, `stylo`, `taffy`, `servo`).
3. **Cấm** base64 ảnh trong `project.json`. Ảnh là asset file + `id` + `sha256`.
