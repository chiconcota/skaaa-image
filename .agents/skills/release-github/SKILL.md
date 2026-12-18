---
name: release-github
description: Quy trình phát hành Skaaa Image (SemVer, build release, changelog 3 tầng, GitHub Release)
---

# RELEASE WORKFLOW — SKAAA (/release-github)
@purpose: đóng gói, chuẩn hoá changelog và phát hành

## 1. ĐIỀU KIỆN TIÊN QUYẾT
1. Bump version trong `Cargo.toml` gốc và crate liên quan (SemVer theo `AGENTS.md` §5).
2. Toàn bộ cổng kỹ thuật xanh:
   ```bash
   python3 .agents/harness/run_e2e_audit.py --strict
   ```
   `--strict` bắt buộc: không cổng nào được `SKIP`.
3. Đã cập nhật `Recent Logs` trong `.skai-ai/1-overview/system_map.md`.
4. Working tree sạch (đã commit).

## 2. CHANGELOG 3 TẦNG
```markdown
# Release Notes - Skaaa Image {tag}
**Release Date:** {YYYY-MM-DD}
**Tag:** `{tag}`

### ✨ What's New
- **[Tên tính năng] ({crate}):** ví dụ Scene IR path layer, AI patch panel, SVG import.

### ⚡ Improvements
- **[Cải tiến] ({crate}):** thời gian render 4K, chất lượng anti-alias, dung lượng RAM.

### 🐛 Fixes
- **[Lỗi đã sửa] ({crate}):** mô tả lỗi + RCA + cách sửa.
```

## 3. PHÁT HÀNH
```bash
cargo build --release --bin skaaa
git tag -a vX.Y.Z -m "Release vX.Y.Z"
git push origin main
git push origin vX.Y.Z
```
Sau đó tạo GitHub Release, dán changelog, đính kèm `target/release/skaaa`
(hoặc gói tar.gz / .deb / AppImage nếu có).

## 4. NHẮC NHỞ
- Changelog phải nói **tính năng người dùng thấy được**, không liệt kê file đã sửa.
- Nếu Scene IR đổi định dạng ⇒ đó là MAJOR, phải kèm migration script.
