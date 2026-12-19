# ĐẶC TẢ SCENE IR — NGUỒN CHÂN LÝ DUY NHẤT (scene_ir_spec.md)
@project: SKAAA IMAGE | @status: ✅ ĐÃ DUYỆT 2026-12-19 (5 Content, 13 BlendMode, 9 mã lỗi) | @owner: Người Dùng

> Đây là tài liệu quan trọng nhất của dự án. Mọi thứ khác (`render`, `ui`, `ai`) đều phái sinh từ schema này.
> Nguyên tắc: **mỗi field ở đây phải có đúng một control trong GUI.** Không có field mồ côi.

---

## 1. NGUYÊN TẮC THIẾT KẾ

1. **JSON thuần, không code.** Không `eval`, không `script`, không `shader`.
2. **Đơn vị pixel.** Toạ độ và kích thước tính bằng pixel của canvas gốc (không phụ thuộc độ phân giải xuất).
3. **`f64` được phép.** Không có luật `Tick`.
4. **Tương thích ngược:** mọi field mới phải có `#[serde(default)]`; không bao giờ đổi nghĩa field cũ.
5. **Tường minh thay vì ngầm định:** không có "auto layout"; mọi thứ được đặt vị trí rõ ràng.
6. **Màu:** `#RRGGBB` hoặc `#RRGGBBAA` (alpha cuối). Góc xoay tính bằng **độ**, chiều kim đồng hồ.

---

## 2. TÀI LIỆU GỐC (DOCUMENT)

```json
{
  "version": 1,
  "canvas": {
    "w": 1920,
    "h": 1080,
    "dpi": 96,
    "background": { "type": "solid", "color": "#0E1116" }
  },
  "assets": [
    { "id": "img_01", "path": "assets/img_01.png", "sha256": "…", "w": 1024, "h": 1024 }
  ],
  "layers": [ /* Layer[] — vẽ từ dưới lên trên */ ]
}
```

| Field | Kiểu | Bắt buộc | Ghi chú |
|---|---|---|---|
| `version` | `u32` | ✅ | Hiện tại `1`. Dùng cho migration. |
| `canvas.w/h` | `f64` | ✅ | Kích thước thiết kế, > 0, ≤ 16384 |
| `canvas.dpi` | `f64` | ❌ | Mặc định 96; chỉ dùng khi xuất in |
| `canvas.background` | `Fill` | ❌ | Mặc định trong suốt |
| `assets[]` | `Asset` | ❌ | Chỉ ảnh; không base64 |
| `layers[]` | `Layer` | ✅ | Thứ tự mảng = thứ tự vẽ |

---

## 3. LỚP (LAYER)

```json
{
  "id": "title",
  "name": "Tiêu đề",
  "visible": true,
  "locked": false,
  "opacity": 1.0,
  "blend": "normal",
  "transform": {
    "x": 960, "y": 420,
    "scale_x": 1.0, "scale_y": 1.0,
    "rotation": 0.0,
    "anchor": "center"
  },
  "content": { /* Content */ },
  "locked_fields": ["transform.x", "content.text"],
  "mask": null
}
```

| Field | Kiểu | Mặc định | Ý nghĩa GUI |
|---|---|---|---|
| `id` | `String` | bắt buộc | Định danh duy nhất, không trùng |
| `name` | `String` | = `id` | Tên hiển thị trong panel Layers (đổi tên được) |
| `visible` | `bool` | `true` | Icon con mắt |
| `locked` | `bool` | `false` | Icon ổ khoá — chặn kéo/resize trên canvas |
| `opacity` | `f64` 0..1 | `1.0` | Thanh trượt trong Inspector |
| `blend` | `BlendMode` | `normal` | Combo trong Inspector |
| `transform.x/y` | `f64` | `0` | Handle kéo trên canvas + 2 ô số |
| `transform.scale_x/y` | `f64` | `1.0` | 8 handle resize |
| `transform.rotation` | `f64` (độ) | `0` | Handle xoay |
| `transform.anchor` | `Anchor` | `center` | Combo 9 điểm neo |
| `locked_fields` | `String[]` | `[]` | **Bảo vệ field khỏi AI patch** |
| `mask` | `Option<Mask>` | `null` | Mask theo shape (ellipse/rect/path) |

