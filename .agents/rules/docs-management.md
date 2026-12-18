---
trigger: model_decision
description: Quy tắc quản lý 3 ngăn kéo tài liệu (.skai-ai/), chống trùng lặp, không sinh file rác ngoài gốc, và cập nhật 4 điểm chạm khi chạy /end_session hoặc sửa tài liệu.
---
# SKAAA AI DOCUMENTATION MANAGEMENT (docs-management.md)
@target: Toàn bộ AI Agents | @trigger: /end_session hoặc bất kỳ cập nhật tài liệu nào

## 1. THIẾT QUÂN LUẬT KHÔNG RÁC (ZERO-TRASH DIRECTIVE)
Mọi tài liệu bắt buộc nằm gọn trong 3 ngăn kéo của `.skai-ai/`:

```text
.skai-ai/
├── 1-overview/
│   ├── system_map.md           (Bản đồ kiến trúc, trạng thái module, roadmap)
│   ├── scene_ir_spec.md        (Đặc tả Scene IR — nguồn chân lý của schema)
│   ├── feature_map.md          (Bản đồ tính năng SK-01..SK-0N)
│   ├── features/               (Kịch bản nghiệm thu từng tính năng)
│   └── project-managers/       (Kế hoạch chi tiết từng Phase)
├── 2-memory/
│   ├── decision-log.md         (Quyết định kiến trúc bất biến)
│   ├── checkpoint.md           (Bàn giao ca kíp + Git branch)
│   └── archive/                (Lưu trữ; gồm darkworks-legacy/ của dự án trước)
└── 3-modules/
    ├── scene/                  (Scene IR: Document, Layer, Content, validate, patch)
    ├── raster2d/               (gradient, stroke, mask, blend, compositing)
    ├── text-engine/            (vendor crates/text: shaping, layout, glyph mask)
    ├── render/                 (Document → RGBA8, supersample, tất định)
    ├── export/                 (PNG/JPEG/WebP/TIFF/BMP)
    ├── ai/                     (Provider, prompt, validator, patch, MCP)
    └── ui/                     (egui editor: viewport, handles, layers, inspector)
```

## 2. QUY TRÌNH GHI ĐÈ CHỐNG LỖI (ANTI-DUPLICATION PROTOCOL)
- Trước khi cập nhật bất kỳ tài liệu nào, AI BẮT BUỘC đọc nội dung hiện tại của file đó.
- **Nghiêm cấm:** tạo file mới trùng lặp nội dung với file trung tâm. Cập nhật trực tiếp vào file đã có.

## 3. LUẬT NGUYÊN TẮC /END_SESSION
Cập nhật tối đa 4 điểm chạm:
1. `1-overview/system_map.md`: trạng thái module (🔴 ➔ 🟡 ➔ 🟢) + Recent Logs.
2. `2-memory/decision-log.md`: quyết định kiến trúc mới được duyệt.
3. `2-memory/checkpoint.md`: tiến độ dở dang + Git branch.
4. `3-modules/[module]/architecture.md`: cập nhật nếu module thay đổi lớn.

## 4. HẠN CHẾ SINH FILE RÁC NGOÀI GỐC (ANTI-CLUTTER DIRECTIVE)
- Tuyệt đối KHÔNG tự ý tạo file `.md` ở thư mục gốc hoặc ngoài 3 ngăn kéo của `.skai-ai/`.
- Ngoại lệ duy nhất: `AGENTS.md`, `README.md` ở gốc dự án.
- Muốn tạo file ngoài cấu trúc ⇒ **hỏi Người Dùng trước**.
