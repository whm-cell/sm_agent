#!/usr/bin/env python3
"""Run the STAGE-05 release-candidate smoke suite.

The suite intentionally stays on default local/offline-safe product paths. It
does not enable the opt-in Z.ai live smoke tests and does not print secrets.
"""

from __future__ import annotations

import argparse
import subprocess
import sys
from collections.abc import Sequence
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]


def run_step(name: str, command: Sequence[str]) -> None:
    print(f"\n==> {name}", flush=True)
    print("$ " + " ".join(command), flush=True)
    subprocess.run(command, cwd=ROOT, check=True)


def run_secret_scan() -> None:
    print("\n==> Secret scan", flush=True)
    pattern = (
        r"Bearer [A-Za-z0-9_.-]{20,}|"
        r"api[_-]?key\s*[:=]\s*[\"']?[A-Za-z0-9._-]{20,}|"
        r"authorization\s*[:=]\s*[\"']?[A-Za-z0-9._-]{20,}"
    )
    command = [
        "rg",
        "-n",
        "-m",
        "20",
        pattern,
        "docs",
        "src-tauri/src",
        "src",
        "package.json",
        "scripts",
    ]
    print("$ " + " ".join(command), flush=True)
    result = subprocess.run(command, cwd=ROOT, check=False)
    if result.returncode == 0:
        raise SystemExit("secret scan found candidate secret material")
    if result.returncode != 1:
        raise SystemExit(f"secret scan failed with exit code {result.returncode}")
    print("No candidate secret material found.", flush=True)


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Run STAGE-05 release-candidate smoke checks."
    )
    parser.add_argument(
        "--skip-tauri-build",
        action="store_true",
        help="Skip the Tauri debug build smoke when the local toolchain is unavailable.",
    )
    args = parser.parse_args()

    run_step(
        "Rust format",
        ["cargo", "fmt", "--manifest-path", "src-tauri/Cargo.toml", "--", "--check"],
    )
    run_step("Rust tests", ["cargo", "test", "--manifest-path", "src-tauri/Cargo.toml"])
    run_step("Frontend typecheck", ["pnpm", "check"])
    run_step("Frontend static build", ["pnpm", "build"])

    if args.skip_tauri_build:
        print("\n==> Tauri debug build smoke skipped by flag", flush=True)
    else:
        run_step(
            "Tauri debug build smoke",
            ["pnpm", "tauri", "build", "--debug", "--no-bundle", "--ci"],
        )

    run_step(
        "Requirements shape",
        [".codex/hooks/run_with_repo_python.sh", "scripts/check_requirements_shape.py"],
    )
    run_step(
        "AI governance",
        [".codex/hooks/run_with_repo_python.sh", "scripts/check_ai_governance.py"],
    )
    run_step(
        "Context budget",
        [".codex/hooks/run_with_repo_python.sh", "scripts/check_context_budget.py"],
    )
    run_step(
        "Code shape",
        [".codex/hooks/run_with_repo_python.sh", "scripts/check_code_shape.py", "--all"],
    )
    run_step("Whitespace", ["git", "diff", "--check"])
    run_secret_scan()

    print("\nSTAGE-05 release-candidate smoke passed.", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
