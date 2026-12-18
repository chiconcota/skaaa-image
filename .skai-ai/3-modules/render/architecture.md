# MODULE: RENDER (`crates/render`) — L2
@crate: `skai-render` | @layer: L2 | @status: 🔴 Chưa viết

## 1. VAI TRÒ
Biến `skai-scene::Document` thành buffer RGBA8. Đây là module duy nhất được biết cả Scene IR và rasterizer.

## 2. PHỤ THUỘC
- ✅ `skai-scene`, `skai-raster2d`, `filmcraft-text`, `filmcraft-geom`, `filmcraft-color`, `thiserror`
- ❌ `egui`, `skai-ai`

## 3. PIPELINE
```text
Document
  └─ validate (bắt buộc, lỗi ⇒ dừng)
  └─ for layer in layers (thứ tự mảng, dưới → trên)
       ├─ resolve asset (nếu Content::Image) → decode → cache
       ├─ dựng content vào buffer tạm (cùng kích thước canvas)
       ├─ áp mask (coverage nhân alpha)
       ├─ áp transform (affine: translate → rotate → scale, theo anchor)
       ├─ composite lên canvas buffer: opacity + blend mode
       └─ drop buffer tạm
  └─ downsample (nếu supersample) → RGBA8 cuối
```

## 4. CẤU TRÚC FILE (dự kiến)
```text
crates/render/src/
├── lib.rs        # Renderer trait, RenderOptions, entry point
├── layers.rs     # duyệt layer, z-order, group
├── layers/       # text.rs, shape.rs, image.rs, path.rs
├── transform.rs  # affine từ Layer::Transform + anchor
├── assets.rs     # decode + LRU cache (512MB cap)
└── supersample.rs# render scale N rồi box-filter xuống
```

## 5. LUẬT TẤT ĐỊNH (BẮT BUỘC)
1. Duyệt layer theo **thứ tự mảng**, không theo `HashMap`/`HashSet`.
2. Cấm `rand`, `SystemTime`, `Instant` trong đường render.
3. Không phụ thuộc font hệ thống nếu `project.json` không yêu cầu rõ.
4. Cùng input ⇒ cùng output byte-for-byte. Test bằng SHA-256 trên file PNG.
5. `RenderOptions { scale: f64, supersample: u8, background: Option<Color> }` — mọi tuỳ chọn phải nằm trong options, không đọc từ môi trường.

## 6. HIỆU NĂNG
- 1080p: mục tiêu < 300ms cho 10 layer text+shape.
- 4K supersample 2x: mục tiêu < 3s.
- Cache glyph mask dùng chung (đã có trong `filmcraft-text`).
- Chia tile + `rayon` chỉ ở Chặng 4 (Task 4.4); Chặng 1 làm đơn luồng cho dễ debug.

## 7. TEST
- Fixture `poster_basic.json` → hash cố định.
- Render 2 lần liên tiếp → 2 file giống hệt.
- Layer `visible: false` không ảnh hưởng pixel.
- `opacity: 0.5` trên nền đen cho ra đúng giá trị blend.
