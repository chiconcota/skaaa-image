# MODULE: SCENE IR (`crates/scene`) — L0
@crate: `skai-scene` | @layer: L0 (pure data) | @status: 🟢 Đã triển khai (2026-12-19)

## 1. VAI TRÒ
Nguồn chân lý duy nhất của bức ảnh. Không vẽ, không đọc file ảnh, không biết `egui`.
Mọi thứ khác (`render`, `ui`, `ai`) phái sinh từ struct ở đây.

## 2. PHỤ THUỘC
- ✅ `serde`, `serde_json`, `thiserror`
- ❌ `egui`, `wgpu`, `image`, `filmcraft-*`

## 3. CẤU TRÚC FILE (thực tế)
```text
crates/scene/src/
├── lib.rs        43  re-export, deny Never Crash
├── blend.rs      79  13 BlendMode + ALL + as_str
├── color.rs     120  Color u8 + hex serde (#RRGGBB / #RRGGBBAA)
├── paint.rs     132  Fill (solid/linear/radial/none), Stroke, Shadow, Cap, Join, FillRule
├── error.rs     146  9 mã lỗi E001..E009, SceneError, PatchError
├── document.rs  161  Document, Canvas, Asset, load/save/from_json/to_json
├── layer.rs     183  Layer, Transform, Anchor (9), Mask (ellipse/rect/path), locked_fields
├── content.rs   198  5 Content: text, shape, image, path, group
├── validate.rs  226  9 checks + cycle detection + font resolver tuỳ chọn
└── patch.rs     238  JSON Patch RFC 6902 (add/remove/replace/test) + lock guard + rollback
```

## 4. QUYẾT ĐỊNH THIẾT KẾ ĐÃ CHỐT

| Vấn đề | Chốt | Lý do |
|---|---|---|
| **Group lồng** | Lồng được, transform áp xuống con | Badge/card/logo lockup cần dời & scale như một khối (decision-log #18) |
| **Mask** | Trong không gian layer, áp trước transform | Mask dính như giấy cắt, trực giác khi kéo layer |
| **Màu** | `u8` 4 kênh, hex serde | `f32` sẽ lượng tử khác nhau khi save ⇒ phá tất định |
| **Font** | `validate()` không resolve font | `skai-scene` không được phép phụ thuộc text engine; dùng `validate_with_fonts()` |
| **Patch** | Chỉ `add`/`remove`/`replace`/`test` | Đủ cho tinh chỉnh; `move`/`copy` không cần và dễ gây lỗi |
| **Atomic** | Clone → apply → validate → swap | Patch hỏng không để lại document nửa vời |

## 5. API CÔNG KHAI
```rust
Document::new(w, h) / load(path) / save(path) / from_json(&str) / to_json()
Document::validate() -> Vec<ValidationError>
Document::validate_with_fonts(|family| bool) -> Vec<ValidationError>
Document::apply_patch(&mut self, &[PatchOp]) -> Result<(), PatchError>
Document::layer(id) / layer_mut(id) / index_of(id) / asset(id)

Layer::display_name() / is_locked_field() / lock_field() / unlock_field()
Color::from_hex() / to_hex() / to_srgb_f32() / channels()
```

## 6. LUẬT ĐÃ CÀI
1. Mọi field tuỳ chọn có `#[serde(default)]` — `project.json` cũ vẫn mở được.
2. `save()` ghi pretty JSON + newline; cùng document ⇒ cùng bytes.
3. `validate()` gom **hết** lỗi (không dừng ở lỗi đầu) để AI sửa một lượt.
4. `apply_patch()` atomic: lỗi giữa đường ⇒ rollback nguyên trạng.
5. `locked_fields` chặn cả patch chạm chính layer đó (xoá layer = xoá field đã khoá).

## 7. TEST (16 case, `tests/document.rs`)
Fixture duyệt: hợp lệ, 2 layer, `display_name()` đúng · save 2 lần ra cùng bytes · round-trip không đổi.
Mã lỗi: `E001` version · `E002` canvas (2 trường) · `E003` id trùng + hai cha · `E004` asset thiếu · `E005` font (có/không resolver) · `E006` gradient 1 stop + giảm dần · `E007` opacity · `E008` con thiếu · `E009` vòng lặp.
Patch: thay field · từ chối field khoá · từ chối xoá layer khoá · rollback khi kết quả không hợp lệ.
