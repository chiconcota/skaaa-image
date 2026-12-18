---
description: Kết thúc ca làm việc Skaaa (E2E audit, 4 điểm chạm, niêm phong checkpoint)
---

# /end_session

**Bước 1 — Kiểm toán:**
```bash
python3 .agents/harness/run_e2e_audit.py
```
Mọi cổng phải `PASS` hoặc `SKIP` có lý do. Có `FAIL` ⇒ chưa được kết ca.
Cổng `render determinism` không được bỏ qua khi binary đã tồn tại.

**Bước 2 — Cập nhật tối đa 4 điểm chạm:**
1. `.skai-ai/3-modules/<module>/architecture.md` — struct/hàm/luồng mới.
2. `.skai-ai/2-memory/decision-log.md` — chỉ khi có quyết định kiến trúc mới.
3. `.skai-ai/1-overview/system_map.md` — trạng thái module 🔴 ➔ 🟡 ➔ 🟢 + 1 dòng Recent Logs.
4. `.skai-ai/2-memory/checkpoint.md` — ghi đè, đủ 4 mục: nhánh Git & trạng thái / file đã đổi / lỗi đã giải quyết / việc kế tiếp.

**Bước 3 — Bài học:**
- Lỗi cục bộ hoặc đã có test chặn ⇒ ghi vào `checkpoint.md`.
- Bẫy lặp lại chưa có test/lint chặn ⇒ soạn 1–2 dòng, **xin phép Người Dùng** trước khi thêm vào `.agents/rules/scope-<miền>.md` hoặc `improve.md`. Rà xoá mục đã hết hiệu lực.

**Bước 4 — Xác nhận:**
- Xin ý kiến Người Dùng trước khi `git commit` / `git push`.
- Báo: "Sổ bộ nhớ Skaaa đã niêm phong. Ca làm việc kết thúc."
