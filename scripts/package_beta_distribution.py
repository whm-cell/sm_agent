#!/usr/bin/env python3
"""Create a local unsigned beta package for MCP Skills Browser."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import subprocess
import tarfile
from collections.abc import Sequence
from datetime import UTC, datetime
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
DIST_ROOT = ROOT / "dist" / "beta"


def run_step(name: str, command: Sequence[str]) -> None:
    print(f"\n==> {name}", flush=True)
    print("$ " + " ".join(command), flush=True)
    subprocess.run(command, cwd=ROOT, check=True)


def read_json(path: Path) -> dict[str, object]:
    return json.loads(path.read_text(encoding="utf-8"))


def git_output(args: Sequence[str]) -> str:
    result = subprocess.run(
        ["git", *args],
        cwd=ROOT,
        capture_output=True,
        check=False,
        text=True,
    )
    if result.returncode != 0:
        return "unknown"
    return result.stdout.strip()


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def directory_digest(root: Path) -> dict[str, object]:
    digest = hashlib.sha256()
    file_count = 0
    byte_count = 0
    for path in sorted(root.rglob("*")):
        relative = path.relative_to(root).as_posix()
        if path.is_symlink():
            digest.update(f"link\0{relative}\0{os.readlink(path)}\0".encode())
            continue
        if not path.is_file():
            continue
        file_count += 1
        size = path.stat().st_size
        byte_count += size
        digest.update(f"file\0{relative}\0{size}\0".encode())
        digest.update(sha256_file(path).encode())
    return {
        "algorithm": "sha256-tree-v1",
        "digest": digest.hexdigest(),
        "files": file_count,
        "bytes": byte_count,
    }


def locate_app_bundle(product_name: str) -> Path:
    bundle_dir = ROOT / "src-tauri" / "target" / "debug" / "bundle" / "macos"
    expected = bundle_dir / f"{product_name}.app"
    if expected.exists():
        return expected
    matches = sorted(bundle_dir.glob("*.app"))
    if len(matches) == 1:
        return matches[0]
    raise FileNotFoundError(f"could not locate beta .app bundle in {bundle_dir}")


def parse_codesign_properties(raw_output: str) -> dict[str, str | list[str]]:
    properties: dict[str, str | list[str]] = {"authorities": []}
    authorities: list[str] = []
    for raw_line in raw_output.splitlines():
        if "=" not in raw_line:
            continue
        key, value = raw_line.split("=", 1)
        if key == "Authority":
            authorities.append(value)
            continue
        properties[key] = value
    properties["authorities"] = authorities
    return properties


def signature_status(properties: dict[str, str | list[str]]) -> str:
    signature = str(properties.get("Signature", "")).lower()
    authorities = properties.get("authorities", [])
    if signature == "adhoc":
        return "ad-hoc"
    if isinstance(authorities, list) and any(
        str(authority).startswith("Developer ID Application:")
        for authority in authorities
    ):
        return "developer-id-application"
    if signature:
        return "signed-other"
    return "unsigned"


def inspect_signature(app_bundle: Path) -> dict[str, object]:
    result = subprocess.run(
        ["codesign", "-dv", str(app_bundle)],
        cwd=ROOT,
        capture_output=True,
        check=False,
        text=True,
    )
    raw_output = "\n".join([result.stdout.strip(), result.stderr.strip()]).strip()
    if result.returncode != 0:
        return {
            "status": "unsigned",
            "distributionSigned": False,
            "teamIdentifier": None,
            "authorities": [],
            "rawSummary": raw_output.splitlines()[:6],
        }

    properties = parse_codesign_properties(raw_output)
    status = signature_status(properties)
    team_identifier = properties.get("TeamIdentifier")
    if team_identifier == "not set":
        team_identifier = None
    return {
        "status": status,
        "distributionSigned": status == "developer-id-application",
        "teamIdentifier": team_identifier,
        "signature": properties.get("Signature"),
        "codeDirectory": properties.get("CodeDirectory v"),
        "authorities": properties.get("authorities", []),
    }


def write_beta_docs(package_dir: Path, manifest: dict[str, object]) -> None:
    package_dir.joinpath("RELEASE-NOTES.md").write_text(
        "\n".join(
            [
                "# MCP Skills Browser Local Beta",
                "",
                f"Build: {manifest['packageName']}",
                f"Version: {manifest['version']}",
                f"Created at: {manifest['createdAt']}",
                "",
                "This package is a local beta artifact for tester distribution.",
                "It is not Developer ID signed, not notarized, and not uploaded by this script.",
                "",
                "Included scope:",
                "- Tauri macOS .app bundle built in debug mode.",
                "- Manifest with source commit, dirty-tree marker, signature status, and bundle digest.",
                "- SHA-256 checksum for the outer tarball next to the package.",
                "",
                "Out of scope:",
                "- Apple signing, notarization, auto-update, external publishing.",
                "- Automatic client configuration writes or MCP tool execution.",
            ]
        )
        + "\n",
        encoding="utf-8",
    )
    package_dir.joinpath("INSTALL.md").write_text(
        "\n".join(
            [
                "# Local Beta Install Notes",
                "",
                "1. Extract the tarball.",
                "2. Open the included `.app` bundle from the extracted directory.",
                "3. macOS may block unsigned apps. Use this only for trusted local beta testers.",
                "4. Roll back by removing the extracted beta directory or app bundle.",
                "",
                "The beta does not run MCP tools, install packages, or write client configs by default.",
            ]
        )
        + "\n",
        encoding="utf-8",
    )


def make_manifest(args: argparse.Namespace, app_copy: Path) -> dict[str, object]:
    package_json = read_json(ROOT / "package.json")
    tauri_config = read_json(ROOT / "src-tauri" / "tauri.conf.json")
    dirty = bool(git_output(["status", "--short"]))
    signature = inspect_signature(app_copy)
    return {
        "schema": "mcp-skills-browser.beta-package.v1",
        "packageName": args.package_name,
        "productName": tauri_config["productName"],
        "version": package_json["version"],
        "identifier": tauri_config["identifier"],
        "stage": "STAGE-07 signing and notarization readiness",
        "requirementBinding": "unbound-post-mvp",
        "channel": args.channel,
        "buildMode": "debug",
        "unsigned": not bool(signature["distributionSigned"]),
        "notarized": False,
        "signature": signature,
        "notarization": {
            "status": "not-notarized",
            "stapledTicket": False,
        },
        "createdAt": args.created_at,
        "source": {
            "commit": git_output(["rev-parse", "HEAD"]),
            "shortCommit": git_output(["rev-parse", "--short", "HEAD"]),
            "dirty": dirty,
        },
        "verification": [
            "pnpm release:smoke",
            "pnpm tauri build --debug --ci --no-sign --bundles app",
        ],
        "artifacts": [
            {
                "path": app_copy.name,
                "kind": "macos-app-bundle",
                "digest": directory_digest(app_copy),
            }
        ],
    }


def create_tarball(package_dir: Path, tarball: Path) -> None:
    with tarfile.open(tarball, "w:gz") as archive:
        archive.add(package_dir, arcname=package_dir.name, recursive=True)
    tarball.with_suffix(tarball.suffix + ".sha256").write_text(
        f"{sha256_file(tarball)}  {tarball.name}\n",
        encoding="utf-8",
    )


def parse_args() -> argparse.Namespace:
    timestamp = datetime.now(UTC).strftime("%Y%m%dT%H%M%SZ")
    parser = argparse.ArgumentParser(
        description="Build and package an unsigned local beta distribution."
    )
    parser.add_argument("--channel", default="local-beta")
    parser.add_argument("--timestamp", default=timestamp)
    parser.add_argument("--skip-smoke", action="store_true")
    args = parser.parse_args()
    package_json = read_json(ROOT / "package.json")
    args.created_at = datetime.now(UTC).isoformat(timespec="seconds")
    args.package_name = (
        f"mcp-skills-browser-{package_json['version']}-{args.channel}-{args.timestamp}"
    )
    return args


def main() -> int:
    args = parse_args()
    DIST_ROOT.mkdir(parents=True, exist_ok=True)

    if not args.skip_smoke:
        run_step("Release-candidate smoke", ["pnpm", "release:smoke"])

    bundle_override = json.dumps({"bundle": {"active": True}})
    run_step(
        "Unsigned beta app bundle",
        [
            "pnpm",
            "tauri",
            "build",
            "--debug",
            "--ci",
            "--no-sign",
            "--bundles",
            "app",
            "--config",
            bundle_override,
        ],
    )

    tauri_config = read_json(ROOT / "src-tauri" / "tauri.conf.json")
    app_bundle = locate_app_bundle(str(tauri_config["productName"]))
    package_dir = DIST_ROOT / args.package_name
    tarball = DIST_ROOT / f"{args.package_name}.tar.gz"
    if package_dir.exists() or tarball.exists():
        raise SystemExit(f"package already exists: {args.package_name}")

    app_copy = package_dir / app_bundle.name
    shutil.copytree(app_bundle, app_copy, symlinks=True)
    manifest = make_manifest(args, app_copy)
    write_beta_docs(package_dir, manifest)
    package_dir.joinpath("manifest.json").write_text(
        json.dumps(manifest, indent=2, sort_keys=True) + "\n",
        encoding="utf-8",
    )
    create_tarball(package_dir, tarball)

    print("\nBeta package created:", flush=True)
    print(f"- {tarball.relative_to(ROOT)}", flush=True)
    print(f"- {tarball.relative_to(ROOT)}.sha256", flush=True)
    print(f"- {package_dir.relative_to(ROOT)}/manifest.json", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