`Anchor` ∈ `top_left | top | top_right | left | center | right | bottom_left | bottom | bottom_right`

---

## 4. NỘI DUNG (CONTENT) — 5 BIẾN THỂ

### 4.1 `text`

```json
{
  "type": "text",
  "text": "SKA A A",
  "font": "Inter",
  "weight": 700,
  "italic": false,
  "size": 180.0,
  "line_height": 1.2,
  "letter_spacing": 0.0,
  "align": "center",
  "fill": { "type": "solid", "color": "#F5F7FA" },
  "stroke": { "width": 3.0, "color": "#000000" },
  "shadow": { "dx": 0, "dy": 8, "blur": 24, "color": "#00000066" }
}
```

- `font` resolve qua font catalog (`crates/text`). **Thiếu font ⇒ lỗi rõ ràng**, không fallback im lặng.
- `align` ∈ `left | center | right | justify`
- `size` > 0, `weight` 100..900

### 4.2 `shape`

```json
{
  "type": "shape",
  "shape": "rect",
  "radius": 24.0,
  "fill": {
    "type": "linear",
    "angle": 90.0,
    "stops": [
      { "at": 0.0, "color": "#FF7A18" },
      { "at": 1.0, "color": "#AF002D" }
    ]
  },
  "stroke": null
}
```

`shape` ∈ `rect | ellipse | line | polygon(n)`

### 4.3 `image`

```json
{
  "type": "image",
  "asset": "img_01",
  "fit": "cover",
  "opacity": 1.0
}
```

`fit` ∈ `stretch | cover | contain | tile`

### 4.4 `path` (vector / SVG)

```json
{
  "type": "path",
  "d": "M 0 0 L 100 0 L 50 86 Z",
  "fill": { "type": "solid", "color": "#00D2FF" },
  "stroke": { "width": 2.0, "color": "#FFFFFF" },
  "fill_rule": "nonzero"
}
```

`fill_rule` ∈ `nonzero | evenodd`

### 4.5 `group`

```json
{ "type": "group", "children": ["title", "badge"] }
```

