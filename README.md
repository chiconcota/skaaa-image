# Skaaa Image

**AI sinh bố cục, con người chỉnh sửa, render tất định.**
Trình thiết kế ảnh / poster / infographic viết 100% bằng Rust, không nhúng trình duyệt.

> ## ⚠️ Trạng thái: Giai đoạn 0 — chỉ có tài liệu
>
> Repository này hiện **chưa có mã nguồn**. Chưa có `Cargo.toml`, chưa crate nào được viết.
> Những gì đã xong: hiến pháp cho AI Agent, đặc tả Scene IR, kế hoạch 4 chặng, và bộ kiểm toán tự động.
> Xem [`.skai-ai/2-memory/checkpoint.md`](.skai-ai/2-memory/checkpoint.md) để biết tiến độ thật.

---

## Vì sao có dự án này

Bản tiền nhiệm là một app **HTML + CSS + JavaScript**: AI viết code canvas HTML, người dùng dán code vào một công cụ "converter" để tách ra các trường chỉnh được (vị trí, size, text, màu), rồi render lại.

Chuỗi đó có ba lỗi cấu trúc:

1. **Converter đoán** thay vì biết — đổi kiểu code của AI là vỡ.
2. **Truyền ảnh thất bại** — HTML canvas có 4 bẫy cứng: async load race, tainted canvas (`SecurityError`), không đọc được file local (buộc base64 10–50 MB), và ảnh không có `id` nên không thể thay hoặc giữ transform.
3. **Mỗi lần render lại là một lần mất mát**, vì đường đi `code → field → code` không bảo toàn.

Skaaa Image xoá cả ba bằng một thay đổi duy nhất: **bỏ code, dùng dữ liệu.**

```
Prompt + ảnh tham chiếu
        │
        ▼
   AI  ──►  project.json  (Scene IR)
        │        │
        │        ├──►  egui editor   ← con người chỉnh tay, mọi field đều có handle
        │        └──►  renderer      ← CPU raster, tất định từng byte
        │                    │
        └── JSON Patch ◄─────┴──►  PNG / JPEG / WebP
            (AI tinh chỉnh, không ghi đè field đã khoá)
```

---

## Bảy khẩu quyết kiến trúc

| # | Nguyên tắc |
|---|---|
| 1 | **Scene IR là chân lý duy nhất** — GUI và renderer dùng chung một struct, không có bước chuyển đổi nào làm mất dữ liệu |
| 2 | **Render tất định** — cùng JSON + cùng font ⇒ cùng file PNG từng byte; chạy được headless, không cần GPU |
| 3 | **Người can thiệp là hạng nhất** — mỗi field có đúng một control; mọi thao tác undo được |
| 4 | **AI không ghi đè việc người làm** — chỉ trả JSON Patch; field trong `locked_fields` được bảo vệ |
| 5 | **Ảnh là asset** — file trên đĩa + `id` + `sha256`, không base64 |
| 6 | **Không nhúng trình duyệt** — không CEF, WebKit, blitz, stylo, taffy, servo |
| 7 | **Không cần Tick** — app ảnh tĩnh, `f64` cho toạ độ là hợp lệ |

---

## Kiến trúc dự kiến

| Tầng | Crate | Trách nhiệm |
|---|---|---|
| L0 | `skai-scene` | Scene IR: `Document`, `Layer`, `Content`, validate, JSON Patch |
| L1 | `skai-raster2d` | gradient, stroke, mask, blend, compositing |
| L1 | `filmcraft-text` *(vendor)* | font catalog, shaping, layout, glyph mask |
| L2 | `skai-render` | `Document` → buffer RGBA8 |
| L2 | `skai-export` | PNG / JPEG / WebP / TIFF / BMP |
| L3 | `skai-ai` | provider (opencode / OpenAI-compatible / mock), prompt, validator, patch |
| L4 | `skai-ui` | editor `egui`: viewport, handle, Layers, Inspector, undo |
| L5 | `apps/skaaa` | desktop binary + headless CLI |

---

## Bố cục repository

```text
.
├── AGENTS.md              # hiến pháp vận hành cho AI Agent
├── .agents/               # buồng lái AI: rules, skills, workflows, harness
├── .skai-ai/              # bộ nhớ 3 ngăn kéo
│   ├── 1-overview/        # system_map, scene_ir_spec, feature_map, master-plan
│   ├── 2-memory/          # decision-log, checkpoint, archive
│   └── 3-modules/         # kiến trúc từng module
├── tests/fixtures/        # project.json mẫu — hợp đồng cho render tất định
└── .opencode/             # slash command
```

Toàn bộ tài liệu dự án nằm trong `.skai-ai/`. Bắt đầu từ:

- [`.skai-ai/1-overview/system_map.md`](.skai-ai/1-overview/system_map.md) — bản đồ tổng thể
- [`.skai-ai/1-overview/scene_ir_spec.md`](.skai-ai/1-overview/scene_ir_spec.md) — đặc tả Scene IR
- [`.skai-ai/1-overview/project-managers/master-plan.md`](.skai-ai/1-overview/project-managers/master-plan.md) — 4 chặng, 28 task

---

## Lộ trình

| Chặng | Sản phẩm chạy được |
|---|---|
| **1** | `skaaa render project.json -o out.png` → PNG thật, tất định |
| **2** | egui editor: handle, Layers, Inspector, undo, eyedropper |
| **3** | AI bridge: prompt → Scene IR, validator tự sửa, JSON Patch |
| **4** | SVG path, batch CLI, MCP server, 4K–8K |

---

## Bộ kiểm toán (dùng được ngay, chưa cần code)

```bash
python3 .agents/harness/run_e2e_audit.py   # 10 cổng: build, test, clippy, audit, determinism…
python3 .agents/harness/audit.py           # trần 700 dòng, ranh giới crate, dependency cấm
python3 .agents/harness/drive_feature.py --list
```

Cổng quan trọng nhất là **render determinism**: render cùng một fixture hai lần và so SHA-256.
Lệch nghĩa là chỉnh tay của người dùng không còn đáng tin.

---

## Yêu cầu hệ thống

- Rust 1.80+ (stable) — *sẽ chốt trong `rust-toolchain.toml` ở Task 1.1*
- Python 3.11+ (cho harness; cần `tomllib`)
- Không cần GPU

---

## Giấy phép

Chưa chọn. Font nhúng trong `crates/text` (khi được copy về) dùng giấy phép OFL.
