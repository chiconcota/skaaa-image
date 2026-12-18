# MODULE: AI (`crates/ai`) — L3
@crate: `skai-ai` | @layer: L3 | @status: 🔴 Chưa viết

## 1. VAI TRÒ
Cầu nối giữa prompt của con người và Scene IR. Ba việc:
1. **Sinh mới:** prompt + ảnh tham chiếu → `Document`.
2. **Tinh chỉnh:** `Document` + câu lệnh → `Vec<PatchOp>` (JSON Patch).
3. **Tự sửa:** validator báo lỗi → gửi lại cho AI (tối đa 3 vòng) → fallback template.

## 2. PHỤ THUỘC
- ✅ `skai-scene`, `serde_json`, `thiserror`, `reqwest` (blocking/rustls), `rmcp` (Chặng 4)
- ❌ `egui`, `skai-render`

## 3. TRỪU TƯỢNG PROVIDER
```rust
pub trait AiProvider {
    fn generate_scene(&self, req: &GenerateRequest) -> Result<Document, AiError>;
    fn refine(&self, doc: &Document, instruction: &str) -> Result<Vec<PatchOp>, AiError>;
}
```

| Backend | Khi nào dùng | Ghi chú |
|---|---|---|
| `OpencodeProvider` | Mặc định trên máy này | Gọi `opencode run` / v2 API; **không** lưu API key trong app |
| `OpenAiCompatProvider` | sensenova, Ollama, LM Studio, vLLM | `{ base_url, model, api_key }` |
| `MockProvider` | Test/CI | Fixture JSON, không tốn tiền, không cần mạng |

Chọn backend trong `settings.json`; mặc định `opencode`.

## 4. LUỒNG SINH MỚI
```text
prompt + ref_image
  → prompt_builder (system: schema Scene IR + 2 ví dụ + luật cấm)
  → provider.generate_scene()
  → strip markdown fence, parse JSON
  → scene.validate()
       ok   → trả Document
       lỗi  → repair(prompt + errors) ×3 → vẫn lỗi ⇒ Err(AiError::InvalidAfterRepair)
```
Thông điệp lỗi gửi lại AI **phải ngắn**: chỉ `{code, pointer, hint}`.

## 5. LUỒNG TINH CHỈNH (KHÔNG PHÁ VIỆC TAY)
```text
doc hiện tại + instruction
  → provider.refine()
  → patch ops
  → guard: chạm locked_fields? ⇒ loại op đó, ghi vào rejected[]
  → doc.clone().apply_patch() → validate
       ok   → trả patch + rejected[] cho UI hiện diff
       lỗi  → rollback, trả AiError::PatchInvalid
```

## 6. CẤU TRÚC FILE
```text
crates/ai/src/
├── lib.rs            # trait AiProvider, GenerateRequest, AiError
├── providers/        # opencode.rs, openai_compat.rs, mock.rs
├── prompt.rs         # system prompt + schema nhúng + few-shot
├── prompt/           # schema.md (include_str!), examples.md
├── repair.rs         # self-repair loop
├── patch_guard.rs    # locked_fields guard + diff cho UI
└── mcp.rs            # (Chặng 4) server rmcp
```

## 7. LUẬT
1. **Không bao giờ** tin JSON từ AI: luôn qua `skai-scene::validate`.
2. Không log prompt/response chứa API key.
3. Timeout + retry có backoff; huỷ được (cancel token) vì UI không được treo.
4. Chi phí: log `tokens_in/tokens_out` ra tracing để Người Dùng biết.
5. `MockProvider` bắt buộc để test chạy offline.

## 8. TEST
- `MockProvider` trả JSON hợp lệ → `Document` đúng.
- `MockProvider` trả JSON hỏng → repair loop chạy đúng 3 lần rồi `Err`.
- Patch chạm `locked_fields` → op bị loại, `rejected` có phần tử, doc không đổi.
- Patch làm doc invalid → rollback, doc giữ nguyên byte-for-byte.
