# SỔ TAY QUYẾT ĐỊNH KIẾN TRÚC: SKAAA IMAGE (decision-log.md)
@project: SKAAA IMAGE | @authority: Người Dùng | @status: Bất Biến (Immutable Memory)

> Tài liệu này lưu các quyết định chiến lược và kỹ thuật đã được Người Dùng phê duyệt.
> AI tuyệt đối không tự ý lật lại hay hỏi lại những vấn đề đã chốt ở đây.
> **Ngày reset:** 2026-12-19 (toàn bộ quyết định của dự án NLE tiền nhiệm đã chuyển vào `.skai-ai/2-memory/archive/darkworks-legacy/2-memory/decision-log.md`).

---

## 1. AI Sinh Dữ Liệu, Không Sinh Code (2026-12-19)
- **Bối cảnh:** app tiền nhiệm dùng AI viết HTML/CSS/JS canvas, rồi một "converter" tách ra các trường chỉnh được. Converter thường xuyên lỗi, đặc biệt khi truyền ảnh.
- **Quyết định:** AI chỉ được sinh **JSON Scene IR**. Không HTML, không CSS, không JS, không shader.
- **Lý do:** code là dữ liệu tuỳ ý, không validate được, không map 1:1 với GUI handle, không patch an toàn được.
- **Hệ quả:** khâu converter bị **khai tử hoàn toàn**. Prompt được viết lại để yêu cầu JSON.

## 2. CPU Raster Thay Vì Vello (2026-12-19)
- **Bối cảnh:** kế hoạch của Darkworks dùng Vello (GPU compute) vì đó là video editor 60fps.
- **Quyết định:** app ảnh tĩnh dùng **rasterizer CPU** (coverage mask, anti-alias tuyến tính), tận dụng `crates/text/src/raster.rs`.
- **Lý do:** tất định từng byte, chạy headless không cần GPU/driver, dễ CI, 200–500ms cho ảnh 4K là đủ.
- **Hệ quả:** Vello chỉ là **backend tuỳ chọn tương lai** sau trait `Renderer` (Chặng 4, Task 4.7).

## 3. Scene IR Là Nguồn Chân Lý Duy Nhất (2026-12-19)
- **Quyết định:** GUI và renderer dùng **cùng một struct** `skai-scene::Document`. Không tạo struct song song kiểu "view model" rồi map tay.
- **Lý do:** chính bước map tay là nơi app cũ làm mất dữ liệu.
- **Hệ quả:** mọi field mới của IR phải có control GUI tương ứng trong cùng PR.

## 4. Ảnh Là Asset File, Không Base64 (2026-12-19)
- **Bối cảnh:** 4 bẫy của HTML canvas: async load race, tainted canvas, không đọc file local, ảnh không có id.
- **Quyết định:** ảnh nằm trong `assets/`, tham chiếu bằng `id` + `sha256`; decode theo nhu cầu, cache LRU 512MB.
- **Hệ quả:** xoá asset phải chặn nếu còn layer tham chiếu (hoặc cascade kèm xác nhận).

## 5. AI Không Ghi Đè Việc Người Làm (2026-12-19)
- **Quyết định:** tinh chỉnh bằng **JSON Patch (RFC 6902)**; field trong `locked_fields` bị từ chối; patch hiện trong panel diff để duyệt.
- **Lý do:** nếu AI trả lại toàn bộ document, mọi chỉnh tay trước đó bị xoá — đây là lỗi phổ biến của app AI.
- **Hệ quả:** sửa tay field nào ⇒ app tự thêm field đó vào `locked_fields`.

## 6. Kế Thừa Text Engine Của FilmCraft (2026-12-19)
- **Quyết định:** copy `crates/text`, `crates/geom`, `crates/color` từ `darkworks/`, giữ tên `filmcraft-*`, đánh dấu VENDOR EXEMPT.
- **Lý do:** shaping/bidi/line-break/glyph cache là phần khó nhất và đã có test; viết lại tốn 1–2 tuần vô ích.
- **Hệ quả:** cấm sửa file vendor; muốn thay đổi thì bọc ngoài bằng `skai-*`.

## 7. Encode Ảnh Bằng `image` Crate (2026-12-19)
- **Quyết định:** `skai-export` dùng trực tiếp `image` 0.25, **không** kéo `filmcraft-export` (vốn là pipeline video).
- **Lý do:** nhanh nhất, ít phụ thuộc, đủ PNG/JPEG/WebP/TIFF/BMP.
- **Hệ quả:** ghi file không kèm timestamp để giữ tính tất định.

