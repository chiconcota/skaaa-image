---
description: Quy trình phát hành Skaaa Image (SemVer, build release, changelog 3 tầng, GitHub Release)
---

# /release-github

**1. Điều kiện tiên quyết**
- Bump version trong `Cargo.toml` gốc + crate liên quan (SemVer theo `AGENTS.md` §5).
- `python3 .agents/harness/run_e2e_audit.py --strict` — không cổng nào được `SKIP`.
- Đã cập nhật `Recent Logs` trong `.skai-ai/1-overview/system_map.md`.
- Working tree sạch.

**2. Changelog 3 tầng**
```markdown
# Release Notes - Skaaa Image {tag}
**Release Date:** {YYYY-MM-DD}
**Tag:** `{tag}`

### ✨ What's New
- **[Tính năng] ({crate}):** ...

### ⚡ Improvements
- **[Cải tiến] ({crate}):** ...

### 🐛 Fixes
- **[Lỗi đã sửa] ({crate}):** lỗi + RCA + cách sửa.
```

**3. Phát hành**
```bash
cargo build --release --bin skaaa
git tag -a vX.Y.Z -m "Release vX.Y.Z"
git push origin main
git push origin vX.Y.Z
```
Tạo GitHub Release, dán changelog, đính kèm `target/release/skaaa`.

**4. Lưu ý**
- Changelog nói điều người dùng thấy được, không liệt kê file đã sửa.
- Scene IR đổi định dạng ⇒ MAJOR, kèm migration script.
