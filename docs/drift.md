# Reviewing Momentum base requirements

[BUSINESS_RULES.md](../BUSINESS_RULES.md) maps each stable MVP ID to a feature,
observable behavior, implementation and named regression tests. Start with the
[feature ledger](FEATURES.md) for platform status. Unlisted features still apply.

## Local checks

Use [Fiberplane Drift](https://github.com/fiberplane/drift) v0.10.1, the version
pinned in [CI](../.github/workflows/ci.yml). On macOS check `drift --version`
after `brew install fiberplane/tap/drift`. Use the pinned version to write signatures.
The Rust and CLI runner needs the usual [Rust test setup](TESTING.md) and local sockets.

```sh
python3 build-aux/tests/test_drift.py --core
python3 build-aux/tests/test_drift.py
drift check
drift refs crates/momentum-core/src/engine.rs
```

The first command runs exact names in the core library, core integration and mo CLI suites and requires a pass for each.
The [map checks](../build-aux/tests/test_drift.py) verify IDs, links, test
declarations and bindings. Drift checks whole files, including formatting changes.
A clean lock alone cannot detect a hidden button or prove a rule still holds.
Run affected native suites and exercise task entry with isolated data on the
changed platforms. Record accessibility, offline and device gaps in the ledgers.

## After integrating upstream changes

Run `drift check` in the merged worktree before updating signatures. For MVP-012,
check both paths for desktop edits. A standalone CLI write must survive a later
Nextcloud exchange even when the file watcher missed it. A write through the
running app must upload once. The mapped tests use local sockets and an isolated
WebDAV fixture. Run them with `python3 build-aux/tests/test_drift.py --core`.

## Human review

1. When Drift flags a file, find every row referencing its path. Review the diff,
   test assertions and affected entry points. Restore unintended regressions.
   For an intentional change, update the requirement, tests and feature evidence.
2. Add new shared rules as table rows with the next unused MVP ID, existing F IDs,
   relative implementation links and linked, backticked Rust test names including
   the module for library tests. Integration tests use the name within their test binary. For a new native rule also register the platform and test syntax in
   `NATIVE_TESTS`. Bind each new file individually, for example
   `drift link BUSINESS_RULES.md crates/momentum-core/src/engine.rs`.
3. Review **all** stale files for a document before refreshing its signatures with
   `drift link BUSINESS_RULES.md --doc-is-still-accurate`. For changes to the
   checker, CI or review controls use `docs/drift.md` as the document instead.
   Inspect the lock diff and rerun the checks. Never refresh automatically.
4. In the PR, identify affected IDs, intended behavior and test results. Changes
   to requirements, signatures or checks need an explicit human maintainer
   decision on the latest diff. After requested changes, seek fresh approval.

[CODEOWNERS](../.github/CODEOWNERS) names the repository owner. To enforce this
at merge time, configure required code owner review, dismissal of stale approvals,
and required checks **Requirements and Drift** and **Core tests (no GTK)**.
Owner-authored PRs need another eligible reviewer. These settings are external
to the checkout. CI also checks the ref supplied by the release workflow.
