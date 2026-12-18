#!/usr/bin/env python3
"""
Skaaa E2E audit harness (run_e2e_audit.py)
==========================================
Single entry point for the technical gate. Every step reports PASS / FAIL / SKIP
so the harness is usable before the workspace exists and strict once it does.

Gates:
  1. workspace   - Cargo.toml present
  2. check       - cargo check --workspace --all-targets
  3. test        - cargo test --workspace
  4. clippy      - cargo clippy --workspace --all-targets -- -D warnings
  5. audit       - static audit (file size + layering + forbidden deps)
  6. fonts       - bundled fonts present (determinism depends on it)
  7. validate    - every tests/fixtures/*.json passes `skaaa validate`
  8. determinism - each fixture renders twice to the same SHA-256
  9. release     - cargo build --release --bin skaa
 10. smoke       - `skaaa --version` (and a short GUI launch when a display exists)

Usage:
    python3 .agents/harness/run_e2e_audit.py
    python3 .agents/harness/run_e2e_audit.py --no-release
    python3 .agents/harness/run_e2e_audit.py --strict     # SKIP counts as FAIL
"""

from __future__ import annotations

import argparse
import hashlib
import os
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
FIXTURES = ROOT / "tests" / "fixtures"
RELEASE_BIN = ROOT / "target" / "release" / "skaaa"
FONT_DIRS = [ROOT / "assets" / "fonts", ROOT / "crates" / "text" / "assets"]
FONT_SUFFIXES = {".ttf", ".otf", ".ttc", ".woff2"}

PASS, FAIL, SKIP = "PASS", "FAIL", "SKIP"
COLORS = {
    "reset": "\033[0m", "bold": "\033[1m", "green": "\033[32m",
    "red": "\033[31m", "yellow": "\033[33m", "cyan": "\033[36m", "blue": "\033[34m",
}


def paint(text: str, *keys: str) -> str:
    return "".join(COLORS[k] for k in keys) + text + COLORS["reset"]


def run(cmd: list[str], timeout: int = 600) -> tuple[bool, str, float]:
    print(paint(f"  $ {' '.join(cmd)}", "blue"))
    started = time.time()
    try:
        proc = subprocess.run(
            cmd, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
            text=True, timeout=timeout,
        )
    except FileNotFoundError:
        return False, f"command not found: {cmd[0]}", 0.0
    except subprocess.TimeoutExpired:
        return False, f"timeout after {timeout}s", float(timeout)
    elapsed = time.time() - started
    if proc.returncode == 0:
        return True, proc.stdout, elapsed
    tail = "\n".join(proc.stdout.strip().splitlines()[-25:])
    return False, tail, elapsed


def record(results: list[tuple[str, str, str]], name: str, status: str, note: str = "") -> None:
    results.append((name, status, note))
    color = {PASS: "green", FAIL: "red", SKIP: "yellow"}[status]
    print(paint(f"  [{status}] {name}{(' - ' + note) if note else ''}", color))


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    digest.update(path.read_bytes())
    return digest.hexdigest()


def find_fonts() -> list[Path]:
    found: list[Path] = []
    for base in FONT_DIRS:
        if base.exists():
            found.extend(p for p in base.rglob("*") if p.suffix.lower() in FONT_SUFFIXES)
    return found


def gate_workspace() -> bool:
    return (ROOT / "Cargo.toml").exists()


