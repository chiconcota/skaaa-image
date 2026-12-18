# KẾ HOẠCH TỔNG THỂ: 4 CHẶNG (master-plan.md)
@project: SKAAA IMAGE | @status: Chặng 1 chưa bắt đầu | @owner: Người Dùng

> Mỗi chặng kết thúc bằng **một sản phẩm chạy được**, không phải bằng "code xong".

---

## CHẶNG 1 — LÕI: SCENE IR → PNG (thay thế app HTML cũ)

**Mục tiêu:** từ một `project.json` viết tay, xuất ra file PNG thật, đúng, tất định.

- [ ] **Task 1.1 — Workspace & Lints**
  - `Cargo.toml` workspace, resolver 2, `[workspace.lints]` bật `unwrap_used`/`expect_used`/`panic` = deny cho crate `skai-*`.
  - `rust-toolchain.toml`, `.gitignore`, `git init`.
- [ ] **Task 1.2 — Copy vendor crates**
  - Copy `crates/geom`, `crates/color`, `crates/text` từ `darkworks/` sang, giữ nguyên tên `filmcraft-*`.
  - Ghi vào `.agents/harness/filesize_exceptions.txt` (VENDOR EXEMPT).
  - Chạy `cargo check` để chắc chắn không kéo theo phụ thuộc video.
- [ ] **Task 1.3 — `skai-scene`**
  - Struct `Document`/`Canvas`/`Asset`/`Layer`/`Transform`/`Content`/`Fill`/`Stroke`/`Mask`/`BlendMode`.
  - `validate()` trả `Vec<ValidationError>` với JSON pointer.
  - `Document::load(path)`, `Document::save(path)` (pretty, key ổn định).
- [ ] **Task 1.4 — `skai-raster2d`**
  - Buffer RGBA8, alpha blend (normal), 12 blend mode.
  - Path fill qua `text::raster`, stroke (width/cap/join), mask theo shape.
  - Gradient solid/linear/radial.
- [ ] **Task 1.5 — `skai-render`**
  - Duyệt `layers` theo thứ tự, áp `transform`, composite `content`.
  - Text: `text::layout` + `text::render` → mask → nhuộm màu.
  - Supersample 2x (cấu hình được) rồi downsample box filter.
- [ ] **Task 1.6 — `skai-export`**
  - `image` crate: PNG/JPEG/WebP/TIFF/BMP. Không ghi timestamp.
- [ ] **Task 1.7 — `apps/skaaa` CLI**
  - `skaaa render <project.json> -o out.png --scale 2`
  - `skaaa validate <project.json>`
- [ ] **Task 1.8 — Fixture & pixel hash**
  - `tests/fixtures/poster_basic.json` + `poster_basic.png.sha256`.
  - CI so hash; lệch ⇒ fail.

**DoD 1:** `skaaa render tests/fixtures/poster_basic.json -o /tmp/a.png` ra ảnh có chữ "SKAAA" + nền gradient, hash khớp fixture, chạy 2 lần liên tiếp ra 2 file giống hệt.

---

## CHẶNG 2 — EDITOR (người can thiệp)

**Mục tiêu:** mọi field của Scene IR sửa được bằng chuột/phím.

- [ ] **Task 2.1 — `skai-ui` khung app** — `eframe`, dock: Canvas (giữa), Layers (trái), Inspector (phải), Assets (dưới trái).
- [ ] **Task 2.2 — Viewport** — render preview giảm phân giải ở thread nền; zoom/pan; lưới; thước.
- [ ] **Task 2.3 — Hit-test & Handle** — chọn theo bounding box thật (đo từ `text::measure`/shape bounds), 8 handle + handle xoay, `Shift` giữ tỉ lệ, `Alt` xoay quanh tâm.
- [ ] **Task 2.4 — Snap & Guide** — mép, tâm, khoảng cách bằng nhau; guide hiện khi kéo; `Ctrl` tắt snap.
- [ ] **Task 2.5 — Panel Layers** — reorder (kéo), ẩn/hiện, khoá, đổi tên (F2), opacity, blend, group/ungroup.
- [ ] **Task 2.6 — Inspector** — sinh control từ `Content` enum (text/shape/image/path/group); color picker; eyedropper hút màu từ canvas.
- [ ] **Task 2.7 — Gõ chữ tại chỗ** — double-click → caret thật (`text::layout` đã có caret + hit-test), `Ctrl+B/I`.
- [ ] **Task 2.8 — Undo/Redo** — snapshot `Document` (Copy-on-Write), 50 bước, `Ctrl+Z`/`Ctrl+Y`.
- [ ] **Task 2.9 — Assets Bin** — kéo file ảnh vào canvas, thay ảnh giữ transform, xoá asset không còn tham chiếu.

