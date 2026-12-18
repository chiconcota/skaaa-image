---
description: Bắt đầu ca làm việc của Skaaa (nạp checkpoint, system map, Scene IR, xác định module & nhánh Git)
---

# /start_session

1. **Nạp bộ nhớ (theo thứ tự):**
   - `.skai-ai/2-memory/checkpoint.md` — **đọc đầu tiên**: việc dở, bug, nhánh Git.
   - `.skai-ai/1-overview/system_map.md` — trạng thái module (🔴/🟡/🟢), chặng hiện tại.
   - `.skai-ai/2-memory/decision-log.md` — 12 quyết định bất biến; không hỏi lại điều đã chốt.
   - `.skai-ai/1-overview/scene_ir_spec.md` — chỉ đọc phần liên quan nếu ca này đụng schema.
   *(Không đọc lại `AGENTS.md` / `improve.md` / `rust-architect.md` / `skaaa-system-rules.md` — đã tự nạp.)*

2. **Xác định module & nhánh:**
   - `git status` / `git branch`.
   - Module mục tiêu, chọn **một** trong: `scene`, `raster2d`, `text-engine` (vendor), `render`, `export`, `ai`, `ui`.
   - Thống nhất `main` hay `feature/<ten-module>`.

3. **Nạp tài liệu module:** chỉ đọc `.skai-ai/3-modules/<module>/architecture.md`. Không đọc module khác.

4. **Báo cáo sẵn sàng:**
   "Đã nạp checkpoint + system_map + decision-log. Nhánh: `[x]`. Module: `[y]` (trạng thái 🔴/🟡/🟢). Việc kế tiếp theo master-plan: `Task [n.m]`. Sẵn sàng nhận lệnh."
