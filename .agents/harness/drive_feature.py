#!/usr/bin/env python3
"""
Skaaa feature verification driver (drive_feature.py)
====================================================
Drives the real `skaaa` binary against the feature contracts in
`.skai-ai/1-overview/features/`. Each check returns PASS / FAIL / SKIP, so the
driver is usable before the binary exists.

Usage:
    python3 .agents/harness/drive_feature.py --list
    python3 .agents/harness/drive_feature.py -f sk-02
    python3 .agents/harness/drive_feature.py -f all
"""

from __future__ import annotations

import argparse
import hashlib
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
FIXTURES = ROOT / "tests" / "fixtures"
FEATURES_DIR = ROOT / ".skai-ai" / "1-overview" / "features"
EVIDENCE = ROOT / "target" / "feature_evidence"
BINARIES = [
    ROOT / "target" / "release" / "skaaa",
    ROOT / "target" / "debug" / "skaaa",
]

PASS, FAIL, SKIP = "PASS", "FAIL", "SKIP"


def binary() -> Path | None:
    for candidate in BINARIES:
        if candidate.exists():
            return candidate
    return None


def run(cmd: list[str], timeout: int = 120) -> tuple[bool, str, float]:
    started = time.time()
    try:
        proc = subprocess.run(
            cmd, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
            text=True, timeout=timeout,
        )
    except (FileNotFoundError, subprocess.TimeoutExpired) as exc:
        return False, str(exc), time.time() - started
    return proc.returncode == 0, proc.stdout, time.time() - started


def fixtures() -> list[Path]:
    return sorted(FIXTURES.glob("*.json")) if FIXTURES.exists() else []


def evidence_dir() -> Path:
    EVIDENCE.mkdir(parents=True, exist_ok=True)
    return EVIDENCE


# --- feature checks ---------------------------------------------------------

def check_scene_ir() -> tuple[str, str]:
    """SK-01: every fixture validates, and a corrupted copy is rejected."""
    bin_path = binary()
    if not bin_path:
        return SKIP, "skaaa binary not built"
    files = fixtures()
    if not files:
        return SKIP, "no tests/fixtures/*.json"

    for fixture in files:
        ok, out, _ = run([str(bin_path), "validate", str(fixture)], timeout=60)
        if not ok:
            return FAIL, f"{fixture.name} rejected: {out.strip()[-160:]}"

    with tempfile.TemporaryDirectory() as tmp:
        broken = Path(tmp) / "broken.json"
        broken.write_text('{"version": 1, "canvas": {"w": -5, "h": 10}, "layers": []}')
        ok, _, _ = run([str(bin_path), "validate", str(broken)], timeout=60)
        if ok:
            return FAIL, "invalid document was accepted (E002 not enforced)"
    return PASS, f"{len(files)} fixture(s) valid, invalid document rejected"


def check_render_text_shape() -> tuple[str, str]:
    """SK-02: text + shape render to a non-empty PNG with a stable hash."""
    bin_path = binary()
    if not bin_path:
        return SKIP, "skaaa binary not built"
    fixture = FIXTURES / "poster_basic.json"
    if not fixture.exists():
        return SKIP, "poster_basic.json missing"
    out_png = evidence_dir() / "poster_basic.png"
    out_png.unlink(missing_ok=True)
    ok, out, dt = run([str(bin_path), "render", str(fixture), "-o", str(out_png)])
    if not ok:
        return FAIL, out.strip()[-160:]
    if not out_png.exists() or out_png.stat().st_size == 0:
        return FAIL, "no output file produced"
    digest = hashlib.sha256(out_png.read_bytes()).hexdigest()[:16]
    return PASS, f"{out_png.stat().st_size} bytes, sha256:{digest}, {dt * 1000:.0f}ms"


def check_render_image() -> tuple[str, str]:
    """SK-03: an image asset is resolved and composited."""
    bin_path = binary()
    if not bin_path:
        return SKIP, "skaaa binary not built"
    fixture = FIXTURES / "poster_image.json"
    if not fixture.exists():
        return SKIP, "poster_image.json missing (needs an asset fixture)"
    out_png = evidence_dir() / "poster_image.png"
    ok, out, _ = run([str(bin_path), "render", str(fixture), "-o", str(out_png)])
    if not ok or not out_png.exists():
        return FAIL, out.strip()[-160:]
    return PASS, f"{out_png.stat().st_size} bytes"


