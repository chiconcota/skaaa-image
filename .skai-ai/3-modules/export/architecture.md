# MODULE: EXPORT (`crates/export`) — L2
@crate: `skai-export` | @layer: L2 | @status: 🔴 Chưa viết

## 1. VAI TRÒ
Ghi buffer RGBA8 ra file ảnh. Không quyết định nội dung — chỉ encode.

## 2. PHỤ THUỘC
- ✅ `image` 0.25 (features: png, jpeg, webp, tiff, bmp), `thiserror`
- ❌ `skai-scene`, `egui`

## 3. API (dự kiến)
```rust
pub enum Format { Png, Jpeg, Webp, Tiff, Bmp }

pub struct ExportOptions {
    pub format: Format,
    pub quality: u8,        // JPEG/WebP, 1..100
    pub scale: f64,         // 1.0 = canvas size
    pub lossless: bool,     // WebP
}

pub fn export(buffer: &Surface, path: &Path, opts: &ExportOptions) -> Result<(), ExportError>;
```

## 4. LUẬT
1. **Không ghi metadata thời gian** (không `tIME`, không `DateTime`) — giữ tính tất định.
2. Không tự ý upscale bằng filter khác `nearest`/`box`; nếu `scale > 1` phải render lại ở scale đó (do `skai-render` làm), không phóng to ảnh đã render.
3. Tên file do caller quyết định; module không tự sinh tên.
4. Lỗi phải phân biệt: `Io`, `Encode`, `UnsupportedFormat`.

## 5. TEST
- Mỗi format: ghi 4x4 pixel biết trước → đọc lại → so khớp (trừ JPEG có lossy, dùng tolerance).
- Ghi 2 lần → 2 file giống hệt (kiểm tra hash) cho PNG/WebP-lossless/BMP/TIFF.
- `scale` không được truyền vào `image` resize — phải báo lỗi nếu caller cố làm vậy.
