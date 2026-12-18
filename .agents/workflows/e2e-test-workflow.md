# QUY TRÌNH KIỂM THỬ ĐẦU-CUỐI (E2E TEST WORKFLOW)
@project: SKAAA IMAGE | @file: `e2e-test-workflow.md` | @type: QA & Development Gate

Hai tầng kiểm thử: **cổng kỹ thuật tự động** (Phần 1) và **checklist trực quan** (Phần 2).

---

## PHẦN 1: CỔNG KỸ THUẬT TỰ ĐỘNG

```bash
python3 .agents/harness/run_e2e_audit.py
```

| # | Cổng | PASS nghĩa là | Khi FAIL thì |
|---|---|---|---|
| 1 | `workspace` | `Cargo.toml` tồn tại | Khởi tạo workspace (Task 1.1) |
| 2 | `cargo check` | workspace biên dịch | Sửa lỗi type trước mọi việc khác |
| 3 | `cargo test` | unit + integration xanh | Không kết ca |
| 4 | `cargo clippy` | 0 warning dưới `-D warnings` | Sửa gốc, **không** `#[allow]` |
| 5 | `static audit` | < 700 dòng, ranh giới crate, không dependency cấm | Báo Người Dùng, không tự refactor |
| 6 | `bundled fonts` | có font nhúng | Copy `crates/text` + font (Task 1.2) |
| 7 | `fixture validation` | mọi fixture là Scene IR hợp lệ | Sửa schema hoặc fixture |
| 8 | **`render determinism`** | render 2 lần ⇒ cùng SHA-256 | **Dừng mọi việc**, đây là lỗi nghiêm trọng |
| 9 | `release build` | có `target/release/skaaa` | Sửa lỗi build release |
| 10 | `smoke test` | binary trả `--version`, mở được cửa sổ | Kiểm tra panic khởi động |

`SKIP` = chưa tới bước đó (chưa có workspace / binary / fixture). Không phải lỗi.

Tuỳ chọn:
```bash
python3 .agents/harness/run_e2e_audit.py --no-release   # lặp nhanh
python3 .agents/harness/run_e2e_audit.py --strict       # bắt buộc trước release
```

---

## PHẦN 2: CHECKLIST TRỰC QUAN

```bash
cargo run --release
```

### Bước 1: Mở tài liệu
- [ ] Mở `tests/fixtures/poster_basic.json` → canvas hiện nền gradient + chữ "SKAAA".
- [ ] Không có cảnh báo font sai. Nếu có, ghi lại tên font bị thiếu.

### Bước 2: Chọn & biến đổi (SK-06)
- [ ] Click chữ → hiện khung chọn + 8 handle + handle xoay.
- [ ] Kéo chữ → di chuyển; `Shift` khi resize giữ tỉ lệ.
- [ ] Xoay bằng handle → góc hiện trong Inspector đúng số.
- [ ] Phím mũi tên dịch 1px, `Shift`+mũi tên dịch 10px.

### Bước 3: Layers (SK-07)
- [ ] Kéo đổi thứ tự → canvas đổi ngay.
- [ ] Ẩn/hiện (con mắt), khoá (ổ khoá) → layer bị khoá không kéo được.
- [ ] Đổi opacity, đổi blend → thấy khác biệt rõ.

### Bước 4: Inspector & màu (SK-08)
- [ ] Sửa `size`, `weight`, `letter_spacing` → chữ đổi đúng.
- [ ] Color picker đổi màu; eyedropper hút được màu từ ảnh nền.

### Bước 5: Gõ chữ tại chỗ (SK-08)
- [ ] Nháy đúp chữ → caret xuất hiện, gõ được, `Ctrl+B/I` có tác dụng.
- [ ] `Esc` thoát, nội dung giữ nguyên.

### Bước 6: Undo/Redo (SK-09)
- [ ] Thực hiện 10 thao tác khác nhau → `Ctrl+Z` 10 lần quay về trạng thái đầu.
- [ ] `Ctrl+Y` làm lại đúng thứ tự.

### Bước 7: Xuất file (SK-04)
- [ ] Xuất PNG 1x → so với canvas, không lệch vị trí.
- [ ] Xuất PNG 2x → kích thước gấp đôi, nét gấp đôi (không phải phóng to mờ).
- [ ] Xuất 2 lần cùng cấu hình → 2 file giống hệt (kiểm bằng `sha256sum`).

### Bước 8: AI (SK-10..13)
- [ ] Nhập prompt → nhận Scene hợp lệ, không có HTML/JS nào xuất hiện.
- [ ] Sửa tay 1 field → field đó hiện 🔒.
- [ ] Ra lệnh tinh chỉnh → panel diff hiện đúng các dòng, field 🔒 không bị đổi.
- [ ] Huỷ (không áp) patch → document giữ nguyên byte-for-byte.

---

## PHẦN 3: XỬ LÝ KHI FAIL

1. **Cổng 8 (determinism) fail:** tìm nguồn bất định — `HashMap` trong đường render, timestamp, font hệ thống, random seed. Đây là lỗi ưu tiên cao nhất.
2. **Cổng 5 fail vì trần 700 dòng:** dừng, báo Người Dùng xin phương án.
3. **Cổng 4 fail:** sửa gốc, không `#[allow]`.
4. **Lỗi runtime:** chạy `/debug-workflow` để RCA trước khi sửa.
