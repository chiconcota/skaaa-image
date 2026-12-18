# QUY TRÌNH KIỂM THỬ ĐẦU-CUỐI (E2E TEST WORKFLOW)
@project: SKAAA IMAGE | @type: QA & Development Gate

## PHẦN 1: CỔNG KỸ THUẬT TỰ ĐỘNG

```bash
python3 .agents/harness/run_e2e_audit.py
```

| # | Cổng | PASS nghĩa là |
|---|---|---|
| 1 | `workspace` | `Cargo.toml` tồn tại |
| 2 | `cargo check` | workspace biên dịch |
| 3 | `cargo test` | unit + integration xanh |
| 4 | `cargo clippy` | 0 warning dưới `-D warnings` |
| 5 | `static audit` | < 700 dòng, ranh giới crate, không dependency cấm |
| 6 | `bundled fonts` | có font nhúng ⇒ render tất định |
| 7 | `fixture validation` | mọi `tests/fixtures/*.json` hợp lệ |
| 8 | **`render determinism`** | render 2 lần ⇒ cùng SHA-256 |
| 9 | `release build` | có `target/release/skaaa` |
| 10 | `smoke test` | binary trả `--version`, mở được cửa sổ |

`SKIP` = chưa tới bước đó (chưa có workspace / binary / fixture). Không phải lỗi.

Tuỳ chọn: `--no-release` (lặp nhanh), `--strict` (bắt buộc trước release).

## PHẦN 2: CHECKLIST TRỰC QUAN
```bash
cargo run --release
```
- [ ] **Mở tài liệu:** `tests/fixtures/poster_basic.json` hiện nền gradient + chữ "SKAAA", không cảnh báo font.
- [ ] **Chọn & biến đổi:** khung chọn + 8 handle + handle xoay; `Shift` giữ tỉ lệ; phím mũi tên 1px / `Shift` 10px.
- [ ] **Layers:** đổi thứ tự, ẩn/hiện, khoá, opacity, blend.
- [ ] **Inspector & màu:** sửa size/weight/letter_spacing; color picker; eyedropper.
- [ ] **Gõ chữ tại chỗ:** nháy đúp → caret thật, `Ctrl+B/I`, `Esc` giữ nội dung.
- [ ] **Undo/Redo:** 10 thao tác → `Ctrl+Z` ×10 về trạng thái đầu, `Ctrl+Y` làm lại đúng thứ tự.
- [ ] **Xuất file:** PNG 1x khớp canvas; PNG 2x nét gấp đôi; xuất 2 lần giống hệt (`sha256sum`).
- [ ] **AI:** prompt → Scene hợp lệ (không HTML/JS); sửa tay ⇒ 🔒; tinh chỉnh ⇒ panel diff; huỷ patch ⇒ document giữ nguyên.

## PHẦN 3: XỬ LÝ KHI FAIL
1. Cổng 8 fail ⇒ tìm nguồn bất định (`HashMap`, timestamp, font hệ thống, random). Ưu tiên cao nhất.
2. Cổng 5 fail vì trần 700 dòng ⇒ dừng, báo Người Dùng xin phương án.
3. Cổng 4 fail ⇒ sửa gốc, không `#[allow]`.
4. Lỗi runtime ⇒ chạy `/debug-workflow` để RCA trước khi sửa.
