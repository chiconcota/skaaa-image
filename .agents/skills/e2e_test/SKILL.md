---
name: e2e_test
description: Chạy cổng kiểm thử kỹ thuật Skaaa (10 cổng: build, test, clippy, audit tĩnh, font, validate, determinism, release, smoke)
---

# CỔNG KỸ THUẬT: /e2e_test

## 1. KÍCH HOẠT
```bash
python3 .agents/harness/run_e2e_audit.py
```

## 2. ĐỌC KẾT QUẢ — 10 CỔNG

| # | Cổng | PASS nghĩa là |
|---|---|---|
| 1 | `workspace` | `Cargo.toml` tồn tại |
| 2 | `cargo check` | workspace biên dịch |
| 3 | `cargo test` | unit + integration test xanh |
| 4 | `cargo clippy` | không warning nào sống sót `-D warnings` |
| 5 | `static audit` | trần 700 dòng + ranh giới crate + không dependency cấm |
| 6 | `bundled fonts` | có font nhúng ⇒ render tất định được |
| 7 | `fixture validation` | mọi `tests/fixtures/*.json` là Scene IR hợp lệ |
| 8 | **`render determinism`** | cùng document render 2 lần ⇒ **cùng SHA-256** |
| 9 | `release build` | `target/release/skaaa` được tạo |
| 10 | `smoke test` | binary trả `--version`, và mở cửa sổ nếu có display |

`SKIP` = chưa tới bước đó (chưa có workspace/binary/fixture). Không phải lỗi.

## 3. QUY TẮC
- Cổng 8 fail ⇒ **dừng mọi việc**, đây là lỗi nghiêm trọng: chỉnh tay của Người Dùng không còn đáng tin.
- Cổng 5 fail ⇒ file chạm 700 dòng hoặc crate phụ thuộc sai tầng. Báo Người Dùng, **không tự refactor**.
- Cổng 4 fail ⇒ không vá bằng `#[allow(...)]`; sửa gốc.
- Muốn bỏ cổng 9 khi lặp nhanh: `--no-release`. Không dùng khi kết ca.
- Chạy `--strict` trước khi release: mọi `SKIP` thành `FAIL`.

## 4. SAU KHI PASS
Hướng dẫn Người Dùng chạy trực quan:
```bash
cargo run --release
```
Đối chiếu checklist tại `.agents/workflows/e2e-test-workflow.md`.