**Group lồng được và transform áp xuống con** (đã duyệt 2026-12-19, decision-log #18):
- Layer con có toạ độ **tương đối so với cha**; transform của group (x/y/scale/rotation) áp lên toàn bộ con như một khối.
- Renderer giữ một **matrix stack**: push khi vào group, pop khi ra.
- Một layer chỉ được có **một cha** (vi phạm ⇒ `E003`). Vòng lặp `group → con → group` ⇒ `E009`.
- `content.blend` (tuỳ chọn) ghi đè `layer.blend` khi composite cả cụm.

**Mask nằm trong không gian layer** (đã duyệt 2026-12-19): mask dính vào layer như giấy cắt — dời/xoay layer thì mask đi theo, áp **trước** transform của layer lên canvas.

---

## 5. FILL / STROKE / MASK

```json
{ "type": "solid",  "color": "#RRGGBBAA" }
{ "type": "linear", "angle": 90.0, "stops": [{"at":0,"color":"#…"},{"at":1,"color":"#…"}] }
{ "type": "radial", "center": [0.5, 0.5], "radius": 0.5, "stops": [ … ] }
{ "type": "none" }
```

- `stops` phải sắp xếp tăng dần theo `at` ∈ `[0,1]`, tối thiểu 2 stop.
- `Stroke`: `width > 0`, `cap ∈ butt|round|square`, `join ∈ miter|round|bevel`.
- `Mask`: `{ "type": "ellipse" | "rect" | "path", ... }`, áp lên layer sau khi composite content.

---

## 6. BLEND MODE

`normal | multiply | screen | overlay | darken | lighten | color_dodge | color_burn | hard_light | soft_light | difference | exclusion | add`

Composite trong **linear light**, xuất **sRGB**.

---

## 7. QUY TẮC VALIDATE (BẮT BUỘC TRƯỚC KHI RENDER)

| Mã lỗi | Điều kiện | Thông báo phải kèm JSON pointer |
|---|---|---|
| `E001` | `version` không hỗ trợ | `/version` |
| `E002` | `canvas.w/h` ≤ 0 hoặc > 16384 | `/canvas/w` |
| `E003` | `id` trùng hoặc rỗng | `/layers/{i}/id` |
| `E004` | `content.asset` không có trong `assets[]` | `/layers/{i}/content/asset` |
| `E005` | `font` không resolve được | `/layers/{i}/content/font` |
| `E006` | `gradient.stops` < 2 hoặc không tăng dần | `/layers/{i}/content/fill/stops` |
| `E007` | `opacity` ngoài `[0,1]` | `/layers/{i}/opacity` |
| `E008` | `group.children` trỏ tới id không tồn tại | `/layers/{i}/content/children/{j}` |
| `E009` | tham chiếu vòng trong `group` | `/layers/{i}` |

Thông điệp lỗi dùng để **gửi lại cho AI** trong self-repair loop ⇒ phải ngắn, chỉ đúng đường dẫn, không lan man.

---

## 8. JSON PATCH (TINH CHỈNH KHÔNG PHÁ VIỆC TAY)

Khi tài liệu đã có và Người Dùng ra lệnh tinh chỉnh (`"chữ to hơn"`), AI **chỉ trả JSON Patch RFC 6902**:

```json
[
  { "op": "replace", "path": "/layers/2/content/size", "value": 220 },
  { "op": "replace", "path": "/layers/2/transform/y", "value": 380 }
]
```

**Luật áp patch:**
1. `path` phải trỏ tới field tồn tại (trừ `add` vào mảng).
2. Nếu `path` thuộc `locked_fields` của layer ⇒ **từ chối**, trả `E_LOCKED` kèm đường dẫn.
3. Patch không được `add`/`remove` layer có `id` đang bị layer khác tham chiếu trong `group`.
4. Patch phải qua validate sau khi áp; nếu hỏng ⇒ rollback toàn bộ.
5. Toàn bộ patch hiện trong **panel diff** để Người Dùng tick từng dòng trước khi áp.

`locked_fields` dùng **JSON pointer tương đối trong layer** (`transform.x`, `content.text`, `content.fill`). Sửa tay field nào ⇒ app tự thêm field đó vào `locked_fields`.

---

## 9. VÍ DỤ ĐẦY ĐỦ (FIXTURE `tests/fixtures/poster_basic.json`)

```json
{
  "version": 1,
  "canvas": { "w": 1920, "h": 1080, "dpi": 96,
              "background": { "type": "solid", "color": "#0E1116" } },
  "assets": [],
  "layers": [
    { "id": "bg", "name": "Background", "visible": true, "locked": false,
      "opacity": 1.0, "blend": "normal",
      "transform": { "x": 960, "y": 540, "scale_x": 1, "scale_y": 1, "rotation": 0, "anchor": "center" },
      "content": { "type": "shape", "shape": "rect", "radius": 0,
                   "fill": { "type": "linear", "angle": 135,
                             "stops": [{"at":0,"color":"#141A22"},{"at":1,"color":"#0E1116"}] } } },
    { "id": "title", "name": "Title", "visible": true, "locked": false,
      "opacity": 1.0, "blend": "normal",
      "transform": { "x": 960, "y": 460, "scale_x": 1, "scale_y": 1, "rotation": 0, "anchor": "center" },
      "content": { "type": "text", "text": "SKAAA", "font": "Inter", "weight": 800,
                   "italic": false, "size": 220, "line_height": 1.1, "letter_spacing": 8,
                   "align": "center",
                   "fill": { "type": "solid", "color": "#F5F7FA" },
                   "stroke": null, "shadow": null },
      "locked_fields": [] }
  ]
}
```

---

## 10. NHỮNG GÌ CỐ TÌNH KHÔNG CÓ (VÀ VÌ SAO)

| Không có | Lý do |
|---|---|
| `script`, `eval`, `onclick` | Đó chính là lỗi của bản HTML cũ |
| CSS selector, class, style cascade | Không có layout engine; mọi thứ đặt tuyệt đối |
| Auto-layout / flexbox | Muốn "tự động" thì để AI tính rồi ghi số cụ thể vào IR |
| Animation, keyframe | App ảnh tĩnh; nếu cần video sau này thì đó là dự án khác |
| Base64 asset | File + `id` + `sha256` |
| Font path tuyệt đối | Chỉ dùng font family name qua font catalog |
