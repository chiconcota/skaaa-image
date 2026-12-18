---
trigger: always_on
---
# GUARDRAILS PHÒNG TRÁNH LỖI TOÀN CỤC (improve.md)
@target: Toàn bộ AI Agents | @status: ALWAYS ACTIVE | @cap: Tối đa ~1.5KB (chỉ giữ quy tắc chung chưa có test/lint khóa).

- **Một struct, hai người dùng:** GUI và renderer bắt buộc đọc/ghi cùng `skai-scene::Document`. Cấm tạo struct song song "view model" rồi map tay — đó chính là lỗi làm app HTML cũ mất dữ liệu khi convert.
- **`1 File Main + 1 Folder Theo Nhóm` & Trần 700 dòng:** phân hệ mở rộng theo nhóm (`render/layers.rs + layers/`, `ui/inspector.rs + inspector/`, `scene/content.rs + content/`) giữ file main mỏng để điều phối. Chạm trần phải báo Người Dùng; Upstream giữ qua `filesize_exceptions.txt` của `python3 .agents/harness/audit.py`.
- **Tất định trước, đẹp sau:** mọi feature render mới phải có test so sánh pixel hash trên fixture `tests/fixtures/*.json` trước khi merge. Cấm dùng `HashMap` iteration order trong đường render.
- **Vòng đời quy tắc (Vào kỹ – Ra định kỳ):** chỉ thêm quy tắc 1–2 dòng khi lỗi lặp lại và chưa có test/lint chặn (bẫy riêng của từng crate đưa vào `.agents/rules/scope-*.md` với `trigger: glob`). Hễ lỗi đã khóa bằng test thì **xóa** dòng đó.
