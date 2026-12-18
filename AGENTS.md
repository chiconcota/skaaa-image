# SKAAA IMAGE: WORKSPACE AGENT CONFIGURATION (AGENTS.md)
Tập tin này tích hợp toàn bộ quy chuẩn kiến trúc, thiết quân luật kỹ thuật và quy trình vận hành ca kíp của AI Agent trong dự án **Skaaa Image (AI-Assisted Image & Poster Designer, 100% Pure Rust)**.

> Ngôn ngữ: giải thích cho Người Dùng bằng **tiếng Việt**. Toàn bộ code — tên biến, tên hàm, tên file, comment, log, commit message — bằng **tiếng Anh**.

---

# PHẦN 1: THIẾT QUÂN LUẬT KIẾN TRÚC & QUY TẮC PHÁT TRIỂN

## 1. KHẨU QUYẾT TỐI THƯỢNG (THE PRIME DIRECTIVES)

1. **Scene IR Là Chân Lý Duy Nhất (Single Source of Truth):**
   - Toàn bộ bức ảnh được mô tả bằng **một tài liệu JSON** (`project.json`), không bằng code.
   - AI **sinh dữ liệu**, tuyệt đối **không sinh HTML / CSS / JavaScript / shader** để app phải parse.
   - GUI và Renderer đọc/ghi **cùng một struct** (`skai-scene::Document`). Không có bước chuyển đổi trung gian, do đó không thể mất dữ liệu.

2. **Render Tất Định (Deterministic Render):**
   - Cùng `project.json` + cùng bộ font ⇒ **ra đúng cùng một file PNG từng byte**.
   - Cấm mọi nguồn bất định trong đường render: timestamp, random seed, thứ tự `HashMap`, phụ thuộc GPU/driver.
   - Render chạy được **headless** (CLI, CI, server) không cần GPU.

3. **Người Can Thiệp Là Hạng Nhất (Human-In-The-Loop First):**
   - Mỗi field trong Scene IR **bắt buộc** có đúng một control trong GUI (handle trên canvas, ô trong Inspector, hoặc hàng trong panel Layers). Cấm field "mồ côi" không sửa tay được.
   - Mọi thao tác sửa tay phải hoàn tác được (`Ctrl+Z`, tối thiểu 50 bước).

4. **AI Không Được Ghi Đè Việc Người Làm:**
   - AI chỉ được trả **JSON Patch (RFC 6902)** khi đang tinh chỉnh một tài liệu đã có.
   - Field nằm trong `locked_fields` **bị từ chối** mọi patch không được yêu cầu đích danh.
   - Mọi patch phải hiện trong panel diff để Người Dùng duyệt trước khi áp.

5. **Ảnh Là Asset, Không Phải Chuỗi Base64:**
   - File ảnh nằm trên đĩa trong `assets/`, được tham chiếu bằng `id` + `sha256`.
   - Decode theo nhu cầu, cache có giới hạn bộ nhớ. Cấm nhồi base64 vào JSON.

6. **Không Nhúng Trình Duyệt Web (No Browser Engine):**
   - Cấm `CEF`, `WebKit`, `blitz`, `stylo`, `taffy`, `servo`. Toàn bộ layout và vẽ do ta làm chủ.
   - Lý do: 1GB RAM, bất định pixel, và biến việc chỉnh tay thành thao tác DOM không kiểm soát được.

7. **Thời Gian Không Cần Tick:**
   - Đây là app ảnh tĩnh, **không** áp dụng luật `Tick` của NLE. Dùng `f64` cho toạ độ/kích thước là hợp lệ và được khuyến khích.

---

## 2. PHÂN TẦNG VÀ RANH GIỚI CRATE (CARGO LAYERS)
Trước khi code, Agent BẮT BUỘC nhận diện mã nguồn thuộc crate nào để không lẫn lộn ranh giới:

- **`crates/geom` (vendor, L0):** `Vec2`, `Rect`, affine transform. Copy từ FilmCraft, không sửa.
- **`crates/color` (vendor, L0):** không gian màu, chuyển đổi sRGB/linear. Copy từ FilmCraft, không sửa.
- **`crates/text` (vendor, L1):** font database (`skrifa`), shaping (`harfrust`), bidi, line-break, glyph mask cache, path rasteriser. Copy từ FilmCraft, không sửa.
- **`crates/scene` (L0, TỰ VIẾT):** Scene IR — `Document`, `Layer`, `Transform`, `Content`, `Fill`, `Stroke`, `BlendMode`, `locked_fields`, validate, JSON Patch. Chỉ phụ thuộc `serde`/`serde_json`/`thiserror`. **Cấm** phụ thuộc `egui`, `wgpu`, `image`.
- **`crates/raster2d` (L1, TỰ VIẾT):** gradient, stroke, mask, blend mode, compositing trên buffer RGBA; tận dụng `text::raster` cho path fill.
- **`crates/render` (L2, TỰ VIẾT):** `Document` → buffer RGBA8. Z-order, opacity, mask, supersample, tất định.
- **`crates/export` (L2, TỰ VIẾT):** encode PNG/JPEG/WebP/TIFF/BMP qua `image`, ghi file không metadata thời gian.
- **`crates/ai` (L3, TỰ VIẾT):** `AiProvider` trait + `opencode` / `openai_compat` / `mock`; prompt builder; validator; self-repair loop; patch applier; MCP server (`rmcp`).
- **`crates/ui` (L4, TỰ VIẾT):** editor `egui` — viewport, handle, panel Layers, Inspector, Assets Bin, undo stack.
- **`apps/skaaa` (L5):** desktop binary + headless CLI (`skaaa render`, `skaaa export`).

