# SỔ BÀN GIAO TIẾN ĐỘ CA KÍP: SKAAA IMAGE (checkpoint.md)
@project: SKAAA IMAGE | @phòng_ban: Lõi Scene IR | @status: 🟡 Giai đoạn 1 đang chạy — Task 1.1, 1.2, 1.3 xong (workspace + vendor crates + `skai-scene`)
@session_end: 2026-12-19 | @next_session_focus: Task 1.4 — `skai-raster2d` (buffer RGBA8, 13 blend mode, gradient, stroke, mask)

> Sổ bàn giao giữa các phiên. Mở phiên mới (`/start_session`) đọc file này trước.

---

## 1. NHÁNH GIT & TRẠNG THÁI
- **Git:** ✅ nhánh **`main`**, remote `origin` = https://github.com/chiconcota/skaaa-image. HEAD `ef6a95d` (`feat(scene): implement the scene IR, validation and JSON patch`). Working tree sạch, đã push.
- **Môi trường:** Linux x86_64, **Rust 1.100.1** (rustup, ghim trong `rust-toolchain.toml`), `opencode` v2.5.1 làm AI provider, Python 3.14.
- **Kiểm toán cuối phiên:** `run_e2e_audit.py --no-release` → **6 PASS** (workspace, cargo check, cargo test, cargo clippy, static audit, bundled fonts), 4 SKIP (chưa có binary `skaaa`), 0 FAIL.

---

## 2. ĐÃ HOÀN THÀNH

### 2.1. Tái cấu trúc buồng lái (ca trước)
- Copy từ `darkworks/`: `AGENTS.md`, `.agents/`, `.opencode/`, bộ nhớ dự án.
- `.darkworks-ai/` → **`.skai-ai/`**. Tài liệu NLE cũ → `.skai-ai/2-memory/archive/darkworks-legacy/` (488 KB, không xoá).
- Rebrand `darkworks` → `skaaa` trong `.agents/` + `.opencode/`.

### 2.2. Tài liệu kiến trúc (12 file, 1.207 dòng)
`AGENTS.md` (118) · 4 rule · `system_map.md` (147) · `scene_ir_spec.md` (275) · `feature_map.md` (37) · `master-plan.md` · `decision-log.md` (66) · `checkpoint.md` · 7 tài liệu module.

### 2.3. Viết lại toàn bộ harness (ca này)
Bốn script mới, tất cả chạy được **trước khi có workspace** (báo `SKIP` thay vì `FAIL`):

| File | Thay đổi |
|---|---|
| `audit.py` | Viết lại. 3 check: trần 700 dòng, **ranh giới crate L0–L5** (thay `cargo xtask layers` đã mất), **dependency cấm** (`wgpu`/`vello`/`blitz`/`stylo`/`taffy`/`serde`…) |
| `run_e2e_audit.py` | Viết lại. 10 cổng. Bỏ hoàn toàn VA-API/GPU. Thêm **render determinism** (render 2 lần, so SHA-256) và fixture validation |
| `drive_feature.py` | Viết lại. Bỏ 4 feature NLE, thay bằng 6 feature thật: `sk-01, sk-02, sk-03, sk-04, sk-05, sk-16` |
| `filesize_exceptions.txt` | Còn đúng 3 dòng vendor: `crates/geom/`, `crates/color/`, `crates/text/`. **Đã bỏ `apps/skaaa/`** (trước đây app của chính mình bị miễn trần) |
| `check_file_size.py` | **Đã xoá** — forwarder deprecated, không còn ai gọi |
| `README.md` | Viết lại: bảng 10 cổng + bảng 6 feature + giải thích vì sao cổng determinism là quan trọng nhất |

### 2.4. Viết lại 6 skill + 5 workflow + 5 command
Bỏ toàn bộ nội dung NLE (Lightworks, VA-API, A/V sync, Spacebar play, Node Graph Snarl, luật `Tick`).
Thay bằng: danh sách module đúng, 10 cổng, 6 feature, checklist GUI 8 bước cho app ảnh, bảng 9 bẫy đặc thù dự án.

### 2.5. Fixture đầu tiên
`tests/fixtures/poster_basic.json` — nền gradient + chữ "SKAAA" (Inter 800, 220px). Là hợp đồng cho cổng determinism.

### 2.6. `skai-scene` — Scene IR hoàn chỉnh (Task 1.3)
10 file, 1.751 dòng (lớn nhất 238), **16 integration test PASS**, `clippy -D warnings` sạch.
Gồm: `Document`/`Canvas`/`Asset`, `Layer`/`Transform`/`Anchor`/`Mask`, 5 `Content`, `Fill`/`Stroke`/`Shadow`, 13 `BlendMode`, 9 mã lỗi `E001..E009`, JSON Patch `add/remove/replace/test` có lock guard + rollback atomic.
Chi tiết: `.skai-ai/3-modules/scene/architecture.md`.

