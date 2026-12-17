# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Dan Hart
"""Validate Momentum's requirement map, or run its exact core regressions."""
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
RULES = "BUSINESS_RULES.md"
CONTROLS = {".github/workflows/ci.yml", ".github/CODEOWNERS", "build-aux/tests/test_drift.py"}
LINK = re.compile(r"\[([^]]+)\]\(([^)]+)\)")


NATIVE_TESTS = {
    "MVP-013": ("crates/app/", r"#\[test\]\s+fn"),
    "MVP-014": ("macos/", r"@Test\s+func"),
    "MVP-015": ("ios/", r"func(?=\s+test)"),
    "MVP-026": (("ios/", "macos/Packages/MomentumKit/"), r"func(?=\s+test)"),
    "MVP-027": ("macos/", r"@Test\s+func"),
    "MVP-028": ("ios/", r"func(?=\s+test)"),
    "MVP-029": ("macos/", r"@Test\s+func"),
    "MVP-016": ("android/", r"@Test\s+fun"),
}


def read_map(document):
    features = set(re.findall(r"^\| (F-\d+) \|", (ROOT / "docs/FEATURES.md").read_text(), re.M))
    seen, paths, suites = set(), set(), {}
    for line in document.splitlines():
        if not line.startswith("| MVP-"):
            continue
        rule, refs, behavior, sources, tests = map(str.strip, line.strip("|").split("|"))
        if not re.fullmatch(r"MVP-\d{3}", rule) or rule in seen or not behavior:
            raise ValueError(f"Missing behavior, invalid or duplicate ID: {rule}")
        seen.add(rule)
        if not set(refs.split(", ")) <= features:
            raise ValueError(f"{rule}: unknown feature in {refs}")
        prefix, signature = NATIVE_TESTS.get(rule, ("crates/", r"fn"))
        for cell in (sources, tests):
            links = LINK.findall(cell)
            if not links or LINK.sub("", cell).strip(", "):
                raise ValueError(f"{rule}: expected local links in {cell!r}")
            for label, path in links:
                if not path.startswith(prefix) or ".." in Path(path).parts or not (ROOT / path).is_file():
                    raise ValueError(f"{rule}: missing {path}")
                paths.add(path)
        for label, path in LINK.findall(tests):
            name = label.strip("`")
            if rule not in NATIVE_TESTS:
                file = Path(path)
                if file.parent == Path("crates/momentum-core/src"):
                    if not name.startswith(file.stem + "::"):
                        raise ValueError(f"{rule}: wrong Rust module for {name}")
                    target = ("-p", "momentum-core", "--lib")
                elif file.parent in (Path("crates/momentum-core/tests"), Path("crates/mo/tests")):
                    target = ("-p", file.parts[1], "--test", file.stem)
                else:
                    raise ValueError(f"{rule}: unknown Rust test target {path}")
                suites.setdefault(target, set()).add(name)
            function = re.escape(name.split("::")[-1])
            if not re.search(rf"^\s*{signature}\s+{function}\s*\(", (ROOT / path).read_text(), re.M):
                raise ValueError(f"{rule}: missing test {name} in {path}")
    # Retiring a baseline requirement requires an explicit change to this guard.
    missing = {f"MVP-{i:03}" for i in range(1, 29)} - seen
    if missing:
        raise ValueError(f"Missing requirements: {sorted(missing)}")
    return paths, suites


def check_bindings(paths, status):
    bindings = {entry["doc"]: set(entry["files"]) for entry in status}
    for doc, required in ((RULES, paths), ("docs/drift.md", CONTROLS)):
        missing = required - bindings.get(doc, set())
        if missing:
            raise ValueError(f"{doc}: missing Drift bindings for {sorted(missing)}")


def check_passes(names, output):
    passed = set(re.findall(r"^test (\S+) \.\.\. ok$", output, re.M))
    if names - passed:
        raise ValueError(f"Required tests did not pass: {sorted(names - passed)}")


class DriftTests(unittest.TestCase):
    def test_map_and_bindings(self):
        paths, _ = read_map((ROOT / RULES).read_text())
        status = subprocess.check_output(["drift", "status", "--format", "json"], cwd=ROOT)
        check_bindings(paths, json.loads(status))

    def test_required_suites(self):
        _, suites = read_map((ROOT / RULES).read_text())
        for target in (("momentum-core", "--lib"), ("mo", "--test", "cli"),
                       ("momentum-core", "--test", "inbox_cleanup"),
                       ("momentum-core", "--test", "task_links")):
            self.assertIn(("-p", *target), suites)

    def test_removed_rule_and_test(self):
        document = (ROOT / RULES).read_text()
        with self.assertRaisesRegex(ValueError, "Missing requirements"):
            read_map(document.replace("| MVP-001 |", "| removed |"))
        with self.assertRaisesRegex(ValueError, "missing test"):
            read_map(document.replace("[`mutation_tests::", "[`mutation_tests::removed_", 1))

    def test_missing_binding(self):
        with self.assertRaisesRegex(ValueError, "missing Drift bindings"):
            check_bindings({"engine.rs", "tests.rs"}, [{"doc": RULES, "files": ["engine.rs"]}])

    def test_ignored_or_filtered_test_is_not_a_pass(self):
        with self.assertRaisesRegex(ValueError, "Required tests"):
            check_passes({"a", "b", "c"}, "test a ... ok\ntest b ... ignored\n")

    def test_stale_check_preserves_lock(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "rules.md").write_text("# Undo\n")
            source = root / "engine.rs"
            source.write_text("fn undo() -> bool { true }\n")
            subprocess.run(["drift", "link", "rules.md", "engine.rs"], cwd=root, check=True)
            lock = (root / "drift.lock").read_bytes()
            subprocess.run(["drift", "check"], cwd=root, check=True)
            source.write_text("fn undo() -> bool { false }\n")
            result = subprocess.run(["drift", "check", "--format", "json"], cwd=root,
                                    capture_output=True)
            self.assertEqual(result.returncode, 1, result.stderr)
            self.assertEqual(json.loads(result.stdout)["summary"]["docs_stale"], 1)
            self.assertEqual((root / "drift.lock").read_bytes(), lock)


if __name__ == "__main__":
    if sys.argv[1:] == ["--core"]:
        _, suites = read_map((ROOT / RULES).read_text())
        for target, names in suites.items():
            result = subprocess.run(
                ["cargo", "test", "--locked", *target, "--", "--exact",
                 "--format", "pretty", "--color", "never", *sorted(names)],
                cwd=ROOT, stdout=subprocess.PIPE, text=True,
            )
            print(result.stdout)
            result.check_returncode()
            check_passes(names, result.stdout)
    else:
        unittest.main()
