# MODULE: TEXT ENGINE (`crates/text`) — L1 VENDOR
@crate: `filmcraft-text` | @layer: L1 | @status: 🟢 Đã hoàn chỉnh ở FilmCraft (chờ copy)

## 1. VAI TRÒ
Toàn bộ việc chữ: font catalog, shaping OpenType, bidi, ngắt dòng, layout paragraph, rasterize glyph thành coverage mask, stroke/blur/offset trên mask.

## 2. VÌ SAO KHÔNG VIẾT LẠI
Shaping + bidi + line-break là 3 bài toán đã có chuẩn (HarfBuzz, UAX #9, UAX #14). Thư viện này đã giải và có test perf. Viết lại = 1–2 tuần vô ích và gần như chắc chắn tệ hơn.

## 3. THÀNH PHẦN ĐANG CÓ
| File | Nội dung |
|---|---|
| `fonts.rs` | Font database: bundled OFL (Inter, JetBrains Mono, Noto Serif) + system font, resolve family/style, synthetic bold/italic, per-char fallback |
| `layout.rs` + `layout/` | `harfrust` shaping (kerning, ligature, script phức tạp), bidi, line break, paragraph, style run, **caret + hit-test**, cache |
| `raster.rs` | Rasterizer path tự viết: anti-alias linear coverage, `Path`, `Mask`, `Xform`, `fill` |
| `render.rs` | Glyph outline + glyph mask cache (sub-pixel), vẽ layout dưới affine transform |
| `mask.rs` | Stroke (outer/centre/inner qua distance transform), blur, offset |
| `sfnt.rs` | Đọc bảng font |

## 4. API SẼ DÙNG
```rust
use filmcraft_text::{layout, measure, TextStyle, ParagraphStyle, Align, render};

let laid_out = layout(text, &style, &para);          // shaping + wrap
let (mask, w, h) = render::rasterize(&laid_out, &render::at(x, y));  // coverage mask
```
`mask` là coverage 8-bit → `skai-raster2d` nhuộm màu (fill/stroke/shadow) rồi composite.

## 5. LUẬT KHI DÙNG (VENDOR)
1. **Không sửa file trong `crates/text/`.** Cần hành vi mới ⇒ bọc ngoài ở `skai-render`/`skai-ui`.
2. Ghi vào `.agents/harness/filesize_exceptions.txt` (VENDOR EXEMPT) — file gốc có thể > 700 dòng.
3. **Font phải bundled** để render tất định. Font hệ thống chỉ dùng khi Người Dùng chủ động chọn, và phải ghi cảnh báo vào `project.json` (field `font_source`).
4. Thiếu font ⇒ `ValidationError E005` kèm tên font + đường dẫn layer, **không** fallback im lặng.

## 6. VIỆC PHẢI LÀM KHI COPY
- [ ] Copy `crates/text/` nguyên trạng (không đổi 1 dòng).
- [ ] Copy `crates/geom/`, `crates/color/`, `craft-font-catalog` (nếu `text` phụ thuộc).
- [ ] Kiểm tra `cargo tree -p filmcraft-text` không kéo theo crate video.
- [ ] Test: layout 1 câu tiếng Việt có dấu → số glyph + tổng width khớp kỳ vọng.