---

## 3. TRẠNG THÁI CÁC QUYẾT ĐỊNH CHẶN (ĐÃ GIẢI TOẢ HẾT)

| Quyết định | Trạng thái |
|---|---|
| `scene_ir_spec.md` | ✅ **đã duyệt** (2026-12-19) — 5 Content, 13 BlendMode, 9 mã lỗi. Xem decision-log #15 |
| Copy vendor crates | ✅ **đã copy** `geom` + `color` + `text` + `assets/fonts` (decision-log #16), `diff -r` byte-identical |
| `git init` | ✅ xong, đã push lên `origin/main` |

**Còn chặn:** không còn. Toolchain đã cài, workspace đã có.

| Chặn cũ | Trạng thái |
|---|---|
| Chưa có Rust toolchain | ✅ `rustc 1.100.1` / `cargo 1.100.1` (rustup, stable), ghim trong `rust-toolchain.toml` |
| Chưa có `Cargo.toml` gốc | ✅ đã tạo workspace root (Task 1.1) — 3 crate vendor build được |

---

## 4. KẾ HOẠCH CA KẾ TIẾP

- [x] **0.** Duyệt `scene_ir_spec.md`.
- [x] **1.** `git init` + commit baseline + push `origin/main`.
- [x] **2.** Copy `crates/{geom,color,text}` + `assets/fonts` (Task 1.2, phần copy) — byte-identical.
- [x] **3.** Cài Rust toolchain (`rustup`) — `rustc 1.100.1`.
- [x] **4.** `Cargo.toml` workspace + `rust-toolchain.toml` + `[workspace.lints]` (Task 1.1).
- [x] **5.** `cargo check` / `test` / `clippy` — 3 crate vendor build sạch, 0 warning.
- [x] **6.** `skai-scene`: 10 file, 16 test PASS, clippy sạch (Task 1.3).
- [ ] **7.** `skai-raster2d`: buffer RGBA8, blend 13 mode, gradient, stroke, mask (Task 1.4).
- [ ] **8.** `skai-render`: Document → RGBA8 + matrix stack cho group lồng (Task 1.5).
- [ ] **9.** `skai-export` + `apps/skaaa` CLI `render`/`validate` (Task 1.6–1.7).
- [ ] **10.** Fixture `poster_image.json` + bật cổng determinism thật (gate 8 phải PASS).

---

## 5. BẪY ĐÃ BIẾT

- **Archive NLE vẫn nằm trên đĩa:** `.skai-ai/2-memory/archive/darkworks-legacy/` chứa rule video. Không tự nạp (ngoài `.agents/`), nhưng khi grep phải phân biệt.
- **Harness đã chạy với workspace thật:** 5/9 cổng PASS, 0 FAIL. `LAYER_RULES` trong `audit.py` mới chỉ được kiểm với crate vendor (bị bỏ qua) — sẽ có tác dụng thật khi `skai-*` xuất hiện, lúc đó soi lại tên package.
- **Cảnh báo manifest của vendor:** `crates/text` khai `filmcraft-color` nhưng không dùng. Không sửa file vendor; đã xử lý bằng `[workspace.lints.cargo] unused_dependencies = "allow"`.
- **`unused_workspace_dependencies`:** các dependency nền (`serde_json`, `thiserror`, `image`, `filmcraft-geom`, `filmcraft-text`) đã khai trước nhưng chưa crate nào dùng ⇒ đã allow, nhớ gỡ allow khi đủ crate dùng.
- **Clippy chặn `!(a < b)` trên `f64`** (`neg_cmp_op_on_partial_ord`). Dùng `matches!(a.partial_cmp(&b), Some(Ordering::Less))` — đã dính 1 lần trong `validate.rs`.
- **Lifetime `Option<&mut dyn FnMut>`:** không truyền qua ranh giới hàm được (object bound mặc định bằng lifetime của borrow). Phải kiểm tra ngay trong hàm sở hữu nó.
- **`Cargo.toml` gốc không khai `skai-scene` khi thêm crate mới:** `members = ["crates/*"]` tự nhận, nhưng `[workspace.dependencies]` phải thêm tay nếu crate khác muốn dùng.
- **Font đã có, nhưng nằm ở `assets/fonts/`:** `crates/text` dùng `include_bytes!("../../../assets/fonts/*.ttf")` — sửa font hay xoá thư mục này là build fail. Cổng 6 hiện PASS với 8 file.
- **`craft-font-catalog` là git dependency** (`storytold/craft-libs`, rev `f01f6aca`) ⇒ build đầu tiên cần mạng.
- **`tests/fixtures/poster_basic.json` viết trước khi schema được duyệt:** nếu Người Dùng đổi schema, phải sửa fixture theo.
