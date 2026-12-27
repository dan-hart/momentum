#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Regenerate Apple acknowledgments from the locked native core dependency graph."""
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "android/scripts"))
from package_notices import rust_dependencies, source_notices

OUTPUT = ROOT / "macos/Packages/MomentumKit/Sources/MomentumKit/Resources/Rust-Notices.txt"


def render():
    packages = {}
    for target in ("aarch64-apple-ios", "aarch64-apple-darwin", "x86_64-apple-darwin"):
        metadata = subprocess.check_output([
            "cargo", "metadata", "--locked", "--filter-platform", target, "--format-version", "1"
        ], cwd=ROOT)
        for package in rust_dependencies(json.loads(metadata)):
            if package["source"]:
                packages[package["id"]] = package

    lines = [
        "Momentum • Rust dependencies for iOS and macOS, including build tools",
        "The exact crate source archives below match Cargo.lock.",
        "UniFFI is available under the Mozilla Public License 2.0.",
        "https://www.mozilla.org/MPL/2.0/",
        "LibreSync • https://github.com/dan-hart/LibreSync/tree/v0.6.0",
        "Momentum includes the LibreSync build changes in build-aux/libresync.",
        "",
    ]
    notices = {}
    for key in sorted(packages):
        package = packages[key]
        name, version = package["name"], package["version"]
        label = f"{name} {version}"
        if "crates.io" not in package["source"]:
            raise ValueError(f"Supply a source URL for {label}")
        lines.extend([f"{label} • {package['license'] or package['license_file']}",
                      f"https://static.crates.io/crates/{name}/{name}-{version}.crate"])
        for path, data in source_notices(package):
            content = data.decode("utf-8-sig").strip()
            notices.setdefault(content, []).append(f"{label} / {path}")
    for content, sources in notices.items():
        lines.extend(["", "=" * 72, *sorted(sources), "", content])
    return "\n".join(line.rstrip().expandtabs() for line in "\n".join(lines).splitlines()) + "\n"


if __name__ == "__main__":
    OUTPUT.write_text(render(), encoding="utf-8")
