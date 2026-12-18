# MODULE: RASTER 2D (`crates/raster2d`) — L1
@crate: `skai-raster2d` | @layer: L1 (drawing primitives) | @status: 🔴 Chưa viết

## 1. VAI TRÒ
Cung cấp primitive vẽ trên buffer RGBA8: fill path, stroke, gradient, mask, blend, compositing.
**Không** biết `Document` là gì — nó chỉ nhận hình học + màu + buffer đích.

## 2. PHỤ THUỘC
- ✅ `filmcraft-text` (dùng `raster::{Path, Mask, fill, Xform}`), `filmcraft-color`, `filmcraft-geom`
- ✅ `thiserror`
- ❌ `skai-scene`, `egui`, `image`

## 3. CẤU TRÚC FILE
```text
crates/raster2d/src/
├── lib.rs        # Buffer, Surface, re-export
├── buffer.rs     # RGBA8 buffer, premultiply/unpremultiply, sRGB<->linear
├── fill.rs       # path fill (coverage), fill rule nonzero/evenodd
├── stroke.rs     # width, cap, join, miter limit
├── gradient.rs   # solid, linear, radial (stops, angle, center)
├── mask.rs       # ellipse / rect / path mask -> coverage
└── blend.rs      # 13 blend mode, composite trong linear light
```

## 4. LUẬT KỸ THUẬT
1. **Anti-alias bằng coverage tuyến tính** — không supersample ở tầng này (supersample là việc của `skai-render`).
2. **Composite trong linear light**, chuyển về sRGB chỉ khi ghi file.
3. Alpha dùng **premultiplied** nội bộ; chuyển đổi ở biên vào/ra.
4. Blend mode phải có test đối chiếu công thức (không "na ná").
5. Cấm cấp phát trong vòng lặp vẽ theo từng pixel; dùng buffer tái sử dụng (`Surface`).

## 5. TEST
- Mỗi blend mode: 2 pixel màu biết trước → so giá trị kỳ vọng.
- Stroke: cap/join × 3, so pixel count + mẫu 4 góc.
- Gradient: linear 0°/90°/45° + radial, so 5 điểm ảnh.
- Mask ellipse: coverage ở tâm = 1.0, ở góc = 0.0, ở biên ≈ 0.5 ± 0.02.
