#!/usr/bin/env python3
"""Check local readiness for macOS beta signing and notarization."""

from __future__ import annotations

import argparse
import json
import os
import platform
import re
import shutil
import subprocess
from collections.abc import Sequence
from dataclasses import dataclass
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]


@dataclass(frozen=True)
class CheckResult:
    name: str
    status: str
    detail: str

    @property
    def ready(self) -> bool:
        return self.status == "ok"


def run_command(command: Sequence[str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        command,
        cwd=ROOT,
        capture_output=True,
        check=False,
        text=True,
    )


def command_check(name: str, executable: str) -> CheckResult:
    path = shutil.which(executable)
    if path is None:
        return CheckResult(name, "missing", f"{executable} not found on PATH")
    return CheckResult(name, "ok", path)


def xcrun_notarytool_check() -> CheckResult:
    if shutil.which("xcrun") is None:
        return CheckResult("notarytool", "missing", "xcrun not found on PATH")
    result = run_command(["xcrun", "notarytool", "--version"])
    output = (result.stdout or result.stderr).strip()
    if result.returncode != 0:
        return CheckResult("notarytool", "missing", output or "notarytool unavailable")
    return CheckResult("notarytool", "ok", output)


def developer_id_identities() -> list[str]:
    result = run_command(["security", "find-identity", "-v", "-p", "codesigning"])
    if result.returncode != 0:
        return []
    identities: list[str] = []
    for line in result.stdout.splitlines():
        if "Developer ID Application:" not in line:
            continue
        match = re.search(r'"([^"]+)"', line)
        identities.append(match.group(1) if match else line.strip())
    return identities


def developer_id_check() -> CheckResult:
    if shutil.which("security") is None:
        return CheckResult("developer-id-certificate", "missing", "security not found")
    identities = developer_id_identities()
    if not identities:
        return CheckResult(
            "developer-id-certificate",
            "missing",
            "no Developer ID Application identity found in keychain",
        )
    return CheckResult(
        "developer-id-certificate",
        "ok",
        f"{len(identities)} Developer ID Application identity found",
    )


def notary_profile_check(profile: str | None) -> CheckResult:
    if not profile:
        return CheckResult(
            "notary-profile",
            "missing",
            "set MCP_SKILLS_BROWSER_NOTARY_PROFILE or pass --profile",
        )
    return CheckResult(
        "notary-profile",
        "configured",
        f"profile name provided: {profile}",
    )


def build_report(args: argparse.Namespace) -> dict[str, object]:
    checks = [
        CheckResult(
            "platform",
            "ok" if platform.system() == "Darwin" else "missing",
            platform.platform(),
        ),
        command_check("codesign", "codesign"),
        command_check("security", "security"),
        xcrun_notarytool_check(),
        developer_id_check(),
        notary_profile_check(args.profile),
    ]
    signing_ready = all(
        check.ready
        for check in checks
        if check.name in {"platform", "codesign", "security", "developer-id-certificate"}
    )
    notarization_ready = signing_ready and all(
        check.status in {"ok", "configured"}
        for check in checks
        if check.name in {"notarytool", "notary-profile"}
    )
    return {
        "schema": "mcp-skills-browser.signing-readiness.v1",
        "signingReady": signing_ready,
        "notarizationReady": notarization_ready,
        "networkChecked": False,
        "checks": [check.__dict__ for check in checks],
        "nextSteps": next_steps(signing_ready, notarization_ready),
    }


def next_steps(signing_ready: bool, notarization_ready: bool) -> list[str]:
    if notarization_ready:
        return ["Run a signed packaging command with explicit notarization upload."]
    if signing_ready:
        return [
            "Configure notarytool credentials outside the repo.",
            "Set MCP_SKILLS_BROWSER_NOTARY_PROFILE for local notarization checks.",
        ]
    return [
        "Install a Developer ID Application certificate in the login keychain.",
        "Re-run pnpm beta:signing:doctor before enabling signed packaging.",
    ]


def print_text_report(report: dict[str, object]) -> None:
    print("STAGE-07 beta signing readiness")
    print(f"- signingReady: {str(report['signingReady']).lower()}")
    print(f"- notarizationReady: {str(report['notarizationReady']).lower()}")
    print("- networkChecked: false")
    for check in report["checks"]:
        assert isinstance(check, dict)
        print(f"- {check['name']}: {check['status']} ({check['detail']})")
    print("Next steps:")
    for step in report["nextSteps"]:
        print(f"- {step}")


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Check local readiness for macOS beta signing/notarization."
    )
    parser.add_argument(
        "--profile",
        default=os.environ.get("MCP_SKILLS_BROWSER_NOTARY_PROFILE"),
        help="Local notarytool keychain profile name. Does not contact Apple.",
    )
    parser.add_argument("--json", action="store_true", help="Print JSON report.")
    parser.add_argument(
        "--require-ready",
        action="store_true",
        help="Exit non-zero unless signing and notarization are ready.",
    )
    return parser.parse_args()


def main() -> int:
    args = parse_args()
    report = build_report(args)
    if args.json:
        print(json.dumps(report, indent=2, sort_keys=True))
    else:
        print_text_report(report)
    if args.require_ready and not report["notarizationReady"]:
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
