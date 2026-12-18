---
name: start_session
description: Bắt đầu ca làm việc của Skaaa (nạp checkpoint, system map, đặc tả Scene IR, xác định module & nhánh Git)
---

# BẮT ĐẦU CA LÀM VIỆC (/start_session)
@trigger: bắt đầu ca mới hoặc chuyển ngữ cảnh lớn

> Mục tiêu: nạp đúng 4 tài liệu, xác định module mục tiêu, không đọc tràn lan.

---

## BƯỚC 1: NẠP BỘ NHỚ (CONTEXT LOADING)
Đọc theo thứ tự:

1. `.skai-ai/2-memory/checkpoint.md` — **đọc đầu tiên**: việc đang dở, bug, nhánh Git.
2. `.skai-ai/1-overview/system_map.md` — trạng thái module (🔴/🟡/🟢) và chặng hiện tại.
3. `.skai-ai/2-memory/decision-log.md` — 12 quyết định bất biến. Không hỏi lại điều đã chốt.
4. `.skai-ai/1-overview/scene_ir_spec.md` — **chỉ đọc phần liên quan** nếu ca này đụng schema.

*(`AGENTS.md`, `improve.md`, `rust-architect.md`, `skaaa-system-rules.md` tự nạp `always_on` — không đọc lại. `scope-*.md` tự nạp theo glob.)*

## BƯỚC 2: XÁC ĐỊNH MODULE & NHÁNH GIT
1. `git status` / `git branch`. Nếu chưa có repo, báo Người Dùng.
2. Chọn module mục tiêu trong danh sách **duy nhất** này:

   | Module | Crate | Chịu trách nhiệm |
   |---|---|---|
   | `scene` | `skai-scene` | Scene IR, validate, JSON Patch |
   | `raster2d` | `skai-raster2d` | gradient, stroke, mask, blend, compositing |
   | `text-engine` | `filmcraft-text` (vendor) | shaping, layout, glyph mask |
   | `render` | `skai-render` | Document → RGBA8 |
   | `export` | `skai-export` | PNG/JPEG/WebP/TIFF/BMP |
   | `ai` | `skai-ai` | provider, prompt, validator, patch, MCP |
   | `ui` | `skai-ui` | egui editor |

3. Thống nhất với Người Dùng: làm trên `main` hay `feature/<ten-module>`.

## BƯỚC 3: NẠP TÀI LIỆU MODULE (CONTEXT SWITCHING)
Chỉ đọc `.skai-ai/3-modules/<module>/architecture.md` của module mục tiêu.
Không đọc tài liệu module khác — tràn ngữ cảnh là lỗi, không phải cẩn thận.

## BƯỚC 4: BÁO CÁO SẴN SÀNG
Trả lời ngắn:
- Đã nạp `checkpoint.md`, `system_map.md`, `decision-log.md`.
- Nhánh Git: `[tên-nhánh]` (hoặc "chưa có repo").
- Module mục tiêu: `[tên-module]` — trạng thái `🔴/🟡/🟢`.
- Việc kế tiếp theo `master-plan.md`: `[Task X.Y]`.
- Sẵn sàng nhận lệnh.