**DoD 2:** tạo 1 poster 3 layer (nền + chữ + ảnh), kéo/resize/xoay từng layer, đổi màu, gõ lại chữ, undo 10 lần, xuất PNG 2x — không crash, không lệch.

---

## CHẶNG 3 — AI BRIDGE

**Mục tiêu:** prompt + ảnh tham chiếu → JSON Scene; tinh chỉnh bằng patch, không phá việc tay.

- [ ] **Task 3.1 — `AiProvider` trait** — `generate_scene(prompt, ref_image) -> Result<Document>`; `refine(doc, instruction) -> Result<Patch>`.
- [ ] **Task 3.2 — `OpencodeProvider`** — gọi `opencode run` / v2 API; không cần API key trong app.
- [ ] **Task 3.3 — `OpenAiCompatProvider`** — `{baseURL, model, apiKey}`; dùng được sensenova / Ollama / LM Studio / vLLM.
- [ ] **Task 3.4 — `MockProvider`** — fixture cho test, không tốn tiền.
- [ ] **Task 3.5 — Prompt builder** — system prompt chứa **schema Scene IR** + vài ví dụ; yêu cầu trả JSON thuần.
- [ ] **Task 3.6 — Self-repair loop** — validate fail → gửi `ValidationError[]` lại → tối đa 3 vòng → fallback template.
- [ ] **Task 3.7 — Patch applier + diff panel** — RFC 6902, tôn trọng `locked_fields`, rollback nếu validate fail.
- [ ] **Task 3.8 — Field lock tự động** — sửa tay ⇒ thêm vào `locked_fields`; UI hiện icon 🔒 cạnh field.
- [ ] **Task 3.9 — Ảnh nền do AI vẽ** — lưu vào `assets/`, thêm `Asset`, tạo layer `image`.

**DoD 3:** prompt "poster quán cà phê, tông nâu, chữ lớn" → ra Scene hợp lệ → kéo chữ, đổi màu → ra lệnh "chữ to hơn 20%" → chỉ field size đổi, màu giữ nguyên.

---

## CHẶNG 4 — MỞ RỘNG

- [ ] **Task 4.1 — MCP server (`rmcp`)** — tool `scene.get`, `scene.apply_patch`, `render.export`, `asset.import`.
- [ ] **Task 4.2 — SVG import** — parse `.svg` → `Content::Path` (chỉ đọc, không dùng `resvg` để render).
- [ ] **Task 4.3 — Hiệu ứng nâng cao** — shadow, inner shadow, blur, gradient mesh.
- [ ] **Task 4.4 — 4K–8K & tile render** — chia tile + `rayon`, giới hạn RAM.
- [ ] **Task 4.5 — Batch** — thư mục `project.json` → thư mục ảnh.
- [ ] **Task 4.6 — Templates** — bộ `project.json` mẫu (poster, story, banner, thumbnail).
- [ ] **Task 4.7 — Tuỳ chọn Vello backend** — sau trait `Renderer`, cho preview live nếu cần.

---

## NGUYÊN TẮC CHẶNG

1. Không bắt đầu chặng N+1 khi DoD của chặng N chưa đạt.
2. Mỗi Task chạm tối đa 1–3 file, giữ trần 700 dòng.
3. Mọi thay đổi Scene IR phải cập nhật `scene_ir_spec.md` + fixture hash.
