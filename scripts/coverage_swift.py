#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Measure LLVM line coverage of the native macOS Beonux Clock Swift logic."""

from __future__ import annotations

import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCES = [
    "macos/Sources/ClockBridge.swift",
    "macos/Sources/ClockModel.swift",
]
MINIMUM_PERCENT = 95.0


def run_tool(words: list[str], env: dict[str, str]) -> str:
    """Run a toolchain command and return its standard output."""
    return subprocess.run(words, check=True, text=True, stdout=subprocess.PIPE, cwd=ROOT, env=env).stdout


def measure_swift() -> dict[str, tuple[int, int]]:
    """Build with coverage instrumentation, run the Swift tests, and parse llvm-cov JSON."""
    env = os.environ.copy()
    target_dir = Path(env.get("CARGO_TARGET_DIR", ROOT / "target"))
    module_cache = env.get("SWIFT_MODULE_CACHE", "/tmp/beonux-clock-swift-cache")
    Path(module_cache).mkdir(parents=True, exist_ok=True)
    subprocess.run(
        ["cargo", "build", "--locked", "--offline", "-p", "beonux-clock-ffi"],
        check=True,
        cwd=ROOT,
        env=env,
    )
    with tempfile.TemporaryDirectory() as folder:
        binary = Path(folder) / "beonux-clock-macos-cov"
        profraw = Path(folder) / "default.profraw"
        profdata = Path(folder) / "default.profdata"
        run_tool(
            [
                "swiftc",
                "-Onone",
                "-parse-as-library",
                "-profile-generate",
                "-profile-coverage-mapping",
                "-module-cache-path",
                module_cache,
                "-module-name",
                "BeonuxClockTests",
                "-I",
                "ffi/include",
                "-L",
                str(target_dir / "debug"),
                "-lbeonux_clock_ffi",
                "-framework",
                "AppKit",
                "-o",
                str(binary),
                *SOURCES,
                "macos/Tests/ClockTests.swift",
            ],
            env,
        )
        test_env = env.copy()
        test_env["LLVM_PROFILE_FILE"] = str(profraw)
        subprocess.run([str(binary)], check=True, cwd=ROOT, env=test_env)
        run_tool(["xcrun", "llvm-profdata", "merge", "-sparse", str(profraw), "-o", str(profdata)], env)
        exported = run_tool(
            ["xcrun", "llvm-cov", "export", "-instr-profile", str(profdata), str(binary)],
            env,
        )
    parsed = json.loads(exported)
    counts: dict[str, tuple[int, int]] = {}
    for entry in parsed["data"][0]["files"]:
        filename = Path(entry["filename"]).resolve()
        try:
            rel = str(filename.relative_to(ROOT))
        except ValueError:
            continue
        if rel in SOURCES:
            lines = entry["summary"]["lines"]
            counts[rel] = (int(lines["covered"]), int(lines["count"]))
    return counts


def report_coverage(counts: dict[str, tuple[int, int]]) -> bool:
    """Print per-file and total Swift line coverage; return True if threshold passes."""
    total_covered = 0
    total_lines = 0
    for path in SOURCES:
        covered, count = counts.get(path, (0, 0))
        total_covered += covered
        total_lines += count
        pct = 100.0 * covered / count if count else 0.0
        print(f"[swift-coverage] {path}: {pct:.2f}% ({covered}/{count} lines)")
    total_pct = 100.0 * total_covered / total_lines if total_lines else 0.0
    print(f"[swift-coverage] total: {total_pct:.2f}% ({total_covered}/{total_lines} lines)")
    return total_pct >= MINIMUM_PERCENT


def main() -> int:
    """Run Swift coverage and exit 0 when above threshold."""
    return 0 if report_coverage(measure_swift()) else 1


if __name__ == "__main__":
    sys.exit(main())
