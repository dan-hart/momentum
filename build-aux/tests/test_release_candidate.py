# SPDX-License-Identifier: GPL-3.0-or-later
"""Candidate identities never alias a stable release or its install channels."""
import importlib.util
import json
import unittest
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("release", ROOT / "build-aux/release.py")
release = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(release)


class CandidateTests(unittest.TestCase):
    def test_same_marketing_version_candidate_has_unique_build_tag(self):
        stable = release.release_identity("1.0.0")
        self.assertEqual(stable["tag"], "v1.0.0")
        self.assertEqual(stable["build"], 10002)
        candidate = release.release_identity("1.0.0", {"version": "1.0.0", "build": 10003, "android_version_code": 1000001})
        self.assertEqual(candidate["version"], "1.0.0")
        self.assertEqual(candidate["tag"], "candidate-1.0.0-build10003")
        self.assertNotEqual(candidate["tag"], stable["tag"])
        self.assertTrue(candidate["candidate"])
        self.assertEqual(candidate["android_version_code"], 1000001)

    def test_rejects_old_builds_bad_codes_and_mismatched_marketing_version(self):
        for candidate in [
            {"version": "1.0.0", "build": 10002, "android_version_code": 1000001},
            {"version": "1.0.0", "build": 10003, "android_version_code": 1000000},
            {"version": "1.0.0", "build": 10003, "android_version_code": 2100000001},
            {"version": "1.0.0", "build": True, "android_version_code": 1000001},
            {"version": "2.0.0", "build": 20001, "android_version_code": 2000001},
            {"version": "1.0.0", "build": 10003, "android_version_code": 1000001, "extra": 1},
        ]:
            with self.subTest(candidate=candidate), self.assertRaises(ValueError):
                release.release_identity("1.0.0", candidate)

    def test_candidate_workflow_does_not_publish_stable_channels(self):
        path = ROOT / ".github/workflows/candidate.yml"
        workflow = path.read_text()
        self.assertIn('tags: ["candidate-*"]', workflow)
        self.assertIn("--verify-tag --prerelease --latest=false", workflow)
        self.assertIn("candidate-assets --assets dist", workflow)
        stable = (ROOT / ".github/workflows/release.yml").read_text()
        self.assertIn("Use the candidate workflow for build-qualified tags.", stable)
        testflight = (ROOT / ".github/workflows/macos-testflight.yml").read_text()
        self.assertIn(".candidate == false", testflight)
        for forbidden in ('tags: ["v*"]', "SPARKLE_PRIVATE_KEY", "pages: write",
                          "release-channels.py publish", "gh release upload",
                          "--clobber", "HOMEBREW_TAP_SSH_KEY", "appcast.xml"):
            self.assertNotIn(forbidden, workflow)

    def test_validate_candidate_artifact_names_and_provenance(self):
        identity = release.release_identity("1.0.0", {"version": "1.0.0", "build": 10003, "android_version_code": 1000001})
        tag = identity["tag"]
        pre = f"Momentum-{tag}-android"
        with tempfile.TemporaryDirectory() as directory:
            assets = Path(directory)
            android = {f"{pre}{suffix}" for suffix in ("-unsigned.apk", "-unsigned.aab", "-source.tar.gz", "-notices.txt", "-mapping.txt", "-distribution.txt")}
            for name in android | {
                f"Momentum-{tag}-macos.zip", f"mo-{tag}-macos-universal.tar.gz",
                *(f"mo-{tag}-linux-{arch}.tar.gz" for arch in ("x86_64", "aarch64")),
                *(f"momentum-{tag}-{arch}.flatpak" for arch in ("x86_64", "aarch64")),
            }:
                (assets / name).write_bytes(b"fixture")
            provenance = dict(version="1.0.0", release_tag=tag, version_code=1000001,
                              artifacts={name: release.sha256_of(assets / name) for name in android})
            prov = assets / f"{pre}-provenance.json"
            prov.write_text(json.dumps(provenance))
            release.validate_candidate_assets(assets, identity)
            (assets / "Momentum-v1.0.0-macos.zip").write_bytes(b"stale")
            with self.assertRaises(ValueError):
                release.validate_candidate_assets(assets, identity)
            (assets / "Momentum-v1.0.0-macos.zip").unlink()
            provenance["version_code"] = 1000000
            prov.write_text(json.dumps(provenance))
            with self.assertRaises(ValueError):
                release.validate_candidate_assets(assets, identity)


if __name__ == "__main__":
    unittest.main()
