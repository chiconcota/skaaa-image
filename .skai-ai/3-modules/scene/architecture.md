# MODULE: SCENE IR (`crates/scene`) — L0
@crate: `skai-scene` | @layer: L0 (pure data) | @status: 🔴 Chưa viết

## 1. VAI TRÒ
Nguồn chân lý duy nhất của bức ảnh. Không vẽ, không đọc file ảnh, không biết `egui`.
Mọi thứ khác (`render`, `ui`, `ai`) phái sinh từ struct ở đây.

## 2. PHỤ THUỘC ĐƯỢC PHÉP
- ✅ `serde`, `serde_json`, `thiserror`
- ❌ `egui`, `wgpu`, `image`, `filmcraft-*`, `text`

## 3. CẤU TRÚC FILE (dự kiến, tuân `1 Main + 1 Folder`)
```text
crates/scene/src/
├── lib.rs            # re-export, module map
├── document.rs       # Document, Canvas, Asset, load/save
├── layer.rs          # Layer, Transform, Anchor, Mask, locked_fields
├── content.rs        # Content enum + dispatch
├── content/          # text.rs, shape.rs, image.rs, path.rs, group.rs
├── paint.rs          # Fill, Gradient, Stop, Stroke, Shadow
├── blend.rs          # BlendMode
├── validate.rs       # ValidationError (E001..E009), JSON pointer
└── patch.rs          # JSON Patch RFC 6902 + locked_fields guard
```

## 4. API CÔNG KHAI (dự kiến)
```rust
pub struct Document { pub version: u32, pub canvas: Canvas, pub assets: Vec<Asset>, pub layers: Vec<Layer> }

impl Document {
    pub fn load(path: &Path) -> Result<Self, SceneError>;
    pub fn save(&self, path: &Path) -> Result<(), SceneError>;
    pub fn validate(&self) -> Vec<ValidationError>;
    pub fn apply_patch(&mut self, patch: &[PatchOp]) -> Result<(), PatchError>;
    pub fn layer(&self, id: &str) -> Option<&Layer>;
    pub fn layer_mut(&mut self, id: &str) -> Option<&mut Layer>;
}
```

## 5. LUẬT RIÊNG
1. Mọi field mới phải có `#[serde(default)]` — tương thích ngược `project.json` cũ.
2. `save()` ghi JSON **pretty, key cố định**, không kèm timestamp ⇒ file diff sạch trong git.
3. `validate()` **không** panic, không dừng ở lỗi đầu tiên: gom hết lỗi để AI sửa một lượt.
4. `apply_patch()` phải atomic: lỗi giữa đường ⇒ rollback nguyên trạng.
5. Không expose field nội bộ ra ngoài; UI truy cập qua accessor để sau này còn đổi layout.

## 6. TEST BẮT BUỘC
- round-trip: `load → save → load` cho ra struct bằng nhau.
- validate: 9 mã lỗi `E001..E009` mỗi mã 1 case.
- patch: bị từ chối khi chạm `locked_fields`; rollback khi kết quả không validate được.
- fuzz nhẹ: JSON hỏng/thiếu field ⇒ `Err`, không panic.