## 8. Trừu Tượng Hoá Provider AI (2026-12-19)
- **Quyết định:** trait `AiProvider` với 3 backend: `opencode` (mặc định), `openai_compat` (baseURL/model/apiKey), `mock` (test).
- **Bối cảnh môi trường:** máy có `opencode` v2.5.1 (`serve`/`api`/`run`/`acp`/`mcp`) và provider `sensenova` OpenAI-compatible; không có Ollama.
- **Hệ quả:** app không lưu API key mặc định; key chỉ nằm trong config khi dùng `openai_compat`.

## 9. Hai Chiều Với Agent Qua MCP (2026-12-19)
- **Quyết định:** Chặng 4 mở MCP server (`rmcp`) để agent mở app và gọi `scene.get`, `scene.apply_patch`, `render.export`, `asset.import`.
- **Lý do:** chiều "app → AI" một mình thì người vẫn phải copy-paste; MCP cho phép agent thao tác trực tiếp.

## 10. Không Kế Thừa Luật NLE (2026-12-19)
- **Quyết định:** bỏ luật `Tick` (`1s = 254_016_000_000 ticks`), bỏ cấm `f64`, bỏ phân tầng L0–L6 của video.
- **Giữ lại:** Never Crash (cấm unwrap/expect/panic), trần 700 dòng/file, SemVer, 3 ngăn kéo `.skai-ai/`.
- **Lý do:** app ảnh tĩnh, toạ độ `f64` là hợp lý; áp luật video vào sẽ làm code rối không cần thiết.

## 11. Ngôn Ngữ (2026-12-19)
- **Quyết định:** tài liệu và giải thích cho Người Dùng bằng **tiếng Việt**; code, tên file, comment, log, commit message bằng **tiếng Anh**.

## 12. Đặt Tên (2026-12-19)
- **Sản phẩm:** `Skaaa Image`. Binary: `skaaa`. Workspace: `skaaa-image`. Crate mới: tiền tố `skai-` (`skai-scene`, `skai-raster2d`, `skai-render`, `skai-export`, `skai-ai`, `skai-ui`). Bộ nhớ: `.skai-ai/`.
- **Lý do:** tiền tố giúp phân biệt rõ mã dự án với lớp nền `filmcraft-*` khi grep.

## 13. Viết Lại Harness Từ Đầu, Không Kế Thừa Harness NLE (2026-12-19)
- **Bối cảnh:** harness copy từ dự án NLE có 3 lỗi chí mạng: `filesize_exceptions.txt` miễn trần 700 dòng cho chính `apps/skaaa/`; `drive_feature.py` trỏ tới `skaaa-cli` không tồn tại và 4 feature video không tồn tại; `debug-workflow` dặn tìm bẫy "dùng `f64` thay vì `Tick`" — mâu thuẫn với quyết định #10.
- **Quyết định:** viết lại 4 script + xoá `check_file_size.py`. Mọi script báo `PASS / FAIL / SKIP` để dùng được trước khi có workspace.
- **Lý do:** harness sai còn tệ hơn không có harness — nó khiến agent tin vào tín hiệu giả.

## 14. Render Determinism Là Cổng Số 8, Không Thể Bỏ Qua (2026-12-19)
- **Quyết định:** `run_e2e_audit.py` render mỗi fixture **2 lần** và so SHA-256. Lệch ⇒ `FAIL`.
- **Lý do:** nếu cùng một `project.json` ra hai kết quả khác nhau thì chỉnh tay của Người Dùng không còn giá trị, và cam kết "tất định" ở khẩu quyết #2 trở thành lời nói suông.
- **Hệ quả:** mọi feature render mới phải kèm fixture + hash; cấm `HashMap` iteration trong đường render, cấm timestamp, cấm phụ thuộc font hệ thống.
- **Phụ:** `drive_feature.py` dùng 6 feature thật (`sk-01,02,03,04,05,16`); feature chưa có code trả `SKIP`, không trả `PASS` giả.

## 15. Scene IR Được Duyệt Làm Hợp Đồng Bất Biến (2026-12-19)
- **Quyết định:** Người Dùng duyệt `scene_ir_spec.md` nguyên trạng: **5 loại `Content`** (`text`, `shape`, `image`, `path`, `group`), **13 `BlendMode`**, **9 mã lỗi** `E001..E009`, `locked_fields` dạng JSON pointer tương đối trong layer.
- **Hệ quả:** từ nay schema này là hợp đồng. Mọi thay đổi phải là MINOR (`#[serde(default)]`) hoặc MAJOR (kèm migration script). Cấm tự ý thêm/bớt `Content` type.
- **Hệ quả 2:** fixture `tests/fixtures/poster_basic.json` được chốt làm baseline cho cổng determinism.

