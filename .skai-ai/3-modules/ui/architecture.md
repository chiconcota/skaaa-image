# MODULE: UI EDITOR (`crates/ui`) — L4
@crate: `skai-ui` | @layer: L4 | @status: 🔴 Chưa viết

## 1. VAI TRÒ
Nơi con người can thiệp. Mỗi field của Scene IR có đúng **một** control ở đây.
Nguyên tắc: **control không tồn tại thì field không nên tồn tại.**

## 2. PHỤ THUỘC
- ✅ `egui`/`eframe`, `skai-scene`, `skai-render` (preview), `filmcraft-text` (measure), `filmcraft-geom`
- ❌ `skai-ai` (gọi qua trait để test được), `skai-export` (gọi qua trait)

## 3. BỐ CỤC
```text
┌───────────────┬──────────────────────────┬─────────────────┐
│ Layers        │                          │ Inspector       │
│  (trái)       │      Canvas viewport     │  (phải)         │
│               │  (zoom/pan, handles)     │  1:1 với IR     │
├───────────────┴──────────────────────────┴─────────────────┤
│ Assets bin   │  AI prompt box  │  Patch diff  │  Status bar │
└────────────────────────────────────────────────────────────┘
```

## 4. CẤU TRÚC FILE
```text
crates/ui/src/
├── app.rs             # SkaaaApp: state, layout, dock
├── canvas.rs          # viewport: zoom, pan, render preview nền
├── canvas/            # hit_test.rs, handles.rs, snap.rs, guides.rs
├── layers_panel.rs    # reorder, visibility, lock, rename, opacity, blend
├── inspector.rs       # sinh control từ Content enum
├── inspector/         # text.rs, shape.rs, image.rs, path.rs, group.rs, paint.rs
├── assets_panel.rs    # import, replace, delete guard
├── ai_panel.rs        # prompt, provider status, patch diff + tick
├── undo.rs            # snapshot stack 50 bước
└── state.rs           # selection, focus, drag state
```

## 5. MAPPING FIELD → CONTROL (BẮT BUỘC ĐẦY ĐỦ)

| Field IR | Control |
|---|---|
| `transform.x/y` | 2 ô số + kéo layer |
| `transform.scale_x/y` | 8 handle + 2 ô số + lock tỉ lệ |
| `transform.rotation` | handle xoay + ô số (độ) |
| `transform.anchor` | combo 9 điểm |
| `opacity` | thanh trượt 0–1 |
| `blend` | combo 13 mode |
| `visible` / `locked` | icon con mắt / ổ khoá |
| `name` | nhãn sửa được (F2) |
| `content.text` | nháy đúp trên canvas → gõ tại chỗ (caret thật) |
| `content.font/weight/italic/size/...` | Inspector mục Text |
| `content.fill` | color picker + eyedropper + gradient editor |
| `content.stroke/shadow` | Inspector mục Stroke/Shadow |
| `content.asset` | nút Replace ảnh (giữ transform) |
| `locked_fields` | icon 🔒 cạnh từng field, click để mở |

## 6. LUẬT
1. **Không có struct song song.** UI đọc/ghi thẳng `Document`; state tạm (drag delta) giữ riêng rồi commit khi thả chuột.
2. **Undo phủ mọi thao tác**: trước mỗi mutation push snapshot. Gộp drag thành 1 bước (commit khi `drag_stopped`).
3. **Không chặn UI thread**: preview render ở thread nền, kích thước giảm (1/2 hoặc 1/4); hiện "đang render" nếu chậm.
4. **Snap có thể tắt** (`Ctrl` khi kéo); guide chỉ vẽ, không sửa dữ liệu.
5. **Xoá asset** phải chặn nếu còn layer tham chiếu; hiện cảnh báo liệt kê layer.
6. Sửa tay field nào ⇒ tự thêm vào `locked_fields` (xem `decision-log.md` #5) + hiện icon 🔒.

## 7. TEST
- Chọn layer theo bounding box thật (text nhiều dòng, shape xoay).
- Kéo 1 layer rồi `Ctrl+Z` → toạ độ trở lại đúng giá trị cũ.
- Sửa `content.text` → `locked_fields` chứa `content.text`.
- Đổi `opacity` → preview + lần render sau khớp nhau.
