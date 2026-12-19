# BẢN ĐỒ KIẾN TRÚC TOÀN HỆ THỐNG: SKAAA IMAGE (system_map.md)
@project: SKAAA IMAGE | @type: AI-Assisted Image & Poster Designer (Human-In-The-Loop)
@engine: 100% Pure Rust + egui + CPU Rasterizer | @base: 0 dòng kế thừa NLE | @status: 🔴 Chưa khởi tạo mã nguồn (Giai đoạn 0)

> **Skaaa Image** là công cụ thiết kế ảnh / poster / infographic chạy trên desktop, trong đó **AI sinh ra cấu trúc ảnh** còn **con người chỉnh sửa trực tiếp** trên canvas.
> Triết lý: **AI sinh dữ liệu, người nắm quyền, render tất định.** Không nhúng trình duyệt, không converter, không mất dữ liệu giữa các bước.

---

## 1. VÌ SAO DỰ ÁN NÀY TỒN TẠI (BỐI CẢNH LỊCH SỬ)

Bản tiền nhiệm là một app **HTML + CSS + JavaScript**: AI viết code canvas HTML, người dùng dán code đó vào một công cụ "converter" để tách ra các trường chỉnh được (vị trí, size, text, màu), rồi render lại.

Chuỗi đó có **ba lỗi cấu trúc**:
1. **Converter đoán** thay vì biết → đổi kiểu code của AI là vỡ.
2. **Truyền ảnh thất bại** vì HTML canvas có 4 bẫy cứng: async load race, tainted canvas (`SecurityError`), không đọc được file local (buộc base64 10–50MB), và ảnh không có `id` nên không thể thay/giữ transform.
3. **Mỗi lần render lại là một lần mất mát**, vì đường đi `code → field → code` không bảo toàn.

**Skaaa Image xoá cả ba** bằng một thay đổi duy nhất: **bỏ code, dùng dữ liệu**.

---

## 2. KHẨU QUYẾT KIẾN TRÚC TỐI THƯỢNG (THE PRIME DIRECTIVES)

1. **Scene IR Là Chân Lý Duy Nhất:** ảnh được mô tả bằng `project.json`; GUI và Renderer dùng **cùng một struct** ⇒ không có bước nào làm mất dữ liệu.
2. **Render Tất Định:** cùng JSON + cùng font ⇒ **cùng file PNG từng byte**. Render được headless, không cần GPU.
3. **Người Can Thiệp Là Hạng Nhất:** mỗi field có đúng một control trong GUI; mọi thao tác undo được.
4. **AI Không Ghi Đè Việc Người Làm:** AI chỉ trả **JSON Patch**; field trong `locked_fields` bị bảo vệ; patch phải được duyệt.
5. **Ảnh Là Asset:** file trên đĩa + `id` + `sha256`, decode theo nhu cầu. Không base64.
6. **Không Nhúng Trình Duyệt:** cấm CEF/WebKit/blitz/stylo/taffy/servo.
7. **Không Cần Tick:** app ảnh tĩnh, dùng `f64` cho toạ độ là hợp lệ.

---

## 3. BẢN ĐỒ CÔNG NGHỆ (TECH STACK)

| Tầng | Công nghệ | Vai trò |
| :--- | :--- | :--- |
| **Giao diện** | `egui` + `eframe` | Editor desktop: viewport, handle, panel Layers, Inspector, Assets |
| **Schema / IR** | `serde` + `serde_json` + `thiserror` | `project.json`: Document, Layer, Content, validate, patch |
| **Text** | `skrifa` + `harfrust` + `unicode-bidi` + `unicode-linebreak` | Font catalog, shaping, layout, glyph mask cache (**vendor từ FilmCraft**) |
| **Raster 2D** | rasterizer tự viết (linear coverage) | Path fill, stroke, gradient, mask, blend, compositing |
| **Encode/Decode** | `image` 0.25 | PNG/JPEG/WebP/TIFF/BMP/GIF |
| **Hình học/Màu** | `crates/geom`, `crates/color` | Vec2/Rect/affine, sRGB↔linear (**vendor**) |
| **AI** | `opencode` (default) / OpenAI-compatible / mock | Prompt + ảnh tham chiếu → JSON Scene + ảnh nền |
| **MCP** | `rmcp` | Agent mở app và ra lệnh trực tiếp (chiều ngược) |
| **Test tất định** | pixel hash fixture | Chống hồi quy render |

