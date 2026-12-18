---
name: verify-feature
description: "Kiểm thử chấp nhận nghiệp vụ (Feature Acceptance) — lái binary thật theo kịch bản SK-01..SK-16 trong .skai-ai/1-overview/features/"
---

# KIỂM THỬ NGHIỆP VỤ: /verify-feature
@target: Skaaa Image | @level: Feature Acceptance Gate (tầng 2)

> `/e2e_test` = cổng kỹ thuật (build, test, determinism).
> `/verify-feature` = cổng nghiệp vụ: lái app như người dùng thật và bắt bằng chứng.

---

## BƯỚC 1: TRA KỊCH BẢN
Đọc file đặc tả tương ứng trong `.skai-ai/1-overview/features/`.
Nếu chưa có file kịch bản ⇒ báo Người Dùng, không tự bịa tiêu chuẩn nghiệm thu.

Bản đồ: `SK-01..SK-16` tại `.skai-ai/1-overview/feature_map.md`.

## BƯỚC 2: LÁI APP
```bash
python3 .agents/harness/drive_feature.py --list
python3 .agents/harness/drive_feature.py -f sk-02
python3 .agents/harness/drive_feature.py -f all
```

| Id | Kiểm gì |
|---|---|
| `sk-01` | mọi fixture validate được; document hỏng bị từ chối |
| `sk-02` | text + shape → PNG không rỗng |
| `sk-03` | asset ảnh resolve và composite được |
| `sk-04` | cùng document xuất PNG/JPEG/WebP |
| `sk-05` | CLI trả `--version` và `render --help` |
| `sk-16` | thư mục fixture → thư mục ảnh |

## BƯỚC 3: THU BẰNG CHỨNG
- Ảnh tại `target/feature_evidence/`.
- Thời gian render, kích thước file, SHA-256.
- Exit code 0.

## BƯỚC 4: KẾT LUẬN
- `PASS` — khớp toàn bộ tiêu chí trong file kịch bản.
- `FAIL` — trình bày RCA + phương án, **chờ Người Dùng duyệt** trước khi sửa.
- `SKIP` — nêu rõ thiếu tiền đề gì (binary, fixture, asset).
