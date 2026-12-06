# Record the public sync release, the macOS TestFlight 504 signing recovery, and the remaining live sync validation.

- DCP run ID — a0189ffe18a44ef39fbfad01fa3a1e3d
- Started — 2026-12-06T17:43:08-06:00
- Source — codex
- Repository — momentum
- Invocation directory — .
- Branch at invocation — task/0.5.0
- Scope — Document verified Momentum 0.5.0 sync publication and macOS TestFlight 504 signing recovery on task/0.5.0

## What changed

Record the public sync release, the macOS TestFlight 504 signing recovery, and the remaining live sync validation.

- "docs/FEATURES.md"
- "docs/PROGRESS.md"
- "docs/RELEASING.md"

## Why

The public release and internal beta now have verified distribution evidence. The Mac export runbook needed the team-key signing fallback proven by the successful upload.

## Before and after

- Git baseline — 9f3cd3db5d67c1739109f4f9118777a7b97a21c5
- The baseline is the commit at DCP invocation. The private ledger preserves the first observed working state.
- The containing commit supplies the exact resulting tree and diff.

```text
 docs/FEATURES.md  |  2 +-
 docs/PROGRESS.md  | 22 ++++++++++++++++++++++
 docs/RELEASING.md |  7 ++++++-
 3 files changed, 29 insertions(+), 2 deletions(-)
```

## Verification

- GitHub release v0.5.0 is published, the tagged commit is 331a1f5, and release workflow 47698075432 passed, including Homebrew, hosted signed Flatpak, and the macOS update feed.
- App Store Connect readback: iOS 0.5.0 (503) and macOS 0.5.0 (504) are IN_BETA_TESTING. The exact Mac build is VALID and has Internal Testers access.
- The universal Mac archive, installer signature, and package payload permission checks passed. Beta install/launch and physical-device sync latency remain unverified.
- git diff --check and the feature-to-progress anchor check passed.

## Knowledge base

docs/RELEASING.md records the Xcode export flags for cloud-managed signing. docs/FEATURES.md and docs/PROGRESS.md record the exact build and verification scope.