def main() -> None:
    parser = argparse.ArgumentParser(description="Skaaa E2E audit harness")
    parser.add_argument("--no-release", action="store_true", help="skip the release build")
    parser.add_argument("--strict", action="store_true", help="treat SKIP as FAIL")
    args = parser.parse_args()

    print(paint("\n" + "=" * 70, "cyan", "bold"))
    print(paint("  SKAAA E2E AUDIT", "cyan", "bold"))
    print(paint("=" * 70, "cyan", "bold"))

    results: list[tuple[str, str, str]] = []
    has_workspace = gate_workspace()
    record(
        results, "workspace",
        PASS if has_workspace else SKIP,
        "Cargo.toml found" if has_workspace else "no Cargo.toml yet",
    )

    # 1-4: build gates, skipped until the workspace exists.
    if not has_workspace:
        for name in ("cargo check", "cargo test", "cargo clippy"):
            record(results, name, SKIP, "no Cargo.toml yet")
    else:
        ok, out, dt = run(["cargo", "check", "--workspace", "--all-targets"])
        record(results, "cargo check", PASS if ok else FAIL, "" if ok else out[-400:])
        if not ok:
            finish(results, args.strict)
            return

        ok, out, dt = run(["cargo", "test", "--workspace"])
        record(results, "cargo test", PASS if ok else FAIL, "" if ok else out[-400:])

        ok, out, dt = run(
            ["cargo", "clippy", "--workspace", "--all-targets", "--", "-D", "warnings"]
        )
        record(results, "cargo clippy", PASS if ok else FAIL, "" if ok else out[-400:])

    # 5: static audit always runs.
    ok, out, _ = run([sys.executable, ".agents/harness/audit.py", "--quiet"])
    record(results, "static audit", PASS if ok else FAIL, "" if ok else "see audit output above")

    # 6: fonts must be bundled for deterministic rendering.
    fonts = find_fonts()
    if fonts:
        record(results, "bundled fonts", PASS, f"{len(fonts)} font file(s)")
    else:
        record(results, "bundled fonts", SKIP, "assets/fonts is empty (Task 1.2)")

    # 7-8: fixture gates need both fixtures and a binary.
    fixtures = sorted(FIXTURES.glob("*.json")) if FIXTURES.exists() else []
    if not fixtures:
        record(results, "fixture validation", SKIP, "no tests/fixtures/*.json")
        record(results, "render determinism", SKIP, "no fixtures")
    elif not RELEASE_BIN.exists():
        record(results, "fixture validation", SKIP, "skaaa binary not built")
        record(results, "render determinism", SKIP, "skaaa binary not built")
    else:
        bad = []
        for fixture in fixtures:
            ok, out, _ = run([str(RELEASE_BIN), "validate", str(fixture)], timeout=60)
            if not ok:
                bad.append(f"{fixture.name}: {out[-200:]}")
        record(
            results, "fixture validation",
            PASS if not bad else FAIL, f"{len(fixtures)} fixture(s)" if not bad else "; ".join(bad),
        )

        mismatched = []
        with tempfile.TemporaryDirectory() as tmp:
            for fixture in fixtures:
                hashes = []
                for attempt in (1, 2):
                    out_png = Path(tmp) / f"{fixture.stem}_{attempt}.png"
                    ok, err, _ = run(
                        [str(RELEASE_BIN), "render", str(fixture), "-o", str(out_png)],
                        timeout=120,
                    )
                    if not ok or not out_png.exists():
                        mismatched.append(f"{fixture.name}: render failed ({err[-160:]})")
                        break
                    hashes.append(sha256(out_png))
                else:
                    if hashes[0] != hashes[1]:
                        mismatched.append(f"{fixture.name}: hash differs between runs")
        record(
            results, "render determinism",
            PASS if not mismatched else FAIL,
            "identical bytes on both runs" if not mismatched else "; ".join(mismatched),
        )

    # 9: release build.
    if args.no_release:
        record(results, "release build", SKIP, "--no-release")
    elif not has_workspace:
        record(results, "release build", SKIP, "no Cargo.toml yet")
    else:
        ok, out, _ = run(["cargo", "build", "--release", "--bin", "skaaa"], timeout=900)
        record(results, "release build", PASS if ok else FAIL, "" if ok else out[-400:])

    # 10: smoke test.
    if not RELEASE_BIN.exists():
        record(results, "smoke test", SKIP, "skaaa binary not built")
    else:
        ok, out, _ = run([str(RELEASE_BIN), "--version"], timeout=30)
        record(results, "smoke test", PASS if ok else FAIL, out.strip()[:80])
        has_display = bool(os.environ.get("DISPLAY") or os.environ.get("WAYLAND_DISPLAY"))
        if ok and has_display:
            try:
                proc = subprocess.run(
                    [str(RELEASE_BIN)], cwd=ROOT, stdout=subprocess.PIPE,
                    stderr=subprocess.STDOUT, text=True, timeout=3,
                )
                # 124 means the window stayed alive until we killed it: success.
                launched = proc.returncode in (0, 124)
            except subprocess.TimeoutExpired:
                launched = True
            record(results, "gui launch", PASS if launched else FAIL)

    finish(results, args.strict)


def finish(results: list[tuple[str, str, str]], strict: bool) -> None:
    print(paint("\n" + "-" * 70, "cyan"))
    for name, status, note in results:
        color = {PASS: "green", FAIL: "red", SKIP: "yellow"}[status]
        print(f"  {name:<22} {paint(status.ljust(5), color)}  {note}")
    print(paint("-" * 70, "cyan"))

    failed = [r for r in results if r[1] == FAIL]
    skipped = [r for r in results if r[1] == SKIP]

    if failed:
        print(paint(f"\n  {len(failed)} gate(s) failed. Fix before closing the session.\n", "red", "bold"))
        sys.exit(1)
    if strict and skipped:
        print(paint(f"\n  {len(skipped)} gate(s) skipped under --strict.\n", "red", "bold"))
        sys.exit(1)
    print(paint(f"\n  All gates passed ({len(skipped)} skipped).\n", "green", "bold"))
    sys.exit(0)


if __name__ == "__main__":
    main()