**Không dùng:** `wgpu`, `vello`, `cosmic-text`, `blitz`, `stylo`, `taffy`, `usvg`, `resvg`, bất kỳ browser engine.

---

## 4. CẤU TRÚC PHÂN TẦNG (CARGO LAYERS)

```text
skaaa-image/
├── Cargo.toml                    # Workspace root
├── AGENTS.md                     # Quy chế vận hành AI Agent
├── .agents/                      # Buồng lái AI (rules, skills, workflows, harness)
├── .skai-ai/                     # Bộ nhớ 3 ngăn kéo
├── crates/
│   ├── geom/         L0  VENDOR  Vec2, Rect, affine transform
│   ├── color/        L0  VENDOR  sRGB / linear, conversion
│   ├── text/         L1  VENDOR  font catalog, shaping, layout, glyph mask, path raster
│   ├── scene/        L0  NEW     Scene IR + validate + JSON Patch
│   ├── raster2d/     L1  NEW     gradient, stroke, mask, blend, compositing
│   ├── render/       L2  NEW     Document -> RGBA8 buffer (supersample, deterministic)
│   ├── export/       L2  NEW     encode PNG/JPEG/WebP/TIFF/BMP
│   ├── ai/           L3  NEW     AiProvider, prompt, validator, self-repair, patch, MCP
│   └── ui/           L4  NEW     egui editor (viewport, handles, layers, inspector)
├── apps/skaaa/       L5          desktop binary + headless CLI
├── assets/
│   ├── fonts/                    bundled OFL fonts (deterministic render)
│   └── templates/                project.json mẫu
└── tests/fixtures/               project.json + pixel hash kỳ vọng
```

Quy ước trần dòng: `filmcraft-*` = **VENDOR EXEMPT**; `skai-*` = **≤ 700 dòng/file**.

---

## 5. LUỒNG DỮ LIỆU (DATA FLOW)

```mermaid
flowchart LR
    P["Prompt + ảnh tham chiếu"] --> AI["crates/ai<br/>AiProvider"]
    AI -->|JSON Scene| V["skai-scene::validate"]
    V -->|ok| UI["crates/ui<br/>egui editor"]
    V -->|lỗi| AI2["self-repair loop<br/>(max 3)"]
    AI2 --> V
    UI -->|"chỉnh tay + field-lock"| D[("project.json")]
    AI -->|"JSON Patch (refine)"| D
    D --> R["crates/render<br/>Document -> RGBA8"]
    R --> E["crates/export<br/>PNG/JPEG/WebP"]
    M["MCP server (rmcp)"] <-->|agent tools| D
```

Hai chiều với AI:
- **App → AI:** prompt + ảnh tham chiếu → JSON Scene (+ ảnh nền do AI vẽ).
- **AI → App:** agent gọi tool qua MCP (`scene.apply_patch`, `render.export`, `asset.import`).

---

## 6. BẢNG TRẠNG THÁI MODULE (STATUS BOARD)

| Module / Crate | Trạng thái | Mô tả | Mục tiêu kế tiếp |
| :--- | :---: | :--- | :--- |
| **Workspace & Harness** | 🟢 | Workspace root (edition 2024, resolver 3, toolchain ghim 1.100.1) + harness 10 cổng đã chạy thật: 5 PASS / 0 FAIL | Thêm `apps/skaaa` ở Task 1.7 |
| **Scene IR (`skai-scene`)** | 🟢 | Document/Layer/Content, 9 mã lỗi, JSON Patch có lock guard, 16 test | Dùng làm nền cho `raster2d`/`render` |
| **Raster 2D (`skai-raster2d`)** | 🔴 | Gradient, stroke, mask, blend, compositing | Tách từ `text::raster`, mở rộng |
| **Render (`skai-render`)** | 🔴 | Document → RGBA8, supersample, tất định | Chặng 1 |
| **Export (`skai-export`)** | 🔴 | PNG/JPEG/WebP/TIFF/BMP, không metadata thời gian | Chặng 1 |
| **Text engine (vendor)** | 🟢 | `crates/text` + `crates/geom` + `crates/color` + `assets/fonts` đã copy về repo (byte-identical) | Viết test tất định sau khi có workspace |
| **UI Editor (`skai-ui`)** | 🔴 | Viewport, 8 handle, Layers, Inspector, Assets, undo | Chặng 2 |
| **AI (`skai-ai`)** | 🔴 | Provider (opencode/openai_compat/mock), prompt, validator, patch, MCP | Chặng 3 |
| **Batch / CLI** | 🔴 | `skaaa render`, `skaaa export --scale 4` | Chặng 4 |