Quy ước: crate `filmcraft-*` là **lớp nền upstream** (VENDOR EXEMPT, xem `.agents/harness/filesize_exceptions.txt`). Crate `skai-*` là mã của dự án, chịu trần 700 dòng.

---

## 3. THIẾT QUÂN LUẬT AN TOÀN & ỔN ĐỊNH (NEVER CRASH)
- **Cấm tuyệt đối Panic trong thư viện:**
  - Mọi crate `skai-*` bật `#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo, clippy::unimplemented, clippy::unreachable))]`.
  - Mọi hàm có rủi ro thất bại BẮT BUỘC trả về `Result<T, E>` với `thiserror` (thư viện) hoặc `anyhow` (CLI/App).
  - File do AI sinh ra phải **validate** trước khi chạm renderer; dữ liệu hỏng trả lỗi có đường dẫn JSON pointer (`/layers/3/content/size`).
- **Trần bộ nhớ:**
  - Asset decode theo nhu cầu, cache LRU có giới hạn cứng (mặc định 512MB), giải phóng ngoài khoá mutex.
  - Cấm giữ toàn bộ chuỗi base64 trong RAM.
- **Giới hạn dòng code & Báo cáo Người Dùng (< 700 dòng):**
  - Mọi file `.rs` của `skai-*` tối đa **700 dòng**.
  - **BẮT BUỘC:** khi file chạm 700 dòng, Agent dừng lại báo cáo Người Dùng để quyết định; không tự tái cấu trúc.
  - Kiểm toán: `python3 .agents/harness/audit.py`.

---

## 4. QUẢN LÝ TÀI LIỆU 3 NGĂN KÉO (ZERO-TRASH DIRECTIVE)
Toàn bộ tài liệu dự án nằm trong `.skai-ai/`:
- **`1-overview/`:** `system_map.md` (bản đồ kiến trúc), `scene_ir_spec.md` (đặc tả Scene IR), `feature_map.md`, `project-managers/` (kế hoạch từng Phase).
- **`2-memory/`:** `checkpoint.md` (bàn giao ca kíp), `decision-log.md` (quyết định bất biến), `archive/`.
- **`3-modules/`:** tài liệu kiến trúc của 7 module (`scene`, `raster2d`, `text-engine`, `render`, `export`, `ai`, `ui`).

---

## 5. QUY TẮC ĐÁNH DẤU PHIÊN BẢN (SEMVER)
- **PATCH (x.y.Z):** sửa lỗi, tối ưu không đổi API và không đổi Scene IR.
- **MINOR (x.Y.z):** thêm `Content` type, thêm field tuỳ chọn (`#[serde(default)]`), thêm provider AI.
- **MAJOR (X.y.z):** thay đổi phá vỡ tương thích `project.json` (phải có migration script).

---
---

# PHẦN 2: QUY TRÌNH VẬN HÀNH CA KÍP (SYSTEM WORKFLOWS)

## 1. QUY TRÌNH MỞ PHIÊN (/start_session)
1. **Khởi động bộ nhớ:** đọc `.skai-ai/2-memory/checkpoint.md`, `1-overview/system_map.md`, `2-memory/decision-log.md`. (`improve.md` tự nạp `always_on`; `scope-*.md` tự nạp theo glob.)
2. **Xác định tiêu điểm:** `git status`, xác định crate cần can thiệp.
3. **Load module memory:** đọc `.skai-ai/3-modules/[tên-module]/architecture.md` liên quan, không đọc lộn module khác.
4. **Báo cáo sẵn sàng:** xác nhận trạng thái và xin lệnh thực thi.

## 2. QUY TRÌNH ĐÓNG PHIÊN (/end_session)
1. **Kiểm toán:** `cargo check --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
2. **Cập nhật tài liệu (tối đa 4 điểm chạm):** `3-modules/[module]/architecture.md`, `decision-log.md`, `system_map.md`, `checkpoint.md`.
3. **Bài học:** lỗi cục bộ ghi vào `checkpoint.md`; chỉ xin phép thêm 1–2 dòng guardrail vào `improve.md` / `scope-*.md` khi là bẫy lặp lại chưa có test chặn.
4. **Git Commit:** xin ý kiến Người Dùng trước khi commit/push.

## 3. QUY TRÌNH GỠ LỖI NGOẠI KHOA (/debug-workflow)
- **Step 0 — Memory Check:** đọc `checkpoint.md`, cô lập module lỗi.
- **Step 1 — Comprehend & Clarify (CHƯA ĐƯỢC CHẠM VÀO CODE):** RCA — hỏng ở đâu, tại sao.
- **Step 2 — Isolate & Impact:** đánh giá blast radius (Scene IR? renderer? UI?).
- **Step 3 — Surgical Proposal:** trình bày giải pháp và **chờ Người Dùng đồng ý mới sửa code**.
- **Step 4 — Execution & Verification:** sửa targeted diff, `cargo test`, bump PATCH.

## 4. QUY TRÌNH PHÁT HÀNH (/release-github)
1. Cập nhật `version` trong `Cargo.toml`.
2. `cargo build --release --bin skaaa`.
3. Tag `vX.Y.Z`, push.
4. GitHub Release với changelog 3 tầng (What's New / Improvements / Fixes).