def check_export() -> tuple[str, str]:
    """SK-04: the same document exports to several formats."""
    bin_path = binary()
    if not bin_path:
        return SKIP, "skaaa binary not built"
    fixture = FIXTURES / "poster_basic.json"
    if not fixture.exists():
        return SKIP, "poster_basic.json missing"
    produced = []
    for suffix in (".png", ".jpg", ".webp"):
        target = evidence_dir() / f"export{suffix}"
        target.unlink(missing_ok=True)
        ok, out, _ = run([str(bin_path), "render", str(fixture), "-o", str(target)])
        if not ok or not target.exists() or target.stat().st_size == 0:
            return FAIL, f"{suffix} export failed: {out.strip()[-120:]}"
        produced.append(suffix)
    return PASS, f"exported {', '.join(produced)}"


def check_cli() -> tuple[str, str]:
    """SK-05: the CLI answers --version and --help."""
    bin_path = binary()
    if not bin_path:
        return SKIP, "skaaa binary not built"
    ok, out, _ = run([str(bin_path), "--version"], timeout=30)
    if not ok:
        return FAIL, out.strip()[-120:]
    ok, out, _ = run([str(bin_path), "render", "--help"], timeout=30)
    if not ok:
        return FAIL, "render subcommand has no help"
    return PASS, out.strip().splitlines()[0][:80]


def check_batch() -> tuple[str, str]:
    """SK-16: a folder of fixtures renders to a folder of images."""
    bin_path = binary()
    if not bin_path:
        return SKIP, "skaaa binary not built"
    files = fixtures()
    if len(files) < 2:
        return SKIP, "need at least 2 fixtures for a batch run"
    out_dir = evidence_dir() / "batch"
    shutil.rmtree(out_dir, ignore_errors=True)
    out_dir.mkdir(parents=True, exist_ok=True)
    ok, out, _ = run([str(bin_path), "batch", str(FIXTURES), "-o", str(out_dir)])
    if not ok:
        return FAIL, out.strip()[-160:]
    produced = list(out_dir.glob("*.png"))
    if len(produced) != len(files):
        return FAIL, f"expected {len(files)} images, got {len(produced)}"
    return PASS, f"{len(produced)} images"


FEATURES: dict[str, tuple[str, callable]] = {
    "sk-01": ("SK-01 Scene IR & Validate", check_scene_ir),
    "sk-02": ("SK-02 Render Text & Shape", check_render_text_shape),
    "sk-03": ("SK-03 Render Image Asset", check_render_image),
    "sk-04": ("SK-04 Export Formats", check_export),
    "sk-05": ("SK-05 CLI Headless", check_cli),
    "sk-16": ("SK-16 Batch Render", check_batch),
}


def main() -> None:
    parser = argparse.ArgumentParser(description="Skaaa feature verification driver")
    parser.add_argument("--feature", "-f", help="feature id (sk-01) or 'all'")
    parser.add_argument("--list", "-l", action="store_true", help="list feature ids")
    args = parser.parse_args()

    print("\n" + "=" * 70)
    print("  SKAAA FEATURE VERIFICATION")
    print("=" * 70)

    if args.list or not args.feature:
        for key, (label, _) in FEATURES.items():
            print(f"  {key:<6} {label}")
        print(f"\n  contracts: {FEATURES_DIR.relative_to(ROOT)}")
        if not args.feature:
            print("  usage: python3 .agents/harness/drive_feature.py -f all")
        return

    wanted = list(FEATURES) if args.feature.lower() == "all" else [args.feature.lower()]
    results: list[tuple[str, str, str]] = []

    for key in wanted:
        if key not in FEATURES:
            print(f"  unknown feature: {key}")
            continue
        label, func = FEATURES[key]
        status, note = func()
        results.append((label, status, note))
        color = {"PASS": "\033[32m", "FAIL": "\033[31m", "SKIP": "\033[33m"}[status]
        print(f"  [{color}{status}\033[0m] {label:<28} {note}")

    print("-" * 70)
    failed = [r for r in results if r[1] == FAIL]
    if failed:
        print(f"  {len(failed)} feature(s) failed.\n")
        sys.exit(1)
    print(f"  {len(results)} feature(s) checked, no failures.\n")
    sys.exit(0)


if __name__ == "__main__":
    main()
