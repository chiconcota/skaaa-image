# SKAAA HARNESS

Four scripts, one job each. All of them are safe to run before the workspace
exists: they report `SKIP` instead of failing.

| Script | Purpose | When to run |
|---|---|---|
| `run_e2e_audit.py` | Technical gate: build, test, lint, static audit, determinism, smoke | Before `/end_session` and before any release |
| `audit.py` | Static audit: file size (< 700 lines), layer boundaries, forbidden dependencies | Any time, no compiler needed |
| `drive_feature.py` | Feature acceptance: drives the real binary against a fixture | When a feature claims to be done |
| `filesize_exceptions.txt` | Vendor allowlist for the 700 line cap | Only when copying upstream crates |

## 1. Technical gate

```bash
python3 .agents/harness/run_e2e_audit.py
```

Ten gates, each reporting `PASS` / `FAIL` / `SKIP`:

| # | Gate | What it proves |
|---|---|---|
| 1 | workspace | `Cargo.toml` exists |
| 2 | cargo check | the workspace compiles |
| 3 | cargo test | unit and integration tests pass |
| 4 | cargo clippy | no warning survives `-D warnings` |
| 5 | static audit | line cap, layer boundaries, forbidden dependencies |
| 6 | bundled fonts | deterministic text rendering is possible |
| 7 | fixture validation | every `tests/fixtures/*.json` is a valid Scene IR |
| 8 | **render determinism** | the same document renders to the same bytes twice |
| 9 | release build | `target/release/skaaa` is produced |
| 10 | smoke test | the binary answers `--version`, and launches if a display exists |

Gate 8 is the one that matters most. A render that differs between runs means
the human's manual edits cannot be trusted, so it is a hard failure.

Options:

```bash
python3 .agents/harness/run_e2e_audit.py --no-release   # skip the slow build
python3 .agents/harness/run_e2e_audit.py --strict       # SKIP counts as FAIL
```

## 2. Static audit

```bash
python3 .agents/harness/audit.py
python3 .agents/harness/audit.py --sizes-only
```

Checks:

- **File size** - every `skai-*` file must stay under 700 lines (warn at 650).
  Vendor crates listed in `filesize_exceptions.txt` are exempt.
- **Layering** - `skai-scene` may not depend on `egui`; `skai-raster2d` may not
  depend on `skai-scene`; the rules live in `LAYER_RULES` inside `audit.py`.
- **Forbidden** - `wgpu`, `vello`, `cosmic-text`, `blitz`, `stylo`, `taffy`,
  `servo`, `cef`, `webkit2gtk` are rejected anywhere in the tree.

## 3. Feature acceptance

```bash
python3 .agents/harness/drive_feature.py --list
python3 .agents/harness/drive_feature.py -f sk-02
python3 .agents/harness/drive_feature.py -f all
```

| Id | Check |
|---|---|
| `sk-01` | every fixture validates; a corrupted document is rejected |
| `sk-02` | text and shape render to a non-empty PNG |
| `sk-03` | an image asset resolves and composites |
| `sk-04` | the same document exports to PNG, JPEG and WebP |
| `sk-05` | the CLI answers `--version` and `render --help` |
| `sk-16` | a folder of fixtures renders to a folder of images |

Evidence is written to `target/feature_evidence/`.

## 4. Manual commands

```bash
cargo check --workspace --all-targets
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```