## 16. Copy Vendor Crates: geom + color + text + assets/fonts (2026-12-19)
- **Quyết định:** copy từ `darkworks/`: `crates/geom` (`filmcraft-geom`), `crates/color` (`filmcraft-color`), `crates/text` (`filmcraft-text`), và **`assets/fonts/`**.
- **Phát hiện khi copy:** `crates/text` **không tự chứa font** — `fonts.rs` dùng `include_bytes!("../../../assets/fonts/*.ttf")`. Copy crate mà không copy font là build fail ngay. 7 file TTF + license OFL, 3.5 MB.
- **Phát hiện 2:** `craft-font-catalog` là **git dependency** (`github.com/storytold/craft-libs`, rev `f01f6aca`), cần mạng lần build đầu.
- **Phát hiện 3:** cả 3 crate dùng `version.workspace`, `edition.workspace`, `lints.workspace` ⇒ **bắt buộc** có `Cargo.toml` workspace ở gốc thì mới build được.
- **Đã kiểm chứng:** `diff -r` cả 4 thư mục với nguồn → byte-identical. `audit.py`: 18 file vendor exempt, 0 vi phạm. Cổng `bundled fonts` chuyển `PASS`.

## 17. Cấu Hình Cargo Workspace Root (2026-12-19)
- **Toolchain:** `rust-toolchain.toml` ghim `channel = "1.100.1"`, `profile = "minimal"`, kèm `rustfmt` + `clippy`. `rust-version` tối thiểu trong `[workspace.package]` là `1.95` (theo FilmCraft) — build tất định, không trôi theo `stable`.
- **Edition 2024, resolver 3.** `members = ["crates/*"]`; `apps/*` sẽ thêm khi có binary (Task 1.7).
- **Lints kế thừa nguyên FilmCraft:** `unsafe_code = "forbid"`; clippy giữ `too_many_arguments`, `wildcard_imports` = deny. Luật Never Crash (`unwrap_used`, `expect_used`, `panic`) sẽ bật **trong từng crate `skai-*`** bằng attribute, không đặt ở workspace — để không bắn vào crate vendor.
- **`[workspace.lints.cargo]` allow 2 cảnh báo:** `unused_dependencies` (vendor khai `filmcraft-color` mà không dùng — không được sửa file vendor) và `unused_workspace_dependencies` (dependency nền khai trước cho `skai-*`).
- **`Cargo.lock` được commit** — app nhị phân, cần build lặp lại được.
- **Kiểm chứng:** `cargo check --workspace --all-targets` + `cargo test -p filmcraft-text` + `cargo clippy -- -D warnings` → **0 warning, 0 error**. Text engine thật sự chạy (shaping + glyph mask test pass).

## 18. Group Lồng Được & Mask Trong Không Gian Layer (2026-12-19)
- **Quyết định (Người Dùng chọn):** `Content::Group` **lồng được**, `Layer::transform` của group **áp xuống toàn bộ con** (matrix stack khi render). Một layer chỉ có **một cha**; vòng lặp ⇒ `E009`.
- **Lý do:** app poster sống bằng các khối lặp lại (badge, card, logo lockup). Nếu phẳng, mỗi lần dời phải quét chọn nhiều layer và rất dễ lệch 1px.
- **Quyết định 2:** `Layer::mask` nằm **trong không gian layer**, áp **trước** transform — mask dính vào layer như giấy cắt.
- **Hệ quả:** `scene_ir_spec.md` mục 4.5 đã sửa lại (bản nháp cũ ghi "duyệt phẳng" — trái với quyết định này). Renderer bắt buộc dùng matrix stack; `validate` đã có sẵn phần chống vòng lặp.

## 19. `skai-scene` Hoàn Thành (Task 1.3) (2026-12-19)
- **Đã viết:** 10 file, 1.751 dòng (file lớn nhất 238 dòng — dưới trần 700 rất xa), 16 integration test PASS, `clippy -D warnings` sạch.
- **Chốt kỹ thuật:** màu lưu `u8` (không phải `f32`) để save/reload ra cùng bytes; `validate()` không resolve font (L0 không được phụ thuộc text engine) nên có thêm `validate_with_fonts()`; patch chỉ hỗ trợ `add/remove/replace/test`; `apply_patch` clone → apply → validate → swap để bảo đảm atomic.
- **Nguồn gốc lỗi đã gặp:** clippy `neg_cmp_op_on_partial_ord` khi viết `!(a < b)` trên `f64` — sửa bằng `partial_cmp`; `#[derive(Default)]` + `#[default]` thay vì `impl Default` tay; lifetime của `Option<&mut dyn FnMut>` khi truyền qua ranh giới hàm — phải kiểm tra font **ngay trong** hàm `check` thay vì đẩy sang helper.
