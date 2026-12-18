#!/usr/bin/env python3
"""
Skaaa static audit harness (audit.py)
=====================================
Runs without a compiler. Three checks:

1. FILE SIZE  - every `skai-*` source file must stay under 700 lines.
                Vendor crates (filmcraft-*) are exempt via filesize_exceptions.txt.
2. LAYERING   - crate dependencies must respect the L0..L5 boundaries
                declared in AGENTS.md.
3. FORBIDDEN  - no browser engine, GPU, or NLE dependency may enter the tree.

Usage:
    python3 .agents/harness/audit.py
    python3 .agents/harness/audit.py --sizes-only
    python3 .agents/harness/audit.py --strict     # treat >650 lines as failure
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

try:
    import tomllib  # Python 3.11+
except ModuleNotFoundError:  # pragma: no cover
    tomllib = None

ROOT = Path(__file__).resolve().parent.parent.parent
SOURCE_DIRS = [ROOT / "apps", ROOT / "crates"]
EXCEPTIONS_FILE = Path(__file__).resolve().parent / "filesize_exceptions.txt"

WARN_LINES = 650
FAIL_LINES = 700

# Anything matching one of these is upstream code and exempt from the line cap.
VENDOR_PATTERNS = ("filmcraft-", "vendor/", "target/", "reference/")

# Layer -> package names this crate is allowed to depend on.
LAYER_RULES: dict[str, set[str]] = {
    "skai-scene": {"serde", "serde_json", "thiserror", "filmcraft-geom", "filmcraft-color"},
    "skai-raster2d": {"filmcraft-text", "filmcraft-geom", "filmcraft-color", "thiserror"},
    "skai-render": {
        "skai-scene", "skai-raster2d", "filmcraft-text", "filmcraft-geom",
        "filmcraft-color", "image", "thiserror",
    },
    "skai-export": {"image", "thiserror"},
    "skai-ai": {"skai-scene", "serde_json", "thiserror", "reqwest", "rmcp"},
    "skai-ui": {
        "skai-scene", "skai-render", "filmcraft-text", "filmcraft-geom",
        "filmcraft-color", "egui", "eframe", "thiserror",
    },
    "skaaa": None,  # application layer: unrestricted
}

# Never allowed anywhere in the tree.
FORBIDDEN = {
    "wgpu", "vello", "cosmic-text", "blitz", "stylo", "taffy", "servo",
    "cef", "cef-dll-sys", "webkit2gtk", "gtkwebkit",
}

C = {
    "reset": "\033[0m", "bold": "\033[1m", "green": "\033[32m",
    "red": "\033[31m", "yellow": "\033[33m", "cyan": "\033[36m", "gray": "\033[90m",
}


def paint(text: str, *keys: str) -> str:
    return "".join(C[k] for k in keys) + text + C["reset"]


def load_exceptions() -> set[str]:
    if not EXCEPTIONS_FILE.exists():
        return set()
    entries = set()
    for raw in EXCEPTIONS_FILE.read_text(encoding="utf-8").splitlines():
        line = raw.strip()
        if line and not line.startswith("#"):
            entries.add(line.rstrip("/"))
    return entries


def is_vendor(rel: str, exceptions: set[str]) -> bool:
    norm = rel.replace("\\", "/")
    if any(norm == e or norm.startswith(e + "/") for e in exceptions):
        return True
    return any(p in norm for p in VENDOR_PATTERNS)


def audit_file_sizes(strict: bool, verbose: bool) -> int:
    print(paint("\n  FILE SIZE AUDIT (< 700 lines)", "cyan", "bold"))
    exceptions = load_exceptions()
    checked = ok = 0
    warn: list[tuple[str, int]] = []
    fail: list[tuple[str, int]] = []
    vendor = 0

    for base in SOURCE_DIRS:
        if not base.exists():
            continue
        for path in sorted(base.rglob("*.rs")):
            rel = str(path.relative_to(ROOT)).replace("\\", "/")
            checked += 1
            lines = len(path.read_text(encoding="utf-8", errors="ignore").splitlines())
            if is_vendor(rel, exceptions):
                vendor += 1
                if verbose:
                    print(paint(f"    vendor exempt  {rel} ({lines})", "gray"))
                continue
            if lines >= FAIL_LINES:
                fail.append((rel, lines))
                print(paint(f"    FAIL {rel} ({lines} lines) -> report to the user", "red", "bold"))
            elif lines > WARN_LINES:
                warn.append((rel, lines))
                print(paint(f"    warn {rel} ({lines} lines) -> close to the cap", "yellow"))
            else:
                ok += 1
                if verbose:
                    print(paint(f"    ok   {rel} ({lines} lines)", "green"))

    print(f"    checked {checked} | ok {ok} | warn {len(warn)} | fail {len(fail)} | vendor {vendor}")
    if fail:
        return 1
    if strict and warn:
        return 1
    return 0


def crate_packages() -> dict[str, tuple[str, set[str]]]:
    """Map crate directory name -> (package name, dependency set)."""
    found: dict[str, tuple[str, set[str]]] = {}
    if tomllib is None:
        return found
    for cargo in sorted((ROOT / "crates").glob("*/Cargo.toml")):
        try:
            data = tomllib.loads(cargo.read_text(encoding="utf-8"))
        except (OSError, tomllib.TOMLDecodeError):
            continue
        name = data.get("package", {}).get("name")
        if not name:
            continue
        deps: set[str] = set()
        for section in ("dependencies", "dev-dependencies", "build-dependencies"):
            table = data.get(section, {})
            if isinstance(table, dict):
                deps.update(table.keys())
        found[cargo.parent.name] = (name, deps)
    return found


def audit_layers() -> int:
    print(paint("\n  LAYER BOUNDARY AUDIT (L0..L5)", "cyan", "bold"))
    if tomllib is None:
        print(paint("    skipped: python < 3.11 (no tomllib)", "yellow"))
        return 0

    packages = crate_packages()
    if not packages:
        print(paint("    skipped: no crates/*/Cargo.toml found yet", "yellow"))
        return 0

    failures = 0
    exceptions = load_exceptions()

    for _dir, (name, deps) in sorted(packages.items()):
        if is_vendor(name, exceptions):
            continue

        for dep in sorted(deps & FORBIDDEN):
            print(paint(f"    forbidden dependency: {name} -> {dep}", "red", "bold"))
            failures += 1

        allowed = LAYER_RULES.get(name)
        if allowed is None:
            if name.startswith("skai-"):
                print(paint(f"    no layer rule declared for {name}", "yellow"))
            continue

        for dep in sorted(deps):
            if dep.startswith("filmcraft-") or dep in allowed:
                continue
            print(paint(f"    layer violation: {name} -> {dep}", "red"))
            failures += 1

    if failures == 0:
        print(paint("    all crates respect their layer", "green"))
    return 1 if failures else 0


def main() -> None:
    parser = argparse.ArgumentParser(description="Skaaa static audit harness")
    parser.add_argument("--sizes-only", action="store_true", help="only run the file size audit")
    parser.add_argument("--strict", action="store_true", help="fail on >650 line warnings")
    parser.add_argument("--quiet", action="store_true", help="hide per-file output")
    args = parser.parse_args()

    print(paint("=" * 70, "cyan", "bold"))
    print(paint("  SKAAA STATIC AUDIT", "cyan", "bold"))
    print(paint("=" * 70, "cyan", "bold"))

    code = audit_file_sizes(strict=args.strict, verbose=not args.quiet)
    if not args.sizes_only:
        code |= audit_layers()

    if code == 0:
        print(paint("\n  RESULT: PASS\n", "green", "bold"))
    else:
        print(paint("\n  RESULT: FAIL - report to the user before refactoring\n", "red", "bold"))
    sys.exit(code)


if __name__ == "__main__":
    main()
