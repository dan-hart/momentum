#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Check the permissions in the exported installer that will be uploaded."""
import os
import pathlib
import stat
import subprocess
import sys
import tempfile


def check_permissions(app):
    def fail_walk(error):
        raise error

    restricted = []
    for directory, _, files in os.walk(app, onerror=fail_walk):
        base = pathlib.Path(directory)
        for path in (base, *(base / name for name in files)):
            mode = path.lstat().st_mode
            if stat.S_ISLNK(mode):
                # The target's permissions matter. Symlink mode bits do not.
                continue
            required = 0o005 if stat.S_ISDIR(mode) else 0o004
            if mode & required != required:
                restricted.append((path.relative_to(app), stat.S_IMODE(mode)))
    return sorted(restricted)


def main(package):
    with tempfile.TemporaryDirectory(prefix="momentum-testflight-package-") as directory:
        unpacked = pathlib.Path(directory) / "expanded"
        subprocess.run(["/usr/sbin/pkgutil", "--expand-full", package, unpacked], check=True)
        apps = [
            path for path in unpacked.rglob("Momentum.app")
            if "Payload" in path.relative_to(unpacked).parts and path.is_dir() and not path.is_symlink()
        ]
        if len(apps) != 1:
            raise SystemExit(f"Expected one Momentum.app in the installer payload, found {len(apps)}")

        restricted = check_permissions(apps[0])
        if restricted:
            details = "\n".join(f"  {mode:04o} {path}" for path, mode in restricted)
            raise SystemExit(
                "Mac TestFlight installer contains files or directories inaccessible to regular users. "
                "Rebuild and export with umask 022.\n" + details)
    print("Verified Mac TestFlight installer payload permissions")


if __name__ == "__main__":
    main(*sys.argv[1:])