*Ký hiệu:* 🔴 Chưa bắt đầu | 🟡 Đang triển khai | 🟢 Hoàn thành nghiệm thu

---

## 7. LỘ TRÌNH 4 CHẶNG (ROADMAP)

```mermaid
flowchart TD
    G1["Chặng 1: Scene IR + Render CPU + CLI PNG<br/>(thay được app HTML cũ)"]
    G2["Chặng 2: egui Editor<br/>(handle, Layers, Inspector, undo, eyedropper)"]
    G3["Chặng 3: AI Bridge<br/>(prompt -> JSON, validator, JSON Patch, ảnh tham chiếu)"]
    G4["Chặng 4: Mở rộng<br/>(SVG path, gradient, shadow, 4K-8K, batch, MCP)"]
    G1 --> G2 --> G3 --> G4
```

- **Chặng 1:** `skai-scene` + `skai-render` + `skai-export` + `apps/skaaa render` → ra PNG thật từ JSON. *Đây là mốc thay thế app cũ.*
- **Chặng 2:** `skai-ui` — chọn/kéo/resize/xoay, Layers, Inspector, undo 50 bước, eyedropper, snap.
- **Chặng 3:** `skai-ai` — provider, prompt builder, validator + self-repair, patch applier, field-lock, diff panel.
- **Chặng 4:** SVG path (`usvg` chỉ để parse, không render), gradient mesh, shadow/blur, 4K–8K, batch CLI, MCP server.

---

## 8. NHẬT KÝ THAY ĐỔI GẦN NHẤT (RECENT LOGS)

