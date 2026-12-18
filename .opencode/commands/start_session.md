---
description: Bắt đầu ca làm việc của Skaaa (nạp checkpoint, system map, Scene IR, xác định module & nhánh Git)
---

1. **Nạp bộ nhớ (theo thứ tự):**
   - `.skai-ai/2-memory/checkpoint.md` — **đọc đầu tiên**.
   - `.skai-ai/1-overview/system_map.md` — trạng thái module và chặng hiện tại.
   - `.skai-ai/2-memory/decision-log.md` — 12 quyết định bất biến.
   - `.skai-ai/1-overview/scene_ir_spec.md` — chỉ đọc phần liên quan nếu ca này đụng schema.
   *(Không đọc lại các file `always_on` đã tự nạp.)*

2. **Xác định module & nhánh Git:**
   - `git status` / `git branch`.
   - Chọn **một** module: `scene`, `raster2d`, `text-engine`, `render`, `export`, `ai`, `ui`.
   - Thống nhất `main` hay `feature/<ten-module>`.

3. **Nạp tài liệu module:** chỉ đọc `.skai-ai/3-modules/<module>/architecture.md`.

4. **Báo cáo sẵn sàng:** "Đã nạp checkpoint + system_map + decision-log. Nhánh: [x]. Module: [y] (🔴/🟡/🟢). Việc kế tiếp: Task [n.m]. Sẵn sàng nhận lệnh."
