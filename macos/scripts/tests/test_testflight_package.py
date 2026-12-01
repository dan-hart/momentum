# SPDX-License-Identifier: GPL-3.0-or-later
import pathlib
import subprocess
import sys
import tempfile
import unittest

CHECKER = pathlib.Path(__file__).resolve().parents[1] / "check-testflight-package.py"


class TestFlightPackageTests(unittest.TestCase):
    def check_package(self, *, profile_mode=0o644, signature_mode=0o644, directory_mode=0o755, include_app=True):
        with tempfile.TemporaryDirectory() as directory:
            work = pathlib.Path(directory)
            payload = work / "payload"
            payload.mkdir()
            if include_app:
                contents = payload / "Applications" / "Momentum.app" / "Contents"
                signature = contents / "_CodeSignature"
                signature.mkdir(parents=True)
                paths = (
                    (contents / "embedded.provisionprofile", profile_mode),
                    (signature / "CodeResources", signature_mode),
                )
                for path, mode in paths:
                    path.write_text("fixture")
                    path.chmod(mode)
                signature.chmod(directory_mode)
            else:
                (payload / "readme").write_text("fixture")
            package = work / "fixture.pkg"
            subprocess.run(
                ["/usr/bin/pkgbuild", "--root", payload, "--identifier", "example.momentum.check",
                 "--version", "1", package], capture_output=True, text=True, check=True)
            return subprocess.run([sys.executable, CHECKER, package], capture_output=True, text=True)

    def test_accepts_readable_installer_payload(self):
        result = self.check_package()
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_reports_both_owner_only_files_from_the_apple_rejection(self):
        result = self.check_package(profile_mode=0o600, signature_mode=0o600)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("0600 Contents/embedded.provisionprofile", result.stderr)
        self.assertIn("0600 Contents/_CodeSignature/CodeResources", result.stderr)

    def test_rejects_directory_without_public_traverse_permission(self):
        result = self.check_package(directory_mode=0o744)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("0744 Contents/_CodeSignature", result.stderr)

    def test_rejects_package_without_the_app(self):
        result = self.check_package(include_app=False)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Expected one Momentum.app in the installer payload", result.stderr)


if __name__ == "__main__":
    unittest.main()