- **2026-12-19 (Ca 5 — `skai-scene` Hoàn Thành: Scene IR + Validate + JSON Patch):**
  - Viết 10 file (1.751 dòng, file lớn nhất 238), **16 integration test PASS**, `clippy -D warnings` sạch.
  - Nội dung: `Document`/`Canvas`/`Asset`; `Layer` + `Transform` + `Anchor` (9) + `Mask`; 5 `Content` (text/shape/image/path/group); `Fill` (solid/linear/radial/none), `Stroke`, `Shadow`; 13 `BlendMode`; 9 mã lỗi `E001..E009`; JSON Patch RFC 6902 (`add/remove/replace/test`) có lock guard + rollback.
  - Chốt theo lựa chọn của Người Dùng (decision-log #18): **group lồng được**, transform áp xuống con qua matrix stack; **mask trong không gian layer** áp trước transform. `scene_ir_spec.md` mục 4.5 đã sửa lại cho khớp.
  - Chốt kỹ thuật (decision-log #19): màu lưu `u8` để save/reload ra cùng bytes; `validate()` không resolve font ⇒ thêm `validate_with_fonts()`; patch chỉ 4 op; atomic bằng clone → apply → validate → swap.
  - Cổng E2E: **6 PASS** (thêm `workspace`), 4 SKIP, **0 FAIL**.

- **2026-12-19 (Ca 4 — Cargo Workspace Root, Vendor Crates Build Được):**
  - Cài Rust `1.100.1` (rustup, stable) và ghim trong `rust-toolchain.toml`.
  - Tạo `Cargo.toml` workspace: `edition 2024`, `resolver 3`, `[workspace.package]` (version 0.1.0, license MIT OR Apache-2.0, `rust-version 1.95`), `[workspace.lints]` kế thừa FilmCraft (`unsafe_code = forbid`), profile dev/release theo upstream (decision-log #17).
  - `[workspace.lints.cargo]` allow `unused_dependencies` + `unused_workspace_dependencies` để không phải sửa manifest của crate vendor.
  - **Kiểm chứng thật:** `cargo check --workspace --all-targets` 0 warning; `cargo clippy -- -D warnings` sạch; `cargo test -p filmcraft-text` PASS (shaping + glyph mask). Cổng E2E: **5 PASS** (check, test, clippy, static audit, fonts), 4 SKIP (chưa có binary `skaaa`), **0 FAIL**.
  - `Cargo.lock` được commit để build lặp lại được.

- **2026-12-19 (Ca 3 — Duyệt Scene IR & Copy Vendor Crates):**
  - `scene_ir_spec.md` được Người Dùng **duyệt nguyên trạng**: 5 `Content`, 13 `BlendMode`, 9 mã lỗi, `locked_fields` dạng JSON pointer (decision-log #15).
  - Copy từ `darkworks/`: `crates/geom` (`filmcraft-geom`), `crates/color` (`filmcraft-color`), `crates/text` (`filmcraft-text`), và **`assets/fonts/`** (7 TTF + license OFL, 3.5 MB). `diff -r` xác nhận cả 4 thư mục **byte-identical** với nguồn (decision-log #16).
  - Phát hiện: `crates/text` không tự chứa font (`include_bytes!("../../../assets/fonts/…")`) ⇒ copy crate mà thiếu `assets/fonts` là build fail. Cả 3 crate dùng `version.workspace`/`lints.workspace` ⇒ cần `Cargo.toml` gốc mới build được.
  - Cổng `bundled fonts` chuyển `SKIP` → **`PASS`** (8 file). `audit.py`: 18 file vendor exempt, 0 vi phạm trần dòng, ranh giới crate OK.
  - **Chặn mới:** máy chưa có `cargo`/`rustc` ⇒ chưa chứng minh được build. Cần cài `rustup` trước Task 1.1.

- **2026-12-19 (Ca 2 — Viết lại toàn bộ Harness & Buồng Lái AI cho dự án ảnh):**
  - Viết lại 4 script trong `.agents/harness/`: `audit.py` (trần 700 dòng + **ranh giới crate L0–L5** thay `cargo xtask layers` đã mất + **dependency cấm**), `run_e2e_audit.py` (**10 cổng**, bỏ VA-API, thêm **render determinism** so SHA-256 + fixture validation), `drive_feature.py` (6 feature thật `sk-01/02/03/04/05/16` thay 4 feature NLE), `filesize_exceptions.txt` (chỉ còn 3 crate vendor — **bỏ `apps/skaaa/`** vốn bị miễn trần sai). Xoá `check_file_size.py`.
  - Mọi script báo `PASS / FAIL / SKIP` ⇒ dùng được trước khi có workspace. Đã chạy thử: 1 PASS, 8 SKIP, 0 FAIL.
  - Viết lại 6 skill + 5 workflow + 5 command: bỏ Lightworks/VA-API/A-V sync/Snarl/luật `Tick`, thay bằng danh sách module đúng, checklist GUI 8 bước cho app ảnh, bảng 9 bẫy đặc thù (font fallback ngầm, `HashMap` trong đường render, alpha premultiplied, preview ≠ export, patch không rollback…).
  - Tạo fixture đầu tiên `tests/fixtures/poster_basic.json` làm hợp đồng cho cổng determinism.
  - Ghi 2 quyết định mới: #13 (viết lại harness, không kế thừa NLE), #14 (determinism là cổng không thể bỏ qua).

- **2026-12-19 (Khởi tạo dự án Skaaa Image & Tái cấu trúc Buồng Lái AI):**
  - Tách khỏi Darkworks: chuyển toàn bộ tài liệu NLE cũ vào `.skai-ai/2-memory/archive/darkworks-legacy/` (không xoá), archive 3 rule NLE (`darkworks-system-rules.md`, `scope-node-graph-ui.md`, `scope-render-gpu.md`).
  - Đổi tên bộ nhớ `.darkworks-ai/` → `.skai-ai/`, viết lại `AGENTS.md` cho dự án ảnh (bỏ luật Tick/f64 video, bỏ luật NLE).
  - Chốt Scene IR làm nguồn chân lý duy nhất; khai tử hoàn toàn khâu converter HTML.
  - Chốt CPU raster thay Vello (tất định + headless), Vello chỉ là backend tuỳ chọn tương lai.
  - Thiết lập `scene_ir_spec.md`, `feature_map.md`, `master-plan.md`, `decision-log.md` (reset về ngày 0).
