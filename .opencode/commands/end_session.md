---
description: Kết thúc ca làm việc Skaaa (E2E audit, 4 điểm chạm, niêm phong checkpoint)
---

**Bước 1 — Kiểm toán:**
```bash
python3 .agents/harness/run_e2e_audit.py
```
Mọi cổng phải `PASS` hoặc `SKIP` có lý do. Có `FAIL` ⇒ chưa được kết ca. Cổng `render determinism` không được bỏ qua khi binary đã tồn tại.

**Bước 2 — Cập nhật tối đa 4 điểm chạm:**
1. `.skai-ai/3-modules/<module>/architecture.md`
2. `.skai-ai/2-memory/decision-log.md` (chỉ khi có quyết định mới)
3. `.skai-ai/1-overview/system_map.md` (trạng thái + 1 dòng Recent Logs)
4. `.skai-ai/2-memory/checkpoint.md` (ghi đè, đủ 4 mục: nhánh Git & trạng thái / file đã đổi / lỗi đã giải / việc kế tiếp)

**Bước 3 — Bài học:** lỗi cục bộ ghi vào `checkpoint.md`; bẫy lặp lại thì soạn 1–2 dòng và **xin phép Người Dùng** trước khi thêm vào `scope-*.md` / `improve.md`.

**Bước 4 — Xác nhận:** xin ý kiến trước khi `git commit` / `git push`; báo "Sổ bộ nhớ Skaaa đã niêm phong."
