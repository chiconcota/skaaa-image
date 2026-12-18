# BẢN ĐỒ TÍNH NĂNG: SKAAA IMAGE (feature_map.md)
@project: SKAAA IMAGE | @status: Giai đoạn 0 — chưa có mã nguồn

> Mỗi tính năng có một kịch bản nghiệm thu tại `.skai-ai/1-overview/features/` khi bắt đầu triển khai.
> Trạng thái: ⚪ Sắp tới | 🟡 Đang làm | 🟢 Nghiệm thu xong

| Mã | Tính năng | Chặng | Trạng thái | Mô tả |
| :--- | :--- | :---: | :---: | :--- |
| `SK-01` | Scene IR & Validate | 1 | ⚪ | `project.json` parse, validate 9 mã lỗi, JSON pointer |
| `SK-02` | Render Text & Shape | 1 | ⚪ | Chữ (fill/stroke/shadow) + rect/ellipse/line + gradient |
| `SK-03` | Render Ảnh (Asset) | 1 | ⚪ | Nạp ảnh theo `asset.id`, `fit` cover/contain/stretch, mask |
| `SK-04` | Xuất File Tất Định | 1 | ⚪ | PNG/JPEG/WebP, 1x–8x, pixel hash ổn định giữa các lần chạy |
| `SK-05` | CLI Headless | 1 | ⚪ | `skaaa render project.json -o out.png --scale 4` |
| `SK-06` | Editor Canvas & Handles | 2 | ⚪ | Chọn, kéo, 8 handle resize, xoay, snap, guide, phím mũi tên |
| `SK-07` | Panel Layers | 2 | ⚪ | Đổi thứ tự, ẩn/hiện, khoá, đổi tên, opacity, blend, group |
| `SK-08` | Inspector | 2 | ⚪ | Control 1:1 với field IR; color picker; eyedropper |
| `SK-09` | Undo / Redo | 2 | ⚪ | 50 bước, phủ mọi thao tác document |
| `SK-10` | AI Sinh Ảnh Từ Prompt | 3 | ⚪ | Prompt + ảnh tham chiếu → JSON Scene + ảnh nền |
| `SK-11` | Validator + Self-Repair | 3 | ⚪ | AI trả JSON sai → gửi lỗi lại, tối đa 3 vòng |
| `SK-12` | Tinh Chỉnh Bằng JSON Patch | 3 | ⚪ | Panel diff, tick từng dòng, tôn trọng `locked_fields` |
| `SK-13` | Field Lock | 3 | ⚪ | Sửa tay ⇒ tự khoá field; AI không ghi đè |
| `SK-14` | MCP Server | 4 | ⚪ | Agent mở app và gọi `scene.apply_patch`, `render.export` |
| `SK-15` | SVG Path Import | 4 | ⚪ | Parse `.svg` → `Content::Path` (không render bằng resvg) |
| `SK-16` | Batch Render | 4 | ⚪ | Nhiều `project.json` → nhiều ảnh, song song `rayon` |

---

## So sánh với app HTML cũ

| Việc bạn làm ở app cũ | Ở Skaaa Image |
| :--- | :--- |
| AI viết HTML/CSS/JS canvas | AI viết `project.json` |
| Dán code vào converter | Không còn converter |
| Sửa vị trí/size/text/màu bằng cách sửa code | Handle + Inspector + gõ tại chỗ |
| Truyền ảnh hay lỗi (base64, tainted, race) | File trên đĩa + `asset.id` |
| Không hoàn tác được | `Ctrl+Z` 50 bước |
| Render khác nhau mỗi lần | Pixel hash cố định |
