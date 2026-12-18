---
name: end_session
description: Kết thúc ca làm việc của Skaaa (chạy E2E audit, cập nhật 4 điểm chạm, niêm phong checkpoint)
---

# KẾT THÚC CA LÀM VIỆC (/end_session)
@trigger: kết thúc ca hoặc hoàn thành một cột mốc

> Mục tiêu: ca sau đọc `checkpoint.md` là làm được ngay trong 3 giây.

---

## BƯỚC 1: KIỂM TOÁN (AUDIT)
```bash
python3 .agents/harness/run_e2e_audit.py
```
- Mọi cổng phải `PASS` hoặc `SKIP` có lý do. **Cấm** kết ca khi có `FAIL`.
- Nếu chưa có workspace: chấp nhận `SKIP`, nhưng phải ghi rõ trong checkpoint.
- Cổng `render determinism` là cổng quan trọng nhất — không được bỏ qua khi đã có binary.

## BƯỚC 2: CẬP NHẬT 4 ĐIỂM CHẠM (tối đa, không hơn)
1. `.skai-ai/3-modules/<module>/architecture.md` — struct/hàm/luồng mới.
2. `.skai-ai/2-memory/decision-log.md` — chỉ khi có quyết định kiến trúc mới.
3. `.skai-ai/1-overview/system_map.md` — đổi trạng thái module + 1 dòng Recent Logs.
4. `.skai-ai/2-memory/checkpoint.md` — **ghi đè**, gồm: trạng thái, file đã đổi, lỗi đã giải, việc kế tiếp, nhánh Git.

## BƯỚC 3: BÀI HỌC KINH NGHIỆM
- Lỗi cục bộ hoặc đã có test chặn ⇒ chỉ ghi vào `checkpoint.md`.
- Bẫy lặp lại chưa có test/lint chặn ⇒ dự thảo **1–2 dòng**, **xin phép Người Dùng** rồi mới thêm vào `.agents/rules/scope-<miền>.md` (cục bộ) hoặc `improve.md` (toàn cục).
- Rà xoá quy tắc đã hết hiệu lực.

## BƯỚC 4: XÁC NHẬN
- Xin ý kiến Người Dùng trước khi `git commit` / `git push`.
- Báo: "Sổ bộ nhớ Skaaa đã niêm phong. Ca làm việc kết thúc."
