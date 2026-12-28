# Momentum progress and handoff

## 2026-12-28 v1.0.0 build 10004 candidate validation

Candidate build 10003 (`cf42a6f`) remains immutable: Apple internal TestFlight
build 10003 was valid on both platforms; the candidate GitHub publication gate
did not pass its Ubuntu ARM64 parallel Flatpak test matrix. The portable
settings bootstrap also failed on attempt 1, while the attempt 2 failures
included the snapshot lock callback probe and offline fixture wait.

The next candidate retains marketing version 1.0.0, Apple build 10004 and
Android versionCode 1000002. It strengthens the real loopback tests rather than
relaxing deadlines or muting real errors. Reproduce the previous false lock
probe under controlled contention and require actual reentrant status read;
explicitly isolate parallel listener ports and pin their authenticated routes;
coordinate the offline transition with cycle idleness; wait for receiver data
and writer's acknowledged last-success timestamp; and await the exact settings
transport ticket. A new deliberate recycled-port regression verifies identity
mismatch is still an actionable error. No production sync behavior changed.
Linux ARM64 and the Flatpak-specific hosted suite must pass before the
all-platform candidate prerelease can publish. The original stable tag/channel
and existing TestFlight builds are not changed, and no App Review is triggered.

## 2026-12-28 LibreSync waiting for linked peers (B-227)

Local patch on the exact v1.0.0 source (`ad75c31`) and pinned LibreSync
v0.6.0 SDK. The direct transport preserves typed hard failure evidence across
route attempts and the core differentiates waiting, remotely confirmed
exchange, and genuine failure. All four native status consumers now handle
waiting without an error; iOS connection tests distinguish waiting from
success. No storage formats, pairing, live user data or installed apps changed.

- Three isolated real-loopback core tests passed: all peers offline with a
  durable edit and recovery, successful exchange despite another offline
  linked peer, and a changed certificate remains an error.
- Regenerated Apple bindings; scoped macOS SyncMethodTests (3) and
  MomentumMobile NearbyLifecycleTests (12) passed.
- Final sequential core P2P suite: 30 passed, 3 ignored. The initial run
  had 29 passed and one transient settings-only identity-reopen ENOENT;
  that existing test passed three isolated repeats, the untouched tag
  suite passed 27 with 3 ignored, and the patched full rerun passed.
- Full unsigned arm64 macOS Debug app build passed. GTK Rust/test
  compilation on macOS passed with Homebrew gettext. Android Kotlin and
  resource compilation passed against regenerated Kotlin bindings; no
  Android target Rust libraries/APK were built. Native Linux/iOS/Android
  running-app and physical acceptance remain unverified. No app installed.
- Requirement-map checks 6 passed; Drift reports one stale BUSINESS_RULES
  document with three baseline signatures from the v1.0.0 release;
  no signature refresh was requested or performed.

## 2026-12-27 v1.0.0 LibreSync release candidate

Dirty task/1.0.0 over cdfe38b. F-026, F-077, B-225 and B-226 add the
last confirmed peer IP, tunnel selection and iOS path retries, faster
visible GTK reconciliation and circular Apple sync symbols. F-083 and
F-059 use build 10002. B-223 adds generated Rust attributions.

- The non-GTK Rust all-features and all-targets run passed 546 tests with
  17 ignored before adding the separate opt-in tunnel fixture. All 57
  mapped checks and six map tests passed. Reviewed MVP-010, 011, 013, 014,
  018 and 019. Refreshed four Drift signatures with maintainer approval.
- Two isolated listeners on one Mac used the local tunnel IP after pairing
  and recovered on loopback when the tunnel port became unavailable.
  This tests the selected IP and fallback, without crossing a carrier network.
- Headless Linux checked GTK pairing, edits, IPs and quick add. Both Apple
  Debug targets compiled. The isolated simulator passed Bonjour filtering
  and linked rows at large text sizes. MomentumKit passed 301 tests and
  MomentumMobile 181, using explicit loopback return routing for the latter.
  Android Debug and 123 unit tests passed.
- Test the installed apps with both preferences enabled and no manual
  override. Verify the first LAN exchange, switch the iPhone to cellular,
  then compare each Last sync IP with the peer’s VPN address. Verify
  a visible Linux window catches missed changes after network loss.
  Physical handoff, native accessibility and installed recovery remain open.


## 2026-12-26 LibreSync internal TestFlight (F-026 / F-059 / F-083)

iOS and universal macOS 1.0.0 (10001) reached Internal Testers. App Store
Connect returned VALID, INTERNAL_ONLY and IN_BETA_TESTING on both platforms.
Verified group access and exact en-US notes. Both deliveries completed without
Apple validation errors or warnings. No public submission.

Archived an isolated copy matching 1,074 files in the dirty task/1.0.0
worktree over cdfe38b before this entry. Used a build-number override only.
Verified signed iOS app and Share extension groups and profiles, both Mac
architectures and sandbox entitlements, installer permissions and signatures.
B-223 remains open for public distribution. Test both devices with Tailscale
enabled and iPhone Wi-Fi off after an initial LAN exchange.

## 2026-12-26 LibreSync catch-up, routing and backups

Dirty `task/1.0.0` on `cdfe38b` with inherited release and Bonjour changes.
F-026 / F-077 / B-224 use immediate startup and desktop activation requests,
local aliases, per-peer address priority and a device-wide opt-in. A paired
capability carries an optional overlay address. The desktop F-029 extension
retains 30 verified daily task exports. See [LibreSync](P2P.md).

- Automated checks on the Mac covered a passive peer across cold start and
  activation, option persistence, route order, paired hint withdrawal,
  daily rotation, restore and erase. Rust all-features/all-targets excluding
  GTK passed 544 tests with 17 ignored. The 57 mapped Rust and CLI checks and
  six map tests passed. Drift flags four implementation bindings in
  [BUSINESS_RULES.md](../BUSINESS_RULES.md) for human review. No signatures
  were refreshed. Review MVP-010/011/013/014/018/019 with [the guide](drift.md).
- Both Apple Debug apps built. MomentumKit passed 301 tests and MomentumMobile
  passed 181 with socket tests enabled. The isolated iOS simulator passed the
  two Bonjour and device-list rendering tests at phone and tablet widths,
  including the largest Dynamic Type size. Android Debug built and 123 JVM
  tests passed.
- Linux headless Broadway in the existing test guest passed the GTK window
  pairing, rename, IP edit and task delivery regression plus four Rust checks
  for startup, activation, routing, hint withdrawal and backup rotation.
  The guest root disk was full. Used a disposable tmpfs build instead.
  The two iOS render/discovery checks preceded the final unlinked-listener
  adjustment, which retained publication without requesting an empty sync.
- Next, test two physical devices with the preference enabled, interrupt LAN,
  then disconnect the VPN and verify fallback and opt-out. Confirm edit controls
  with assistive technology and verify installed desktop backup paths. No
  physical network, installed profile, or release claim.

## 2026-12-22 macOS TestFlight (F-083)

Apple reports native macOS 1.0.0 (10000) as `VALID`, `INTERNAL_ONLY`
and `IN_BETA_TESTING`. Confirmed Internal Testers access and read back
the en-US What to Test notes. The upload completed without Apple
validation warnings or errors. No iOS upload or App Store submission.

The isolated build matched all 1,071 tracked files in staged tree
`4e2e4a779c9703514aa38f61feae4485cf08c8e6` on `task/1.0.0` over
`cdfe38b`, with LibreSync 0.6.0 at `839c98c`. Version, Drift, 55 mapped
core and CLI tests, 301 MomentumKit tests and five TestFlight project
and package tests passed. Xcode 27.2 exported the universal installer
using cloud signing. Verified both architectures, signatures, sandbox
permissions, matching debug symbols, channel and payload (B-195/B-196).

The local check used Security.framework for both architectures. The
hosted script's XML entitlement check returned no XML for this archive.
Recheck that step before relying on hosted signing. Installation, launch
and backup restore through Mac TestFlight (B-193) remain untested.
The Mac package also has the [B-223 notice gap](BUGS.md#b-223-ios-dependency-notices).
Check privacy manifest coverage and the empty Apple Events usage string
before public distribution.

## 2026-12-21 V1 integration on task/1.0.0

The local branch starts at `cdfe38b`, the shared 0.5.1 sync tip on both
remotes. It contains the releases `v0.5.0` (`331a1f5`) and `v0.5.1`
(`2e76ed1`), then Voice Quick Add direct save and the LibreSync pairing
and return-route fixes. This integration originally identified as 0.5.1.
The subsequent 1.0.0 packaging step is recorded above.

- Reconciled the three Apple commits through `2bc2ff3` (F-031a/b, build 514)
  with the uncommitted Bonjour files used in build 515 (F-026/F-077, B-222).
  Both localized catalogs retain every string. Both target declarations for
  the Shortcuts helper and the Bonjour service declaration are present.
- Included the [AlwaysOn server](../sync/libresync/README.md) for F-091.
  The synchronized source matches all 26 changes in the local LibreSync
  `task/alwayson-fast` checkout at `f192dfa`. The independent server workspace
  retains pinned dependency versions and checksums for the core and daemon.
  [Measurements](../sync/libresync/contrib/momentum/BENCHMARKS.md) are from
  the earlier isolated server runs. No live profiles or deployments changed.
- The app still uses the direct 0.6 transport. The new consumer test replays
  the shared synthetic fixture twice, ignores the tombstone and compares
  the resulting task with the bootstrap snapshot. The managed server
  requires pairing v2. The next app work is opt-in enrollment, peer review,
  durable application acknowledgments and recovery across provider changes.
  Preserve existing journals, tasks and connections. No migration here.

Local evidence on the combined worktree based on `cdfe38b` includes both
non-GTK Rust runs (540 passed and 17 ignored per run), 55 mapped Rust/CLI
tests, both formatting checks, the version check and Drift. The separate
server release suite passed 242 tests with five ignored. Server Clippy passed.
The Mac debug app and iOS simulator app built from regenerated bindings.
MomentumKit passed 301 tests and MomentumMobile passed 181 host tests.
All four focused iOS 26.5 simulator tests passed on an isolated iPhone 17.
They cover Bonjour filtering, largest-text pairing layout, Shortcuts
confirmation and shared-link capture with categorization or fallback.
Linux and Android runtime checks, physical Apple devices, live networking
and hosted release validation remain outside this local integration check.

## 2026-12-20 Internal TestFlight 0.5.1 (515)

F-026/F-077 and B-222. Build 515 uses `cdfe38b` plus local iOS Bonjour
changes. The previous 514 build included separate work on Shortcuts and task
capture outside this branch. No changes to task files or the sync protocol.
The build number is an archive override. The public release tag stays unchanged.

Apple reported both 0.5.1 (515) builds VALID, INTERNAL_ONLY and IN_BETA_TESTING.
Verified Internal Testers access and en-US What to Test notes on each build.
The iOS app and share extension passed signature, version and App Group checks.
The universal Mac installer passed the TestFlight channel, sandbox, network and
payload checks. English and German local network purpose strings were present
in the exported IPA.

The iOS 26.5 simulator with the release core passed Bonjour candidate filtering,
largest-text layout and a two-peer exchange with Keychain identity reuse across
restart. An initial unsigned test host could not start the peers. The project's
ad hoc simulator signing resolved it. No production stores were opened.

On physical devices, allow Local Network, open Nearby Devices on both, choose
a peer and enter the code shown on the other screen. Add a disposable task
on iPhone and complete it on Mac. Check the reverse update, then reopen both
apps. Pair only stores whose tasks should merge. Use the IP option for routed
networks. Real iPhone/Mac discovery and the live tailnet remain unverified.

## 2026-12-19 LibreSync 0.5.1

Tested in the isolated `task/0.5.1-libresync` worktree based on `559c2d7`
for `task/0.5.1`. The existing release tag stays unchanged. F-026/F-028/F-077, B-220/B-221 and
MVP-011/012. [Pairing guide](P2P.md) and [timings](SYNC-PERFORMANCE.md#2026-12-19-libresync-edit-to-peer-visibility).
No migration or provider change. Tests used disposable stores, keys, accounts
and simulator data. No release, Devel or production sync stores were used.

- Shared Rust all-features/all-targets excluding GTK passed 539 tests, 17
  ignored. Includes CLI, generated FFI consumers, receipt persistence,
  provider exclusion and the original pair after adding a third peer.
- Linux ARM64 in a headless VM passed LAN discovery and direct IP pairing on
  separate network namespaces. Each run exercised two processes, four
  alternating automatic task deliveries and a durable reopen. The second
  network used overlay-range IP addresses without a Tailscale service.
  The Xvfb workspace run included 148 passing GTK tests and one ignored.
  Two GTK windows exercised the manual dialog, disabled invalid input,
  linked with a spaced six-digit code and delivered a new task.
- Mac Swift bridge passed ten repeated two-store rounds of pairing, adding,
  completing, unlinking and stopping after the listener fix. iOS mobile
  lifecycle and two-engine runtime passed 12 tests. A fresh iOS 26.5 simulator
  passed the largest Dynamic Type device list check at widths 320 and 744
  before the shutdown-only change. Both final unsigned Xcode app builds passed.
- Android debug and test APKs and unit tasks passed. Two headless API 26/36
  emulators converged on five tasks after offline operations and reopened
  Android Keystore state. The NAT bridge tests the production adapter with
  explicit forwarding. Discovery and symmetric routing were tested on Linux.
- Against a disposable real Nextcloud server, two release-profile comparisons
  before the shutdown-only change cleared 10× for both median workloads.
  This is a controlled engine measurement. A mock WebDAV server did not
  consistently meet that ratio.
- Drift 0.10.1 review covered the three changed bindings, including unchanged
  local/backup/CLI semantics and Mac quick entry. MVP-011 now maps the direct
  pairing and empty exchange regressions. Maintainer review remains due before
  merge.

Remaining acceptance includes B-001 physical Linux/Mac, a real tailnet,
mobile suspension, native screen reader output and first-time pairing with
a person on each platform. The new UI remains Implemented. Keep the current
protocol until a separate decision on exchanging custom listener ports.

### 2026-12-18 — Shared-link auto-categorization (F-031b)

- Create Task offers an opt-in Apple Foundation Models categorizer for shared links. It passes the page title, hostname, and bounded lists of existing categories, with no HTTP request or URL path/query disclosure to the model. It ignores out-of-range suggestions and rechecks category IDs immediately before saving. A two-second deadline, unavailable model, or refusal leaves the deterministic exact-tag fallback in place.
- Apple clients built; 12 focused category/automation tests passed. Isolated iOS 26.5 and 27.2 simulator runs both preserved Today, URL notes, the exact Swift tag, explicit project choice, and the existing tab. Automatic project selection did not complete: 26.5 reported a model runtime error; 27.2 reached the time limit. Live Shortcuts registration and notification tap were not exercised.

### 2026-12-18 — Apple Shortcuts confirmation (F-031a)

- Added a background **Notify Task Added** action to use after **Create Task**. The original intent and task creation are unchanged; no task text or URL is shown on the lock screen. Shortcuts can use the Boolean result to fall back to its own confirmation.
- Both Apple clients built and exported the intent metadata. The focused iOS simulator test passed for unique, immediate, privacy-preserving notifications that remain separate from reminders. Native delivery, tapping with Momentum closed, and shortcut propagation still require updated, signed apps.

## 2026-12-17 Voice Quick Add saves directly (F-090 / MVP-027–029)

- Continue the 0.5.1 release from the full previous release-branch history.
  Keep the iOS hold fix with the direct-save changes; Apple clients share the
  extraction and save controller.
- Resolve exact per-task tags, existing projects, and supported date and clock
  phrases without a review step. Unknown metadata does not create taxonomy;
  unsupported timing stays as text. The same transaction and Undo cover the
  entire capture. Save and extraction failures keep an in-memory transcript.
- Three controller tests, twelve parser/capture tests (including live local
  English/German grouping and independent task schedules), two Rust batch/Undo
  tests, twelve iPhone simulator integration/view tests, and the six Drift map
  checks passed locally. Physical iPhone speech capture remains a
  separate acceptance check.

## 2026-12-17 iOS Add Task hold (F-090 / B-219)

- In an isolated iPhone 17 Pro / iOS 26.5 simulator, a 1.3-second hold selected
  New Task on `2e76ed1`. On the local patch it reached Voice Quick Add, which
  visibly reported the simulator's speech availability limit, and a separate
  short tap still opened New Task. No real tasks, device settings, or sync
  configuration changed. The three focused iOS view tests and all six rule-map
  checks passed; Drift checked 103 documents with none stale. Live recognition
  and recording remain unverified.

## 2026-12-17 Momentum 0.5.1 candidate

- Cut from `task/0.5.0` after `37a8db9`. [Linux CI](https://github.com/dan-hart/momentum/actions/runs/50013090361)
  passed all four Flatpak jobs. [Mac CI](https://github.com/dan-hart/momentum/actions/runs/50013090421)
  passed on retry after runner capacity delayed the job. The [Android source build](https://github.com/dan-hart/momentum/actions/runs/50010611571)
  passed before the Apple and workflow fixes. The release workflow retests the tag.
- Include the F-090 audio fix and B-214 through B-218. Public desktop builds
  use the version-derived build 501. Internal iOS and macOS archives override
  the build number to 510 to follow 0.5.0 (509). Keep the 0.5.0 tag intact.

## 2026-12-17 Release preflight

- Apple validated iOS and universal macOS 0.5.0 (509) from `c5723c2` and
  reported both in beta testing for Internal Testers. Read back both sets of
  English test notes. The existing public v0.5.0 tag remains at `331a1f5`.
- At `d4d92d6`, two [Linux CI attempts](https://github.com/dan-hart/momentum/actions/runs/50011984405)
  failed updating the preinstalled GNOME SDK with an invalid cross-device link
  before compilation. Use an anonymous volume for the system Flatpak installation
  during CI and bundle creation. The signed publisher uses a user installation.
  Verify the hosted matrix before publishing new binaries.

- Clean CI lacked the optional LibreSync source checkout. Linking the pinned
  upstream license in the Android guide fixed the [Drift job](https://github.com/dan-hart/momentum/actions/runs/50010611492/job/154159058254).
- At `c5723c2`, opt-in nearby tests passed on macOS and the mobile hostless
  suite. The 0.5.0 (509) internal builds use that source. They predate the
  B-218 compatibility change for the hosted Xcode 26.6 toolchain.
- Dirty worktree on that revision, F-090 and B-218. Xcode 27.2 passed the four
  enabled VoiceQuickAddTests including synthetic PCM conversion. The optional
  on-device extraction test was disabled for this focused run. Check hosted
  Swift compilation before tagging. Keep physical audio testing separate.

## 2026-12-17 Base requirements for 0.5.0

- Dirty `task/0.5.0` at `e789094`, including local F-090. The [27 requirements](../BUSINESS_RULES.md)
  cover shared task behavior, four native capture paths, F-078/F-079/F-082,
  F-084–F-090 and the B-214 batch undo regression. Keep the local voice sources
  and test files with this baseline. [Review process](drift.md).
- Local macOS automation passed all 49 mapped Rust and CLI tests, all six map
  checks and all 45 Drift bindings. The wider momentum-core and mo run passed
  346 with six timing benchmarks ignored. Three mapped MomentumKit quick-add
  and routing tests passed. No native interaction or remote CI claim.
- Follow-up on dirty `task/0.5.0` at `0aa7d7f`. Fast-forwarded three commits
  and reconciled the ledgers while retaining F-090 and B-214 alongside B-215,
  B-216 and B-217. Compared the local source edits with the pre-merge copy.
  MVP-012 now checks external edits before sync, retry after a concurrent
  external write and exactly-once uploads for standalone and live CLI writes.
  Reviewed nine stale files and bound the CLI command handler.
- Post-integration macOS automation passed Rust formatting, six map checks,
  46 Drift bindings, all 52 mapped tests and the non-GTK Rust workspace
  (534 passed, 15 ignored). Regenerated Apple bindings. Both hostless Apple
  suites passed with optional skips. The separate six-test CLI and voice run
  passed, including on-device English and German transcript routing.
  The isolated iOS QA simulator passed all four focused tests for opt-out,
  Add presentation and regular/compact recurring previews. Physical microphone,
  VoiceOver, GTK, Android and remote CI were not exercised in this run.

## 2026-12-15 Align recurring preview rows (F-063, B-217)

- Matched each platform's regular task text column in the reusable native row.
  macOS, iOS and Android align the edit link with that column; GTK keeps its
  native trailing edit button. Preview actions and data behavior are unchanged.
- Native iOS geometry tests reproduced the misalignment and undersized edit
  target before the fix, then passed in regular and compact density. Android's
  five Upcoming Preview tests passed on an API 36 emulator. macOS demo Coming
  Up matched the text column with standard and enlarged typography.
- Native GTK measured the same title/subtitle allocation in both densities.
  The full-app regression compiled but was not exercised on Linux. Verified
  on the local patch based on `b08bef4`; nothing was published.

## 2026-12-10 Recoverable local edits before Nextcloud sync (B-215)

- Ordinary Nextcloud sync now reads an externally updated durable profile before
  choosing the idle path or taking its upload snapshot. All native clients use the
  shared engine. The stale-write guard remains in place for edits during exchange;
  the next attempt reloads rather than getting stuck on a stale image.
- TestFlight keeps its command socket disabled. The Mac now watches the task
  directory independently of that setting so both the first save and atomic file
  replacements can refresh visible tasks. After a failed exchange the Mac checks
  for external edits whose notification was skipped.
- A loopback WebDAV regression runs the actual `mo` binary. One direct write and
  one socket-routed write upload once each, and their exact IDs appear once each
  on a fresh peer and on disk. A second regression preserves a mid-exchange edit.
  The Rust workspace suite passed 532 tests on macOS (15 existing skips), and
  all 282 MomentumKit tests passed, including the socket-disabled watcher fixture.
  No TestFlight rollout or live-profile verification was performed.

## 2026-12-08 Voice Quick Add (F-090)

- Local changes on `task/0.5.0` based on `e789094`. iOS and macOS use an opt-in,
  on-device SpeechAnalyzer and Foundation Models capture path. A Rust batch
  validates project and tag IDs, publishes one durable edit, and provides exact
  task-batch Undo. Unknown explicit destinations go to editable review. See
  [Voice Quick Add](VOICE-QUICK-ADD.md) and [B-214](BUGS.md#b-214-undo-after-moving-a-newly-added-task-could-leave-a-stale-project-entry).
- The Rust workspace passed 531 tests with 15 existing skips. MomentumKit passed
  285 tests, including the optional real Apple Foundation Models English and German
  transcript fixtures. MomentumMobile passed 181 tests. The macOS Debug source and
  TestFlight configurations and the iOS Debug Simulator app built with regenerated
  UniFFI bindings. The locally signed source app contains the audio input entitlement
  and microphone usage description. The TestFlight project-generation regression passes. On an
  isolated iOS 26.5 simulator, the signed Voice Quick Add opt-out rendering test
  passed. The signed full view suite ran 129 tests with three skips and four
  failing cases, reproduced in focused runs on clean `e789094`: two in Sync Settings
  and two in task selection. The signed run passed all four Keychain boundary tests.
- Both Apple platforms remain Implemented. Physical microphone startup and
  release timing, native press behavior, offline capture, permissions and VoiceOver
  still require acceptance on an eligible Mac and iPhone. Linux and Android capture
  remain Planned.

## 2026-12-08 CLI daily recurrence (F-089)

- `mo task create --due YYYY-MM-DD --repeat-every-days N` on `task/0.5.0`
  creates a date-only recurring task in one checked save. The first task
  occupies the start date and subsequent dates use the existing shared repeat
  configuration. The feature extends F-008 and F-030 without changing the
  stored or synced format.
- The macOS Rust workspace suite passed 529 tests with 15 existing skips. The
  Linux ARM64 CLI suite passed 61 tests with one existing skip. Both ran
  standalone and live-owner CLI tests in disposable profiles, including the
  linked schedule readback and the first two dates of a 15-day cadence.
- The macOS debug app and iOS Simulator debug app built with regenerated
  UniFFI bindings. Android debug assembly and 123 JVM tests passed. iOS and
  Android reuse the native repeat editor and the existing schedule format.
  These checks did not exercise device-to-device sync or mobile interaction.

## 2026-12-10 Task detail link CI repair (F-088/B-216)

- Traced the Rustfmt, translation-template and Linux GTK failures in
  [run 48624492572](https://github.com/dan-hart/momentum/actions/runs/48624492572).
  The targeted candidate retains the link count, URI order, placement and mapped
  visibility checks. No app behavior, sync logic or release configuration changed.
- Local gates: rustfmt, gettext extraction and catalog checks. The fresh Linux
  Flatpak matrix must confirm the GTK mapping assertion across profiles/architectures.

## 2026-12-06 Task detail links (F-088)

- Local changes in `task/0.5.0` based on `331a1f5`. Linux, macOS, iOS and
  Android show a stack of native buttons above the editable fields for the
  distinct HTTP and HTTPS links in the saved title and notes. The source and
  destination identify each button. A tap hands the URL to the system.
- `cargo test --workspace --exclude momentum --locked` passed 526 tests with
  15 skips, including the shared extraction regressions and CLI coverage.
  `cargo check -p momentum --tests --locked` compiled the GTK editor and its
  regression test on macOS. Native Linux execution remains pending.
- Android debug assembly and JVM tests passed. The API 37 emulator tapped all
  three buttons and verified their URLs with an intercepted system handler at
  150% text size and a 900 × 1800 viewport. The macOS debug and iOS Simulator
  debug app builds passed with regenerated UniFFI bindings. All 281 MomentumKit
  Swift package tests passed.
- Browser launch, screen-reader checks across all clients and large-text
  interaction outside Android remain pending. See [editing tasks](MVP.md#23-editing-tasks).

## 2026-12-06 Momentum 0.5.0 release and TestFlight (F-083)

- Tagged `331a1f5` as `v0.5.0` on `task/0.5.0`. The public release includes
  the signed, notarized universal Mac app, both Linux Flatpak and CLI
  architectures, and unsigned Android APK and bundle. The Mac update feed,
  Homebrew tap, and signed hosted Flatpak refs passed release readback.
  [Public release](https://github.com/dan-hart/momentum/releases/tag/v0.5.0)
  · [Release workflow](https://github.com/dan-hart/momentum/actions/runs/47698075432)
- iOS 0.5.0 (503) and macOS 0.5.0 (504) reached Internal Testers. Apple
  reported the exact Mac build as `VALID` and `IN_BETA_TESTING`. The
  universal Mac archive, installer signature, and payload permissions
  passed verification. Pass the configured App Store Connect team key to
  Xcode export for cloud-managed signing. The hosted Mac TestFlight job
  still needs its environment credentials. Install and launch through
  macOS TestFlight remain unverified for build 504.
- The 10× target was met for controlled automatic sync after an isolated
  edit. An iOS simulator real-server fixture that started exchanges
  directly measured about 609 ms before and 428 ms after. A live phone
  delay still needs an authenticated WebDAV or push-delivery trace.
  Read-only production checks found a responding push endpoint and
  intermittent disk latency. No server settings changed.

## 2026-12-06 Sync improvements on the 0.5.0 release branch

- Ported the four native client changes and shared sync changes onto
  `task/0.5.0` at the `2fd88a8` base. The integration preserves the
  device-only reset and cancellation behavior.
- B-213 rotates validators for consecutive legacy task writes. The
  isolated Nextcloud 32.0.15 rapid fixture saved all nine edits on the
  peer and verified collection cleanup. The 281 macOS Swift package
  tests passed.

## 2026-12-06 Real Nextcloud transport measurements

- F-025/F-075 and B-213 in dirty `task/sync-benchmarks` based on `4db4338`.
  [Nine-edit before/after runs](SYNC-PERFORMANCE.md#isolated-nextcloud-32015-results)
  on an isolated Nextcloud 32.0.15 server measured 1.25–1.45× faster
  transfer and persistence. Each candidate removed nine GETs.
  All eight runs verified the saved edits and collection deletion.
- Rapid edits exposed a 304 for a changed file after a same-second
  overwrite. Direct WebDAV requests verified the reused validator.
  RocketNAS, TLS and rapid-case remediation remain open.

## 2026-12-06 Nextcloud follow-ups after an active exchange

- F-025/F-075 and B-212 in dirty `task/sync-benchmarks` based on
  `4db4338`. All four clients count time spent in the active exchange
  toward the 750 ms start-to-start coalescing window.
- The shared Release workspace suite passed. Linux passed 140 GTK
  tests, macOS passed 272 Swift package tests, iOS passed 39 sync state
  tests and eight simulator
  transport checks with the hosted TLS case skipped, and Android built
  successfully and passed 12 focused instrumentation tests.
- [Queued edit measurement](SYNC-PERFORMANCE.md#nextcloud-edits-queued-during-an-exchange)
  measured 1.80–1.87× from edit to durable peer visibility across the
  four runtimes, saving 750–777 ms in the controlled workload. The
  fixture verifies that the follow-up remains
  queued during the first commit and is present after reopening the
  reader's store.

## 2026-12-06 Nextcloud push on a settled connection

- F-025/F-075 and B-211 in dirty `task/sync-benchmarks` based on
  `4db4338`. The shared push worker blocks on an idle socket with a
  250 ms timeout. Native invalidation closes the socket immediately.
- [Before/after timing](SYNC-PERFORMANCE.md#nextcloud-push-with-bounded-blocking-reads)
  reached 34.42× on Linux, 20.98× on macOS, 22.87× on Android,
  and 12.14–12.72× on iOS in the settled foreground fixture. iOS
  repeated the comparison against the previous polling worker.
- The shared Release workspace suite passed on macOS, including 235
  engine and 88 sync tests. The Release sync suite also passed on Linux. The iOS
  simulator and Android emulator passed all 14 push tests. Tests cover
  authentication, cancellation after idle timeouts and incomplete-frame
  lease expiry. Hosted Nextcloud and native end-to-end timing remain open.

## 2026-12-06 Automatic LibreSync edit delivery

- F-026 and B-210 in dirty `task/sync-benchmarks` based on `4db4338`.
  The shared scheduler starts quiet edits at the first eligible deadline.
  Bursts retain five-second start spacing. Edits made during an exchange
  stay eligible for a follow-up. iOS uses the core deadline for routine edits.
- [Five before/after edits per runtime](SYNC-PERFORMANCE.md#automatic-libresync-edit-timing)
  reached 33.60× on Linux, 53.16× on macOS, 55.44× on the iOS simulator
  and 26.70× on the Android emulator. These timings cover the active core
  scheduler through a verified reader commit with pinned LibreSync 0.6.0.
  Physical-network and background delivery still need verification.
- The shared Release Rust suite, 140 Linux GTK tests, 272 macOS Swift
  package tests, 38 iOS sync state tests, and 12 focused Android
  instrumentation tests passed. Eight iOS simulator transport tests passed.
  The hosted TLS case was skipped.

## 2026-12-06 Server-side notification and concurrent reader

- F-025/F-075 benchmark follow-up in dirty `task/sync-benchmarks` based
  on `4db4338`. The fixture now supports sending the TLS hint when the
  WebDAV mock stores the upload, so reader and writer commits can overlap.
  It records edit-to-emission, push detection and reader save times.
- [Overlapping before/after runs](SYNC-PERFORMANCE.md#server-side-push-with-overlapping-syncsession-exchanges)
  measured 17.46× on Linux, 15.88× on macOS and 16.40× on Android.
  iOS measured 9.95–10.23× when the hint followed a fresh TLS connection,
  and 8.80× in the settled-connection pair.
- Disabling TCP send coalescing on the iOS fixture server changed the
  controlled median from 151 to 156 ms. The option is confined to the
  benchmark fixture. Native end-to-end and hosted measurements remain
  open.
- The Release sync suite passed all 87 regular tests. The benchmark
  pairs also verified that the reader's task remained present after
  reopening its store.

## 2026-12-06 Immediate idle Nextcloud exchanges

- F-025/F-075 and B-209 in dirty `task/sync-benchmarks` based on `4db4338`.
  The 25 ms timer is removed for quiet exchanges. Recent exchanges and
  queued follow-ups retain the 750 ms window. The legacy restart cache
  keeps its atomic replacement and restart validation, with task
  durability handled by the existing store transaction.
- [Combined before/after timing](SYNC-PERFORMANCE.md#immediate-idle-nextcloud-exchanges)
  includes the durable local edit, verified upload, authenticated hint,
  and durable reader exchange.
- Relative to `4db4338`, the fixture measured 17.35× on Linux, 15.62× on
  macOS and 16.57× on Android. Four serial iOS simulator runs measured
  7.94–10.69× against a fresh reference, with two runs over 10×.
- The shared Release Rust suite passed, including 234 engine, 27 store
  and 87 sync tests. Linux passed 140 GTK tests, macOS passed 272 Swift
  package tests, iOS passed 38 Nextcloud state and eight simulator transport
  tests with the hosted TLS case skipped, and Android passed 12 focused
  instrumentation tests. Hosted end-to-end timing remains open.

## 2026-12-06 Durable Nextcloud edit through a push hint

- F-025/F-075 benchmark against clean production sources at `4db4338`
  and the dirty `task/sync-benchmarks` worktree. Seven paired samples per
  runtime cover a durable writer edit, verified upload, an actual TLS
  hint and a durable reader exchange. All four saved one GET per edit.
- The first comparison reaches 14.09× on Linux and 10.03× on the Android
  emulator. macOS reaches 9.87× and the iOS simulator reaches 7.22×.
  [Combined measurements and scope](SYNC-PERFORMANCE.md#durable-nextcloud-edit-through-a-push-hint).
- Reversing the order of the borderline comparisons gave 9.39× on
  macOS and 10.44× on Android. All benchmark runs verified the reader's
  stored task after reopening.
- The fixture models the native timer intervals and uses isolated
  loopback services. Native end-to-end scheduling, hosted WebDAV and
  the full 10× objective remain unverified.

## 2026-12-06 Authenticated Nextcloud push wake

- F-025/F-075 and B-208 in dirty `task/sync-benchmarks` based on `4db4338`.
  All four native clients can react when an authenticated file hint first
  becomes available. The foreground timer still catches missed wakes.
  Provider, foreground and power admission checks still apply.
- [Push wake timing](SYNC-PERFORMANCE.md#authenticated-nextcloud-push-wake)
  isolates the first WebSocket hint after authentication. Hosted push and
  full native edit-to-peer latency remain open.
- The median first-hint wake improved 14.34–17.07× across the four runtimes.
  Linux passed 140 GTK tests, and macOS passed 272 Swift package tests.
  The iOS app built and passed 38 Nextcloud state tests, including a wake
  before advancing the control timer. Eight simulator transport tests
  passed with the hosted TLS case skipped. Android passed the JVM build
  and 12 focused instrumentation tests.
- The shared Release Rust suite passed, including 234 engine and 87 sync
  tests. The push tests exercise authenticated wake, rate limiting,
  timer fallback, cancellation, and rejection of untrusted connections.

## 2026-12-06 Apple store transaction flushes

- F-002/F-075 and B-207 in dirty `task/sync-benchmarks` based on `4db4338`.
  The phase benchmark identified durable local edits as a material part of
  the remaining Apple latency. Apple transaction members now use ordinary
  file sync before the existing full directory flushes for each phase.
  The journal format and commit checkpoints are unchanged.
- [Phase and grouped-flush timings](SYNC-PERFORMANCE.md#isolated-edit-phase-timing)
  use disposable stores and synthetic WebDAV delay. Process-interruption
  tests exercise rollback and commit checkpoints. Sudden power loss and
  hosted WebDAV timing remain unverified.
- In serial comparisons, the new flush policy lowered peer visibility
  medians from 288 to 193 ms on macOS and from 288 to 198 ms on the iOS
  simulator. The Release Rust suite passed, including 234 engine, 27 store
  and 85 sync tests. Linux also passed 27 store tests. macOS passed 272
  package tests on rerun after an updater timeout in the initial run.
  iOS passed eight simulator transport tests with one hosted TLS skip.

## 2026-12-06 Isolated Nextcloud edits

- F-025/F-075 and B-206 in dirty `task/sync-benchmarks` based on `4db4338`.
  An isolated local edit can start after 25 ms on all four platforms.
  Edits near an exchange and queued follow-ups still coalesce for 750 ms.
- The same Release binaries compared both windows with 60 ms of synthetic
  GET delay. Median time to peer visibility improved 3.71–9.09×.
  Relative to `4db4338`, Linux passed 10× in this fixture. macOS, iOS and
  Android remain below the goal. Native push delivery and hosted WebDAV
  timing remain open. [Benchmark](SYNC-PERFORMANCE.md#isolated-nextcloud-edit-timing).
- Linux passed 140 GTK tests, and macOS passed 272 Swift package tests.
  iOS passed 37 Nextcloud state tests and eight simulator transport tests,
  with the hosted TLS test skipped. Android passed the JVM build and 12
  focused API 36 ARM64 instrumentation tests.

## 2026-12-06 Warm legacy Nextcloud writes

- F-025/F-075 and B-205 in dirty `task/sync-benchmarks` based on `4db4338`.
  A writer with a matching in-memory baseline can send the verified
  conditional upload immediately. Conflicts still fetch and rebase.
- The release fixture saved one GET per edit and 55–63 ms from the median
  publication time on macOS, Linux, the iOS simulator and the Android
  emulator at 60 ms of injected GET delay.
  [Before and after](SYNC-PERFORMANCE.md#warm-legacy-nextcloud-writes).
- The Release Rust suite passed for the engine, sync providers, UniFFI and
  `mo`, including 233 engine and 85 Nextcloud/sync unit tests.
- The fixture includes the 750 ms edit window and wakes the reader
  immediately after publication. Native wake, authenticated hosted
  performance and the 10× goal remain open.

## 2026-12-06 Legacy Nextcloud edit to peer visibility

- F-025/F-075 in dirty `task/sync-benchmarks` based on `4db4338`. A
  two-engine fixture times a durable local edit through the 750 ms
  coalescing window, verified publication, and receiver visibility. It
  uses 60 ms of injected delay per GET. See the
  [four-runtime comparison](SYNC-PERFORMANCE.md#legacy-nextcloud-edit-to-peer-visibility).
- All eight release runs passed on macOS, Linux, the iOS simulator and the
  Android emulator. GETs fell from 27 to 18 in each pair, and peer visibility
  medians improved by 3–13%.
- The fixture wakes the reader immediately. The native notification and
  reconciliation path needs separate timing. macOS, Linux and Android
  route received push hints through the edit coalescer. iOS starts
  reconciliation when the hint is observed and no exchange is active.
  Native wake latency and authenticated hosted WebDAV remain open.

## 2026-12-06 Encrypted legacy sync after restart

- F-025/F-075 and B-204 in dirty `task/sync-benchmarks` based on `4db4338`.
  The conditional GET makes a superseded persisted snapshot unnecessary.
  Decryptions fell from two to one and the median fell by 20–34% across the
  four runtimes with 60 ms of injected GET delay. The authenticated unchanged
  path still validates the saved ciphertext, including password and revision.
- The release transport tests cover a changed encrypted snapshot, a wrong
  password, a corrupt sidecar, and pending edits after restart. See the
  [matched cold restart benchmark](SYNC-PERFORMANCE.md#encrypted-legacy-sync-after-restart).
  This is a provider benchmark with synthetic latency. Hosted WebDAV and the
  broader 10× goal remain open.

- Release Rust tests passed for the shared engine, providers, UniFFI and `mo`.
  macOS passed 272 Swift package tests and Linux passed 140 GTK tests. iOS
  26.5 passed eight simulator transport cases with the hosted TLS case
  skipped. Android passed its JVM build and 12 focused API 36 ARM64
  instrumentation cases. Android app APK SHA-256
  `f9d3b12f9089d1630a05868c7374c244619595833b00db3737cba5a97e7bc2c4`.
  Test APK SHA-256
  `f6e29a3f59faf81656326d6eadcbd021e68ed6ed858b715e19f84550609edf8a`.

## 2026-12-06 Optimized Nextcloud catch-up

- F-075/B-203 in dirty `task/sync-benchmarks` based on `4db4338`. Concurrent
  reads lowered the median for a checkpoint plus 31 batches by 4.45× on
  macOS, 5.04× on Linux, 3.70× on iOS, and 4.77× on Android at 60 ms of
  simulated delay per GET. All exchanges used 34 GETs. See the
  [matched cold catch-up benchmark](SYNC-PERFORMANCE.md#optimized-nextcloud-cold-catch-up).
- Release tests reproduced the serial reader and verified overlapping fetches,
  manifest-order replay, and fallback for oversized batches. This scope
  covers reconstruction of the opt-in optimized format. Hosted WebDAV and
  the 10× goal remain open.

- The release regression suite passed for the shared engine, sync providers,
  UniFFI, and `mo`. The macOS Swift suite passed 272 tests and the Linux GTK
  suite passed 140 tests. The iOS 26.5 simulator transport suite passed eight tests
  and skipped the hosted TLS case. Android built both Debug APKs, passed JVM
  tests, and reported 12 passing transport and migration instrumentation
  tests on the API 36 ARM64 4 KiB emulator. The app APK SHA-256 was
  `9b3b277b86837e63aaa3af5d78b6c937384b16b579930315e20c1af73ea40260`
  and the test APK SHA-256 was
  `f6e29a3f59faf81656326d6eadcbd021e68ed6ed858b715e19f84550609edf8a`.

## 2026-12-06 Sync latency on four platforms

- F-025/F-026/F-075 and B-201/B-202 in dirty `task/sync-benchmarks` based on
  `4db4338`. The paired LibreSync benchmark reached 10× on macOS, Linux and iOS
  in the listed run, and 9.3× on Android. Legacy Nextcloud changed polls used one
  GET instead of two, with a shorter median on all four platforms at 60 ms of
  injected GET latency. Loopback results varied.
- macOS Release Rust tests covered the shared core, both providers, UniFFI, and
  `mo`. macOS Debug app build and 272 Swift package tests passed, including the
  opt-in bidirectional bridge on the serial rerun. Linux passed 140 GTK tests in
  the isolated ARM64 VM using Xvfb. The iOS Debug simulator app built and the
  iOS 26.5 transport lane passed eight cases, with hosted TLS skipped.
- Android Debug application, instrumentation APK and JVM tests passed. Twelve
  focused instrumentation cases were reported on the API 36 ARM64 emulator.
  The isolated API 37/API 36 LibreSync fixture passed with five converged tasks
  and Keystore reopen. The emulators use 16 KiB and 4 KiB pages respectively.
  App APK SHA-256 `22bbe5fc53d55dd5255b7392ae731ae11a162a9fb85675ad604328b7db54aa15`.
  Test APK SHA-256 `f6e29a3f59faf81656326d6eadcbd021e68ed6ed858b715e19f84550609edf8a`.
- The [benchmark commands and results](SYNC-PERFORMANCE.md#2026-12-06-before-and-after-on-four-platforms)
  include the isolated LibreSync socket experiment and the baseline for cold
  optimized Nextcloud catch-up. Applying the socket fix to a reproducibly pinned
  dependency and accelerating Nextcloud further remain open. The lab results
  cover simulator, emulator and VM runtimes. Physical-device peer discovery and
  hosted WebDAV timing remain open.

## 2026-12-01 — Accomplishments CI compatibility (F-085, B-198)

- Fix the project-filter name resolution reported by hosted Xcode 26.6 and
  apply rustfmt to the GTK preference binding. These were the Swift and
  Rustfmt failures on the installer-guard push.
- The next branch CI run verifies the exported-installer regression without
  triggering the TestFlight publishing workflow.

## 2026-12-01 — CLI task and organization CRUD

- F-087 extends F-004/F-006/F-007/F-009/F-030 on `task/0.5.0` from base
  `0f25b7a`. The new `task`, `subtask`, `project`, and `tag` commands share
  checked engine execution across a standalone profile and the desktop socket.
  Partial task edits preserve unrelated fields. Project moves preserve task
  families, project deletion requires confirmation and uses native semantics,
  and tag deletion preserves tasks.
- B-199 fixes Undo's subtask and tag links. B-200 reconciles standalone
  commits made before the desktop socket starts. ID prefixes resolve before
  title matches across the archive and both task kinds, so destructive
  commands cannot act on a different task after a selector mismatch.
- The [CLI reference](CLI.md#tasks-and-subtasks) and each help page have
  examples. Recurrence template commands, bulk operations and ordering remain
  in the [parity plan](superpowers/plans/2026-12-01-mo-cli-parity.md#2-complete-task-and-organization-workflows).
- Verification on 2026-12-01, dirty worktree based on `0f25b7a`: the real Linux
  GTK app ran on an isolated ARM64 Broadway display. Every CRUD operation passed
  with the process open and closed, including readback in one profile across
  startup and shutdown. The Linux headless suite passed 659 tests with seven
  opt-in skips, including 145 GTK and 47 CLI integration tests. The all-features
  Rust workspace gate excluding GTK passed 510 tests with five opt-in skips,
  including ten CRUD regressions. Both documented CRUD walkthroughs ran against
  a disposable profile.
- The unsigned macOS Xcode app build succeeded. All 281 MomentumKit tests
  passed with its bundled CLI, including desktop row refresh and standalone
  deletion after closing the app-state socket. The macOS GUI was not launched.

## 2026-12-01 — CLI task notes

- F-086 extends F-006/F-030 on `task/0.5.0` from base `884fa98`. Linux and macOS
  now expose task-note read, replace, edit and clear through the same checked
  engine. A running desktop app acknowledges the socket request only after
  persistence. A closed app uses the same notes operation on the selected store.
- B-197 guards task, queue and metadata commits against stale writers and preserves
  same-owner concurrent notes when Nextcloud commits. Touched the shared Rust
  store, engine, CLI and macOS integration tests. No mobile command distribution.
- Verification on 2026-12-01, dirty worktree based on `884fa98`: the all-features
  Rust workspace gate excluding GTK passed 498 tests with five existing opt-in
  skips. A separate loopback Nextcloud test uploaded one offline note update and
  read the exact text from a second profile. A macOS pseudoterminal checked editor
  save, no-op, failure, clear and draft recovery on a concurrent edit.
- Linux: the native GTK binary ran on a private Broadway display in an ARM64 VM.
  A live CLI update was acknowledged and read back exactly. After the process
  exited, the CLI read and cleared the same note and the profile contained four
  expected queued operations. The Linux headless workspace gate passed 647 tests,
  including 145 GTK tests and 36 black-box CLI tests, with seven opt-in skips.
- macOS: the unsigned Xcode app build and all 280 MomentumKit tests passed.
  The focused test also passed with the exact bundled CLI and covered a desktop
  socket update, a refreshed native row, native-to-CLI readback and standalone
  clear. The packaged GUI was not launched on the shared Mac. iOS bindings
  compiled and mobile interaction was not part of this CLI check.
- The [CLI reference](CLI.md) documents all current commands, profile selection,
  notes, JSON scripting and sync. Every command and notes subcommand has examples
  in `--help`. The help regression and the disposable walkthrough were run
  against the rebuilt CLI.
- The remaining CLI parity milestones are tracked in the
  [implementation plan](superpowers/plans/2026-12-01-mo-cli-parity.md).


## 2026-12-01 — Mac TestFlight installer permissions (F-083, B-196)

- The macOS TestFlight workflow now archives and exports with umask 022
  inside its private work directory, then validates permissions in the local
  installer before uploading. Existing build processing can resume, and empty
  Xcode reservations or failed deliveries allow a corrected package retry.
- The local regression checks accepted a readable installer and rejected
  owner-only files, a directory without traversal permission, and a package
  without Momentum. The two actual macOS 502 installers reproduced the
  expected rejection and acceptance. The updated workflow was checked locally
  without shipping another build.

## 2026-12-01 — Accomplishments (F-085)

- The approved 0.5.0 feature starts off on each device. Its native route uses
  Day, Week, Month, Year and All time, with charts by time and project and
  read-only completion details. A tap on Celebrate starts an in-window visual
  marching band. Reduced Motion uses a static treatment.
- The shared query uses retained, dated completions from both archive tiers and
  live tasks. It deduplicates by task ID, with live data taking precedence.
  The preference stays on the device. The feature adds no history, network
  traffic or changes to the task, archive or sync formats.
- On December 1, the staged 0.5.0 change passed 492 Rust workspace tests with
  five opt-in skips, including the CLI, native binding target, date grouping,
  archive deduplication, reopen and undo. Both focused Accomplishments tests also
  passed directly in the task/0.5.0 checkout.
- Linux: native arm64 Ubuntu GTK/Adwaita Broadway interaction coverage passed
  for default and disabled navigation, archived task drill-down, period changes,
  and the static celebration. The full Linux workspace passed 641 tests with
  seven opt-in skips. English extraction and German catalog checks passed.
- Android: both debug APKs built with regenerated bindings. All 123 JVM tests,
  45 tooling tests and 17 emulator regressions passed. The Accomplishments flow
  passed separately with Android animation duration set to zero. The test used a
  disposable arm64 API 37 emulator with 16 KiB pages. Lint reported zero errors
  and 13 warnings outside Accomplishments files.
- Apple: macOS arm64 Debug and iOS Debug simulator builds passed with regenerated
  bindings. Two macOS feature package tests and the iOS navigation regression
  passed. The iOS 26.5 hosted render test verified the populated Day bars on
  the final chart revision. A background run on a disposable iPhone 17 Pro
  simulator verified that the native Lists route opens on the first tap after
  opting in, all five period controls update the chart, a bar tap filters the
  task list, and Celebrate plays the marching-band animation. The project
  chart and static band with Reduce Motion in dark appearance were checked
  in the native app. A typed navigation destination fixed the
  first-tap load cancellation observed during acceptance. Full Swift package
  runs encountered Keychain and backup-fixture failures outside the feature.
  Physical checks, macOS live interaction, and spoken accessibility remain open.

## 2026-11-29 — Device-only data and settings reset (F-084)

- Local implementation on `task/0.5.0` based on `8ce2cd2` adds three confirmed
  actions to Data & Backups on Linux, macOS, iOS and Android. Sync Off persists
  before any erase or settings reset. Device-local reset generates no remote
  deletion operations. Task-only deletion keeps saved connections with sync off.
- Shared storage commits tasks, pending changes, private backup recovery, and
  notification claims together. Task erasure clears local nearby queues,
  Nextcloud's cached task snapshot, and its interrupted-write scratch files.
  Restoring defaults clears local app preferences, saved sync credentials, and
  nearby pairings. Existing remote protocol safety pins still prevent accidental
  downgrade if a user later reconnects to an upgraded server.
- With disposable data, shared regressions check reopening, removal of private
  recovery, preservation of an explicit export, preservation of pending tasks
  on settings-only reset, and rollback after interrupting the store transaction.
  The final all-features, all-targets Rust workspace run excluding GTK passed
  490 tests with five opt-in skips, including the CLI and UniFFI crates. The
  English/German gettext catalog and extraction checks pass.
- Linux: the arm64 Broadway workspace run passed 638 tests, including 144 GTK
  tests, with seven opt-in skips. This covers cancellation, the persistent Off
  setting, and cancellation of a queued server replacement. A focused rerun
  passed after the final GTK label and isolated-window fixture changes. It
  checks the rendered row, confirmation, CLI config, and cleared tasks and
  preferences. Spoken accessibility and live credential-service checks remain open.
- macOS: final unsigned Debug Xcode build and 24 focused MomentumKit tests
  passed with regenerated bindings. An earlier pass ran all 277 MomentumKit
  tests before moving the disk operation off the main actor. Live confirmation,
  accessibility interaction, and installed TestFlight readback remain open.
- iOS: the final shipping Debug simulator build contains arm64 and x86_64.
  Thirteen Backup and Spotlight integration tests passed on iOS 26.5 with the
  final Rust code. The Swift package suite passed 178 tests. Physical-device
  Keychain and notification readback, touch, and spoken accessibility remain open.
- Android: final debug app and test APKs built with regenerated host and Android
  bindings. All 123 JVM tests and 13 selected instrumentation cases passed on
  an isolated arm64 API 37 emulator with a 16 KiB page size. Lint reported zero
  errors and 19 warnings. Physical, spoken accessibility, and live provider
  checks remain open.

## 2026-11-25 — 0.5.0 translation CI (B-194)

- GitHub Actions failed the Linux callback extraction test at `d792edd`. The
  fixture still expected the pre-recovery backup confirmation. The regression
  now checks both current confirmations, and all four local extraction tests
  and the POT completeness check pass. GitHub Actions also passed this check
  at `243bae2`.

## 2026-11-25 — macOS TestFlight (F-083, B-193, B-195)

- Added the sandboxed native beta project with separate task storage and Keychain
  service. Mac TestFlight handles beta updates. The direct-download project
  retains Sparkle and the bundled CLI.
- App Store Connect reports native macOS 0.5.0 (500) as `VALID` and
  `IN_BETA_TESTING` for Internal Testers. The local Xcode upload succeeded
  after the packaging fix, and readback matched the five approved What to
  Test bullets. The separate iOS 0.5.0 (500) also remains in beta testing.
- Apple's initial validation rejected the duplicate plist in app Resources.
  The generated-project regression reproduced the problem and passed after
  excluding the stable plist from bundle resources.
- Local checks at `8091329` with the pipeline changes verify both generated
  projects, an unsigned universal Release archive and its startup probe, the
  stable Debug app build, and 273 MomentumKit tests. Hosted [CI][ci-050],
  [macOS][mac-050], and [Android][android-050] passed on `243bae2`, including
  all four Flatpak jobs.
- Automatic uploads still need the workflow on `main` and an App Store
  Connect team key in the `macos-testflight` GitHub Actions environment.
  Native TestFlight installation and sandboxed backup export and restore
  remain unverified.

[ci-050]: https://github.com/dan-hart/momentum/actions/runs/45626933659
[mac-050]: https://github.com/dan-hart/momentum/actions/runs/45626933602
[android-050]: https://github.com/dan-hart/momentum/actions/runs/45626934353

## 2026-11-24 — Momentum 0.5.0 native task workflows (F-079–F-082, B-191–B-192)

- The candidate is based on `4db4338` and changes the shared engine, CLI boundary, and Linux, macOS, iOS, and Android apps. Version 0.5.0 uses Apple build 500. Recovery retains one private copy and reissues recovered pending edits after the current clock. The existing portable backup and sync formats remain compatible.
- Nextcloud status shows queued local operations. LibreSync reports peer availability context. Editors retain failed drafts and expose retry. Native task actions choose the next surviving row using the old order. Search adds an attributed excerpt without changing which tasks match.
- Rust workspace, all features and targets except GTK, passed **485 tests** with five opt-in skips. The isolated ARM64 Linux Broadway workspace run passed **631 tests**, including **142 GTK app tests**, with seven opt-in skips. The scopes include destination readback, prior export preservation, process termination and launch, recovery with pending edits, and search context.
- Portable iOS package passed **175 tests**, and the Release simulator app built and passed the isolated actionable launch probe. MomentumKit passed **273 tests** in serial mode after a parallel run reported three system-font size assertions. The native macOS Release configuration compiled.
- Android passed **123 JVM tests**, built both debug APKs, passed lint, and passed **six** focused native cases on the disposable API 37/16 KiB emulator. The cases cover editor retry, matching archived notes, capture, backup consent, and restore guards.
- The rendered iOS suite on 26.5 and 27.0 reached the same four failures in this Xcode 27.2 environment. The failed cases cover two Sync Settings accessibility inventories and two selection-control inventories. All four reproduced on the unchanged `4db4338` candidate control on iOS 26.5. Final transport, editor, backup and search checks passed within the six named Android native cases, portable Apple suites, and Linux workspace suite above.
- Source landed on [`task/0.5.0`](https://github.com/dan-hart/momentum/tree/task/0.5.0) at `c0cc58d`. Signed TestFlight preparation for build 500 reached the Keychain authorization prompt for the existing Apple Distribution identity. Apple build upload and group readback are pending. The user approved the five English What to Test bullets for this build, and App Store Connect listed one group, Internal Testers.
- Spoken VoiceOver, TalkBack, and Orca journeys require separate observation. Use the [0.5.0 spoken runbook](ACCESSIBILITY.md#spoken-task-journeys-for-050), [launch probes](TESTING.md), and [implementation plan](superpowers/plans/2026-11-24-momentum-0.5.0.md) for scoped acceptance and the executable fixtures.

## 2026-11-15 — 0.4.23 typography (F-022, B-190)

- Atkinson Hyperlegible Next is selectable offline on all four platforms. The
  resource check verified four original faces per family and all three bundled
  OFL texts across the GTK, Apple, and Android resources.
- iOS styles the native inline and large navigation titles with the selected
  face. Search empty copy and Settings form text follow the same preference.
  Each platform retains the original text sizes and tightens Mono character
  spacing by 0.025 em in its app typography. On macOS this applies to SwiftUI
  text. The system’s AppKit bridge retains native spacing in editing controls.
  The pickers use AH Mono and AH Next. The explanation and Braille Institute
  link are in Appearance on iOS, macOS and Android and in About & Help on Linux.
- The hosted iOS 26.5 suite ran 125 tests with 3 skipped and no failures. The
  tracking regression demonstrated reduced line width at the original glyph
  height. Native title checks confirmed the original point sizes, reduced
  spacing, live family and scale changes, and System reset. The rebuilt
  simulator app showed both abbreviated choices and the Braille Institute
  credit in Appearance, along with both fonts in the Search empty state.
- The focused GTK settings test passed on Linux arm64 using Xvfb, with native
  family resolution, independent sizing, custom font and reset. All 140 GTK
  tests passed on both X11 and Broadway after the fixture fix. The macOS app
  built, 272 MomentumKit tests passed, and the opt-in nearby-sync loopback
  passed. Android passed 122 JVM tests and 11 API 37 instrumentation tests,
  including the font link and Android Inbox cleanup.
- The tagged 0.4.21 run was cancelled before publication because an inherited
  style assertion depended on the display animation clock. The 0.4.22 fixture
  measures each font in freshly mounted widgets. The live preference-change
  path remains covered by the native picker regression.
- The 0.4.22 tagged run was cancelled before publication after hosted AppStream
  validation found an empty German release-note item. The translated metadata
  now merges without warnings, retains the full German note, and passes
  AppStream validation for the stable and development app IDs on Linux.
- This patch includes the Inbox icon changes. Physical-device and spoken
  accessibility checks remain open.

## 2026-11-15 — Inbox cleanup button icon (F-078, B-189)

The local follow-up makes the icon visible on the iOS Inbox button and adds a
Material icon on Android. Debug builds passed, with native iOS 26.5 visual
readback and Android API 37 Inbox cleanup coverage. See B-189.

## 2026-11-15 — Inbox cleanup, bulk selection and Sync setup (F-078, F-010, F-077, B-188)

- Inbox cleanup previews offline title, link and tag changes. One durable write
  applies the reviewed edits, with one Undo. Rust checks cover stale previews,
  exact link retention, existing tag matching and Undo. The real Apple model
  suggested an existing Health tag for a disposable dentist task on macOS.
  iOS simulator review, apply, notes and Undo passed with the offline fallback.
- iOS 26.5 showed the selected count and separate navigation actions when two
  tasks were selected at the largest accessibility text size. Mark as Done
  applied to both tasks and left selection mode. macOS uses native contextual
  actions on list selections.
- Nextcloud setup places the account fields near the provider choice. iOS adds
  keyboard Next navigation and keeps Save next to the credentials. The
  existing provider, recovery, connection test and advanced controls remain
  accessible. Android API 37 passed eight scoped tests covering Inbox cleanup
  and Undo, German large-text selection, and compact Sync setup.
- Linux's four focused GTK tests passed, including actual preview, apply and Undo,
  connection-field order and keyboard focus. Xvfb showed six available selection
  controls without overlap at 360 pixels and 250% text.
- Shared workspace tests, 23 hosted iOS tests, the opt-in macOS LibreSync loopback,
  and seven focused macOS tests passed. The Mac app built. Mac Sync layout and the
  iOS model path still need native device acceptance.

## 2026-11-15 — Custom badges and Morning Summary (F-007, F-032, F-038)

Local implementation on dirty `task/notification-options` based on `9691fcd`.
See the [notification contract](NOTIFICATIONS.md) for platform behavior.

- Shared Rust policies support overdue-only counts, selected local weekdays and
  summary sections, previews, and badge-aware replacement of pending requests.
  The portable Rust workspace and all-features lanes passed, including custom
  weekday and section delivery, exact pending revision replacement, and reminder
  actions after a badge change. The Apple XCFramework was regenerated.
- iOS Debug built and ran on iOS 26.5. With disposable tasks and real notification
  permission, native Settings retained a custom 08:02 time, a custom day selection,
  overdue-only summary preview, overdue-only badge, and both notification badge
  toggles across relaunch. Notification Center showed “Good morning” with
  “Overdue: 1”. SpringBoard showed one badge item and cleared it after completing
  the overdue task while the other Today task remained open. MomentumMobile ran
  175 package tests. Locked-device delivery and system-triggered background
  refresh remain open.
- macOS Debug built and its release-launch smoke check passed. MomentumKit ran
  268 package tests. Built German strings were checked. Live Dock and Notification
  Center interaction remain open.
- Android Debug and instrumentation APKs built. All 27 scoped tests passed on
  API 26 and API 37, including native settings, persistence, legacy observations,
  real NotificationManager badge channels, and the overdue-only count. Launcher
  icon rendering and physical-device delivery remain open.
- Linux passed 136 native GTK tests on arm64 with Broadway, including settings
  search, custom days and sections, persistence, preview, and overdue status
  readback. The production GTK binary delivered one overdue-only summary across
  two ticks on a selected weekday and none on an excluded day in an isolated
  Xvfb and D-Bus test. Visual GNOME Background Apps status remains open.

## 2026-11-09 Stable task list refresh

- B-187, F-003 and F-075 in dirty `main` based on `2215986`. Fixed four native refresh paths using
  the existing Rust projections. Preserved inherited TestFlight documentation edits.
- The installed macOS 0.4.16 app has Nextcloud selected. The isolated regression
  reproduced the immediate change to “Syncing…” on a short poll. A native AppKit host
  of the fixed Debug app's detail view kept the same list, frame and nonzero scroll
  offset across three short polls and one slow exchange with visible progress.
  The Debug app builds and all 262 MomentumKit tests pass, including failure retention
  through retry and clearing on recovery. The exact jump reported in the installed
  app had yet to be reproduced against its active profile. At this stage the
  installed build was 0.4.16.
- The production iOS Simulator build and all 46 native rendering tests passed on
  the dedicated iOS 26.5 simulator.
  The new test failed before the fix because the identical result started a
  transition. Real task changes retain their existing animation policy. The result
  bundle is `ios/DerivedData/TestReports/views-1794249006683858000.xcresult`.
- GTK reproduced replacing the task widgets on refresh. The Linux VM
  workspace run passed, including all 135 native app tests and 31 CLI tests. The GTK
  fix also separates sidebar reselection from navigation. The extended Archive
  regression confirms a refresh preserves the expanded page.
- Compose reproduced an indeterminate indicator during a blocked
  background query. The JVM suite and all 11 Compose flow tests passed on the
  dedicated API 36 emulator. The regression verifies that an explicit refresh
  still displays the native pull indicator.

### macOS live installation follow-up

- The first local build reproduced the jump with the real profile and a single
  app instance. A temporary geometry trace showed offscreen rows falling from
  68 to 24 points with the same task count, viewport, and last sync timestamp.
  A 68-point candidate kept the document height and nonzero clip origin fixed.
- The final native estimate uses the configured title and caption line heights,
  the row density's spacing and padding, and the inset list's native padding.
  The Release build and all 263 MomentumKit tests passed, including estimates
  at different text sizes and densities.
- Installed and launched the uninstrumented local 0.4.17 build with the
  existing profile on macOS 27.2. Seven successful automatic Nextcloud
  exchanges occurred during the 42-second scrolled Today check. The scrollbar
  value was identical in all 36 accessibility reads, with zero vertical
  displacement across 89 comparable frames. Thirteen frames of a different
  capture size were excluded. The original Developer ID bundle was preserved
  for rollback.

## 2026-11-03 — Sync redesign CI corrections (F-077 / B-186)

- **Initial hosted result:** [CI 41751835810](https://github.com/dan-hart/momentum/actions/runs/41751835810)
  at `a14dade` failed translation-template completeness and the new GTK sync-settings
  regression. [macOS](https://github.com/dan-hart/momentum/actions/runs/41751835698)
  and [Android](https://github.com/dan-hart/momentum/actions/runs/41751835705) passed.
  Core, Rustfmt, version/resource and release-tooling checks also passed. The ARM
  development GTK suite ran 134 tests with one failure; sibling matrix jobs were
  canceled after that failure.
- **Causes/fixes:** new strings were absent from `po/momentum.pot`; conditional
  gettext calls also failed to expose both provider/error branches to extraction.
  Mark each branch with existing `N_`, translate the provider description after
  selection, and add the 24 missing entries from the canonical generator without
  reformatting existing German translations. Extend the real extraction regression
  to require every new dynamic provider/credential/test result. The GTK fixture used
  effective `is_visible()` inside an unshown owner window; use the harness's existing
  `shown()` helper to assert the row's own `visible` property, retaining all positive
  error/details and negative Off checks. Product visibility behavior is unchanged.
- **Local evidence:** extraction regression reproduced the missing four branch strings
  before correction and passes afterwards (four tests). Template completeness,
  POTFILES, German gettext format validation, scoped Rust formatting and app/test
  compilation pass. No task rules, transport, FFI, platform UI layout or data changed.
- **Hosted follow-up:** push this correction to `main` and follow every new required
  workflow to completion. Full Linux hosted runtime evidence remains pending until
  the corrected Flatpak jobs pass; earlier native/device/accessibility acceptance
  limits in F-077 remain unchanged.



## 2026-11-03 — Sync settings redesigned locally (F-077 / B-186)

- **Direction:** the user requested a complete simplification and delegated design
  decisions. Chose a native overview with progressive disclosure over a setup wizard
  or another flat form. [Design](superpowers/specs/2026-11-03-sync-settings-redesign-design.md)
  and [implementation plan](superpowers/plans/2026-11-03-sync-settings-redesign.md).
- **Scope/source:** dirty `main` based on `4555a80`; Linux, macOS, iOS and Android.
  Inherited delivery records in this file, FEATURES and ios/README were preserved.
  Initial implementation stayed local. The user subsequently authorized committing
  and pushing this redesign to `main`; no account operation or release.
- **Result:** status, pending changes, last successful exchange and recovery precede
  optional controls. Nextcloud setup explains the base URL, username and app password;
  folder/encryption/compression/upgrade/copy controls live under native Advanced.
  Timing is grouped and optional app-settings consent/review comes last. Provider
  selection remains explicit and search never selects a provider. Existing task,
  backup and sync formats, Rust transport, generated bindings and scheduling policy
  are unchanged.
- **Diagnosis safeguards:** desktop read-only cancellable connection probes stay
  separate from task-sync success. Android blocks saved-only actions for edited
  connection drafts and hides prior-provider exchange messages when Off. Linux
  serializes/coalesces per-secret writes, protects edits from late initial reads,
  retains separate save failures and resets canceled test status. macOS preserves
  failed secret drafts/old saved values with checked Keychain reload/retry and gates
  task/test/recovery actions until persistence succeeds. iOS keeps folder-copy failure
  visible, preserves individual field accessibility labels and uses a clock before
  the first successful sync. Compact accessibility-size labels omit decorative icons.
- **macOS evidence:** sanitized Debug app build passes after final review fixes
  (`/tmp/momentum-mac-sync-final-ui-build.log`). Full MomentumKit suite: **259 tests,
  53 suites, zero failures**, including injected Keychain failure/retry, probe
  cancellation/no-sync-mutation and disclosure/search tests
  (`/tmp/momentum-mac-sync-reviewed-tests.log`).
- **iOS evidence:** **21 native SyncSettingsIntegrationTests pass** on iOS 27,
  including advanced search reveal, Off/preview boundaries, compact German AX5
  provider geometry and EN/DE light/dark renders. Result bundle:
  `ios/DerivedData/TestReports/views-1793751890633034000.xcresult`.
  **37 portable NextcloudSyncStateTests pass**; saved/draft, lifecycle, cancellation,
  recovery and scheduling coverage (`/tmp/momentum-ios-sync-state-tests.log`).
  Full simulator app build passes; final incremental build log:
  `/tmp/momentum-sync-ios-app-build.log`. Exported final screenshots were visually
  inspected under the task's `sync-redesign/ios-final` artifact directory.
- **Android evidence:** **121 JVM tests, zero failures/errors**; debug app and
  instrumentation APK compilation and lint pass. Three isolated Compose cases
  compile for draft gating, advanced search and Off/error behavior. Lint retains
  16 pre-existing warnings and zero errors. Report sources:
  `android/app/build/test-results/testDebugUnitTest`,
  `android/app/build/reports/lint-results-debug.xml`.
- **Linux evidence:** app/test compilation and **two fake-writer credential tests
  pass** (`cargo check -p momentum --tests --offline`; `cargo test -p momentum
  --offline credential_ -- --nocapture`). Blueprint compilation, gettext format
  checks and scoped Rust formatting pass. A disposable compiler virtualenv under
  `/tmp` allowed native GTK template instantiation on macOS with memory settings:
  named controls resolve, Advanced expands, and app-password guidance renders fully
  without markup warnings. This is GTK resource evidence on macOS, not Linux runtime
  acceptance. The full native GTK regression is compiled but not run here.
- **Review/limits:** independent platform reviews found and corrected stale Off/test
  messages, credential ordering/persistence, hidden copy failures, GTK ampersand
  markup and inherited SwiftUI child identifiers. Final whitespace/resource syntax
  checks pass. All four F-077 platform statuses remain **Implemented**, not Verified:
  true Linux runtime/keyboard behavior, desktop interaction, Android interaction
  (owned API37 emulator could not start with HVF/mprotect errors), physical-device,
  full long-form/large-text journeys, spoken accessibility and hosted-server
  acceptance remain outstanding. No real account, production keyring or personal
  task store was used for validation. Next: run those native acceptance flows with
  disposable stores and credentials on supported environments.



## 2026-11-03 — Momentum 0.4.17 released (F-022/B-182–B-185)

- **Merged/published source:** `task/app-wide-fonts` was fast-forwarded into `main`,
  preserving its complete history and the prior desktop releases. Immutable tag
  `v0.4.17` points to `3f669c1c961629168a37f9efb6c99e5799b61941`.
  [Public release](https://github.com/dan-hart/momentum/releases/tag/v0.4.17).
  This final successor records evidence only; app/test/workflow source is unchanged.
- **Main gates:** [CI](https://github.com/dan-hart/momentum/actions/runs/41716346789),
  [macOS](https://github.com/dan-hart/momentum/actions/runs/41716346756) and
  [Android](https://github.com/dan-hart/momentum/actions/runs/41716346826) pass at the
  exact release commit. The pre-tag local nearby-sync and release-tooling checks
  are recorded below; font rendering and native regression limits retain their scope.
- **Complete release workflow:** [41719771385](https://github.com/dan-hart/momentum/actions/runs/41719771385)
  succeeds on attempt 2, all 23 jobs green. Attempt 1 failed while updating the GNOME
  SDK with “Invalid cross-device link” before Momentum compiled, canceling its matrix
  siblings. Failed/canceled jobs and their dependents were retried on fresh runners; successful
  checks were retained, source/tag were not rewritten, and every required gate passed.
- **Published bytes:** all 15 checksum-listed public asset digests reported by GitHub
  match the downloaded `SHA256SUMS.txt`; the manifest's own hosted digest also matches.
  Latest non-draft/non-prerelease is v0.4.17. Evidence is retained under
  `/tmp/momentum-0417-public/` (release metadata, manifest and public feed).
- **macOS/updater:** universal app and bundled CLI pass required Developer ID signing,
  Apple notarization (Accepted), stapling and Gatekeeper (`Notarized Developer ID`).
  The exact final archive is authenticated by the retained updater key. Public feed
  readback matches 0.4.17/build417 and the released Mac ZIP URL/length. Public cask
  digest is `a5332333ef4510061beda8787e84caa317c99d6de3c815809fa4ab5c149f44f0`.
- **Android:** actual APK/AAB metadata is 0.4.17/code4017; 16 KiB LOAD,
  RELRO and ZIP checks plus matching source/notices/mapping/provenance packaging pass.
  APK/AAB remain explicitly unsigned under the existing absent-distribution-key policy.
  No device installation or Play Store upload was performed or inferred.
- **Install channels:** public Homebrew cask and all three CLI formula URLs/digests
  match released assets. Both hosted Flatpak stable refs report 0.4.17 with trusted
  signatures from the retained repository key. The updater continuity/public readback,
  Homebrew publication and hosted signed-ref verification are all successful workflow
  gates; a release page alone was not treated as completed delivery.
- **Scope/remaining:** iOS source is 0.4.17/build417; this GitHub workflow does not upload
  an iOS build to App Store Connect. No App Store/Play Store submission occurred.
  Existing physical-device, native picker, long localized full-screen and spoken
  accessibility checks remain open; publication does not promote all of F-022 to
  Verified. Existing task/backup/sync formats and user stores were not migrated.


## 2026-11-03 — Merge to main and prepare 0.4.17 (F-022/B-182–B-185)

- **Authority/integration:** Dan requested merging `task/app-wide-fonts` into `main`,
  pushing it and releasing a new patch. Remote main `e3d2bf0` is an ancestor of feature
  head `5d9c32a`; the clean fast-forward preserves the intervening already-released
  desktop/update work and all font/CI repairs. No unrelated checkout changes existed.
- **Version/notes:** `build-aux/release.py` advances 0.4.16 to 0.4.17 across Rust/lock,
  GTK/AppStream, macOS and iOS (Apple build 417); Android derives version 0.4.17/code4017
  from Cargo. Changelog/AppStream describe bundled offline fonts, retained sizing,
  Apple semantic typography and the GTK selection-crash fix. All four new release
  messages have German translations; existing catalog entries are preserved.
- **Local release checks:** version/tag alignment, canonical font/license integrity,
  gettext extraction/completeness and `msgfmt --check`, documentation targets and
  whitespace pass. Three release-tooling suites run 55 cases with two existing
  environment/opt-in skips and no failures. The required opt-in real Swift/UniFFI
  nearby-sync test passes on this Mac with temporary stores/loopback peers (one test,
  7.953 s) against the unchanged merged core. No real task store or sync account is used.
- **Hosted baseline/configuration:** font code `7fce273` has green complete CI/macOS/
  Android workflows. Documentation successor `5d9c32a` has green CI; its macOS run has
  no test steps/logs and a canceled job, so it is not treated as a source regression
  or a successful gate. New release-commit main checks and tagged checks remain
  required. All required publication/signing secret names and public-key variables
  are present; values were not read or printed. Android distribution remains explicitly
  unsigned under the existing absent-key policy.
- **Next/publication:** push the release commit to main, require its native CI gates,
  then push immutable `v0.4.17`. The established workflow must finish signed/notarized
  Mac assets, Linux/CLI/Android assets, authenticated updater, Homebrew and both trusted
  Flatpak refs before delivery is called complete. iOS source version advances; the
  documented GitHub release workflow does not upload to App Store Connect.
- **Evidence:** `/tmp/momentum-0417-{nearby,release-tests,translations-check}.log`.
  Existing physical-device, picker and spoken-accessibility limits remain recorded;
  this merge/release does not silently promote the complete F-022 feature to Verified.


## 2026-11-03 — Font-branch CI repairs verified (F-022/F-073, B-183–B-185)

- **Verified code revision:** `7fce2730f03d5eb9b3a60e8aad66375059c4f215` on
  `task/app-wide-fonts`, including the GTK callback repair in `60135be` and the
  strict large-text keyboard target correction in `7fce273`. The final successor
  only records these results; it changes no app, test, resource or workflow behavior.
- **Hosted checks:** [CI 41667782338](https://github.com/dan-hart/momentum/actions/runs/41667782338)
  passes all nine jobs: core/CLI, formatting, translations, versions/font integrity,
  release tooling and native Flatpak build/test gates on x86_64/aarch64 in both
  development and optimized profiles. All four GTK suites pass, including bundled
  selection, Custom → System, reset and 250%/compact keyboard/visibility regressions.
  [macOS 41667782461](https://github.com/dan-hart/momentum/actions/runs/41667782461)
  and [Android 41667782435](https://github.com/dan-hart/momentum/actions/runs/41667782435)
  also pass their complete existing workflows on the same code revision.
- **iOS:** the corrected completion/archive/refill regression and unchanged font
  tests pass in the complete isolated iOS 27 hosted view suite: 118 tests executed,
  three expected opt-in skips, zero failures. Report and red/green evidence are in
  the repair handoff below. No production completion rule or wording was changed.
- **Status/remaining:** B-183 and B-185 are Verified for the supported native Linux
  CI regression scope; B-184 is Verified for the isolated iOS view-test scope. This
  supersedes their earlier pending checks below. F-022/F-073 remain Implemented for
  their broader native/manual scope: physical Android interaction, native picker,
  long localized full-screen and spoken accessibility acceptance are not inferred
  from successful CI. No merge, tag, release or existing personal data modification.


## 2026-11-03 — Large-text GTK traversal follow-up (F-022/B-185)

- [Correction CI at 60135be](https://github.com/dan-hart/momentum/actions/runs/41666257468)
  confirms B-183's font-selection crash is resolved: the ARM development GTK suite
  executes all 131 tests, with 130 passes and one B-185 failure. Matrix siblings were
  canceled by fail-fast and are not counted as passes.
- B-185 is a stale test target list: the new curated font ComboRow correctly receives
  initial keyboard focus, before the installed-font ActionRow that the 250% text /
  compact-window regression still expected first. Add the new control to that array;
  retain strict next-row traversal and all five controls' on-screen assertions. No
  production UI, task behavior or size preference changes in this follow-up.
- Locked GTK test compilation, Rust formatting and whitespace checks pass on the dirty
  `task/app-wide-fonts` successor to `60135be`. iOS's unchanged corrected regression and
  full 118-test/three-skip/zero-failure result remain applicable. Push and inspect the
  next exact-head native matrix before claiming complete hosted verification.


## 2026-11-03 — Font branch CI and iOS regression repairs (F-022/F-073, B-183/B-184)

- **Scope/source:** user requested checking `task/app-wide-fonts` CI and repairing all
  failures, explicitly including the previously recorded iOS empty-state test. Local
  dirty work based on `bd44b45`; commit/push to the same branch, no merge or release.
- **Original hosted state:** [CI 41658526474](https://github.com/dan-hart/momentum/actions/runs/41658526474)
  passes core/CLI, formatting, versions/font integrity, translations and release tooling.
  Both development Flatpaks compile fresh Blueprint/resources but crash in GTK tests
  with SIGSEGV; fail-fast cancels the two optimized counterparts. Original-head
  [macOS](https://github.com/dan-hart/momentum/actions/runs/41658526490) and
  [Android source build](https://github.com/dan-hart/momentum/actions/runs/41658526303)
  pass. No unrelated failed platform gate is hidden by calling those cancellations passes.
- **Linux B-183:** isolated native GTK/GSettings reproduction confirms the synchronous
  selection-notify → preference write → model replacement invalidates GTK dispatch;
  stack reaches `g_object_notify_by_pspec`. Defer row refresh to GLib idle, reread the
  latest preference, and retain the existing model when Custom presence is unchanged.
  Tests cover bundled transitions, Custom → System, queued updates and reset without
  changing either scale. Original native reproduction exits 139; fixed reproduction
  passes 100 cycles/399 notifications. Locked GTK check including tests, 12 typography/
  selection units, Rust formatting and whitespace checks pass. The complete Linux Rust
  interaction suite still requires the new exact-head hosted CI run after pushing.
- **iOS B-184:** product correctly shows the F-073 completed-day state for archived
  relevant completions. Replace the stale unplanned-day expectation with core state,
  exact archived task IDs/flags, the visible completion heading, and pending task/refill
  checks. No production iOS task behavior/copy changes. The existing assertion fails
  before correction; the corrected focused test passes. Full isolated iOS 27 view suite
  now passes: 118 executed, three expected opt-in skips, zero failures (25.031 s).
  Report `ios/DerivedData/TestReports/views-1793720319858548000.xcresult`; focused report
  `views-1793720269510302000.xcresult`. This resolves the prior broader iOS failure
  recorded in the font implementation handoff below.
- **Review/limits:** independent review found no concrete remaining findings. Font
  integrity and docs links pass. Linux native source/resource/UI and all existing branch
  workflows must pass on the pushed correction; inspect live runs for final results.
  This change touches Linux production UI and iOS tests only. macOS/Android production,
  task rules, FFI, formats and data migration are unchanged. F-022/F-073 remain Implemented
  for broader unperformed device, native picker and spoken accessibility acceptance.
- **Local evidence:** `/tmp/momentum-fonts-ci-ios-{empty-red,empty-green,full}.log`,
  `/tmp/momentum-combo-{repro-stack,fixed}.log`. Only disposable settings/stores and the
  new owned simulator were used; existing user apps/data and VMs were preserved.


## 2026-11-03 — App-wide bundled fonts (F-022 / B-182)

- **Authority/source:** Dan requested implementation on all four platforms, a separate
  branch, and commit/push; he approved the design before implementation. Dirty
  `task/app-wide-fonts` based on `00e85f4`; evidence below is automated local execution
  and inspection of isolated iOS rendered image attachments. No merge/tag/release.
- **Behavior:** each native typography page offers System, Atkinson Hyperlegible Mono
  and OpenDyslexic. Existing GTK/Apple installed-font pickers, saved custom selections,
  Android built-in families, independent content/interface sizes, OS scaling, fallback
  and reset remain. Font family selection never changes the two size preferences.
  Settings remain device-local; Rust task rules/formats, FFI and sync scope are unchanged.
- **Resources/native boundaries:** pinned original regular/bold/italic/bold-italic faces
  and OFL text; private Pango font registration on Linux, shared MomentumKit CoreText
  resources on Apple, and native Compose weight/style mappings on Android. The existing
  Pango dependency is explicitly enabled at 1.56 for its application-font API (within
  the GNOME 50 distribution baseline). AsNeeded informed iOS registration/Dynamic Type;
  the requested Mono family is used rather than its proportional Atkinson family.
  App-owned Apple semantic text follows the preference; symbol-only and OS-owned
  chrome retain native typography. CI now runs `build-aux/check-fonts.py`.

| Platform/check | Actual result | Limits |
|---|---|---|
| Rust workspace excluding GTK, all features/all targets | 468 passed, 5 existing opt-in ignores, zero failures; includes CLI/FFI consumers | Initial sandbox run denied isolated CLI sockets; rerun with sockets permitted passed |
| Linux | Locked GTK check including tests; 10 typography + 2 selection unit tests pass; German gettext/completeness pass | New GTK interaction test compiles, unrun on macOS. Existing generated UI resource bundle extracts all fonts/licenses byte-identically, but fresh Blueprint compilation is unavailable (no compiler). Supported Linux UI/resource CI remains required |
| macOS | 253 MomentumKit tests pass; shipping arm64 Debug app build passes; actual app bundle has eight matching faces and two licenses | New full settings/font-panel interaction, long German/large-text and spoken VoiceOver acceptance unperformed |
| iOS | Three focused hosted UIKit/SwiftUI tests pass on disposable iOS 27 simulator; actual custom font heading/caption images inspected; shipping simulator app/share-extension build passes with matching resources | Physical-device and spoken VoiceOver/full-screen settings acceptance unperformed; broader suite has a baseline failure detailed below |
| Android | Normal Gradle Rust/FFI rebuild, 119 JVM tests, debug app/test APK builds and release lint pass (0 errors, 16 existing warnings); actual APK contains byte-identical fonts/licenses | Instrumentation compiled; isolated API37 emulator could not run even with escalation (HVF unavailable and mprotect denied), so touch/native rendering/persistence instrumentation remains unrun |
| Resource/docs/style | Font integrity, original OFL text, JSON, Rust formatting, translations, version alignment, changed Markdown targets and whitespace checks pass; workflow syntax passes with shellcheck disabled | Full actionlint still reports pre-existing SC2011 in the unchanged Android source-build step |

- **Broader iOS baseline:** all-view execution ran 118 tests with three expected
  skips; one method, `testEmptyingTodayWithImmediateArchiveAndTagGroupsKeepsTheListAlive`,
  timed out looking for “Nothing planned for today” and recorded two failure issues.
  It repeats on a focused run and with all changed iOS production sources plus the
  hosting helper temporarily restored to `00e85f4` (new font tests excluded), using
  the same disposable simulator. Feature sources were restored and the three font
  tests pass again. No unrelated empty-state code/test was changed or waived.
  Broad report: `ios/DerivedData/TestReports/views-1793717459181175000.xcresult`;
  baseline log `/tmp/momentum-fonts-ios-empty-baseline.log`; final focused report
  `ios/DerivedData/TestReports/views-1793717598264695000.xcresult`.
- **Logs/reports:** `/tmp/momentum-fonts-{rust,kit-tests,mac-build,ios-app-build}.log`,
  `/tmp/momentum-android-fonts-{red,green,normal}.log`,
  `/tmp/momentum-fonts-emulator.log`; iOS focused report
  `ios/DerivedData/TestReports/views-1793717257933677000.xcresult` and attachments.
  Typography regressions were observed red before the new registration/families and
  green after; all native tests use disposable stores/defaults. No personal task data
  or existing installed apps were changed for validation.
- **Status/next:** F-022 remains Implemented on every platform for the expanded scope;
  the automated/rendered scopes above are verified individually. Finish supported
  Linux fresh Blueprint/GTK interaction, Android device/emulator instrumentation,
  native settings/picker and full-screen localized large-text/screen-reader acceptance
  before marking the whole four-platform feature Verified. Prior unrelated deferrals
  remain untouched. Commit/push only the requested branch.


## 2026-10-27 — iOS 0.4.16 (416) available in internal TestFlight

- User requested completing TestFlight distribution in direct response to the
  pending export-compliance approval. Applied the previous release's
  `usesNonExemptEncryption=false` answer to exact existing build
  `0fa7e481-41b1-4291-a9fe-018f8540f383`; sync/encryption implementation is unchanged.
- Fresh App Store Connect readback: processing VALID, non-exempt encryption false,
  internal state IN_BETA_TESTING, external state NOT_APPLICABLE. Complete group
  lookup confirms Internal Testers access through explicit and all-builds membership.
  The intermediate READY_FOR_BETA_TESTING state transitioned to IN_BETA_TESTING on
  readback; no second upload, external review or extra tester notification was needed.
- This resolves the iOS blocker in the delivery handoff below. The existing signed
  0.4.16 (416) IPA and its source/profile/entitlement/privacy checks remain unchanged.
  Protected receipts now record the applied declaration and active testing state.
  Desktop/Android 0.4.16 publication remains verified; no public App Store release
  or fresh physical-device acceptance is claimed.

## 2026-10-27 — 0.4.16 desktop/Android delivery; iOS compliance approval pending

- **Source/publication:** immutable v0.4.16 is `9f5df12` on
  `task/desktop-updates`; no main merge was performed. The
  [full release workflow](https://github.com/dan-hart/momentum/actions/runs/40533945542)
  succeeds, including core/CLI, macOS, both development/optimized native Linux gates,
  Android packaging, notarization, authenticated updater publication, Homebrew and
  both signed hosted Flatpak checks. The failed/unpublished v0.4.15 tag is preserved.
  [Public release](https://github.com/dan-hart/momentum/releases/tag/v0.4.16).
- **Public bytes:** all fifteen entries in the downloaded SHA256SUMS manifest match.
  The actual public Mac ZIP passes updater Ed25519 authentication and embedded
  version/build/channel/key checks, Developer ID/team/runtime/entitlement policy on
  every executable slice, extracted native diagnostic launch before user stores,
  stapled-ticket validation and Gatekeeper (`Notarized Developer ID`). Apple accepted
  notarization submission `4469beb8-c9f2-4b9d-9038-d4b7216f4f7d`. Live hosted appcast
  bytes match the authenticated public feed. Controlled installer/update/relaunch UI
  and separate Intel hardware remain outside this acceptance scope (F-076/B-180).
- **Channels/Android:** independent public Homebrew cask readback matches 0.4.16 and
  the Mac ZIP digest; all three CLI formula URLs and digests match the public bytes.
  Hosted disposable Flatpak client readback reports version 0.4.16 and a trusted
  signature for both architectures. Public APK metadata is
  `com.codedbydan.momentum`, version 0.4.16, code 4016, API 37. APK/AAB remain
  explicitly unsigned as in the established channel; no store submission or new
  Android signing identity was requested. Matching source/notices/provenance are
  attached to the release. No Linux visual claim follows from the GTK test gates.
- **iOS prepared/uploaded:** optimized canonical Apple artifacts and frozen tagged
  native source produce a signed 0.4.16 (416) archive and internal-only IPA. Actual
  app/share signatures, existing distribution profiles, App Groups, privacy manifests,
  version/build and unchanged source/core hashes pass. App Store Connect build
  `0fa7e481-41b1-4291-a9fe-018f8540f383` is VALID / INTERNAL_ONLY; complete server
  membership lookup confirms the existing Internal Testers all-builds access.
- **iOS blocker/action:** internal state is MISSING_EXPORT_COMPLIANCE. Prior 0.4.14
  (415) declares `usesNonExemptEncryption=false`; sync/encryption source is unchanged.
  Automatic approval review rejected making that consequential declaration without
  explicit authorization for this build. The user has been asked to approve the same
  answer or complete it in App Store Connect; no answer was applied. Next: on explicit
  approval, set the exact build's declaration, then read back IN_BETA_TESTING and
  group access before claiming iOS availability. No public App Store release.
- **Evidence/cleanup:** protected local TestFlight storage retains the IPA and source/
  core/signature/server receipts. Temporary iOS/Developer ID test keychains are removed
  and the original search list restored. The owned demo simulator was removed after
  light/dark inspection; screenshots remain in ignored
  `ios/DerivedData/RowBackground0416`. Public downloads/logs are local
  `/tmp/momentum-0416-public-assets` and `/tmp/momentum-0416-*.log`.
  No production task data, installed app or existing simulator was modified.

## 2026-10-27 — 0.4.16 corrects the unpublished 0.4.15 localization gate

- The v0.4.15 release attempt (40533012285) correctly stopped publication when its
  translation gate found two new AppStream strings missing from the POT catalog.
  The tag is preserved. The successor 0.4.16 includes the task-background/macOS
  signing fixes and English/German release-note catalog entries; all source versions
  align at 0.4.16, Apple build 416 and Android code 4016.
- Fresh translation extraction coverage, POTFILES coverage, four translation-tool
  regressions, German `msgfmt --check`, version alignment and whitespace checks pass.
  Existing catalog formatting/wording is preserved outside the new release strings.
- Actual new Developer ID identity passes all twelve signing/loader tests in an
  isolated temporary keychain, including the positive native launch; original
  keychain search order restored. Production packaging/notarization still requires
  the exact-tag hosted workflow.
- Isolated iOS 26.5 Debug demo visual inspection shows native row fills in light
  and dark appearance with the sun/moon headings, section spacing and indentation
  retained. Screenshots: local `/tmp/momentum-rows-light.png` and
  `/tmp/momentum-rows-dark.png`. This does not establish physical-device, Linux,
  drag/selection or full accessibility acceptance. Native source matches the
  background-restoration source in the release; the shared version changes next.
- iOS archive preparation exposed inherited automatic/developer signing on the
  Swift package resource bundle. Frozen packaging now explicitly supplies manual
  distribution signing/team for all targets; an existing-keychain private-key
  access failure requires an isolated signing keychain from the protected backup.
  No new iOS certificate, profile or entitlement is requested.

## 2026-10-27 — 0.4.15 release execution preparation

- User authorized a new release on all platforms, including Developer ID issuance
  and protected GitHub Actions signing configuration. Apple issued the certificate
  through the Account Holder session; its public key matches the existing protected
  Momentum private key. The encrypted PKCS#12 and password are configured as Actions
  secrets. No private material is committed and no existing certificate was revoked.
- The unpublished 0.4.15 patch now includes F-071/B-181 background restoration and
  the pending B-180 macOS signing correction. The release date is October 27.
  iOS uses the existing internal TestFlight channel with a build-only override of
  416; canonical source build 415 remains aligned with the shared 0.4.15 formula.
  Android uses the existing explicitly unsigned GitHub artifact channel.
- Previous macOS branch CI 40007881745 failed the loader fixture's implicit ad-hoc
  runtime assumption. The fixture now explicitly enables Apple's library-validation
  signing flag for both negative and positive cases; production signing policy is
  unchanged. Fresh native release-script tests: 15 pass, including rejected ad-hoc
  and successful existing certificate-signed launch. Release-channel tests: 23 pass;
  Sparkle tests: 16 pass, one native CryptoKit case skipped in that Python invocation.
  Required real Nearby Swift bridge pairing/bidirectional refresh: one pass.
  Version alignment and whitespace checks pass. Hosted exact-revision gates,
  Developer ID packaging/notarization and published channel readback remain required.

## 2026-10-27 — Restore native task row backgrounds (F-071 / B-181)

- User requested backgrounds back with the new spacing and section layout retained.
  Removed only the conditional iOS task-row clear fill and the Linux day-period
  transparent background override. Existing section spacing, row margins, sun/moon
  headings, period/subtask indentation and separator suppression are retained.
- macOS and Android source already retains native backgrounds; no change required.
  No shared core, FFI, strings, settings or task behavior changed. The F-071 design
  now explicitly distinguishes native fills from additional tinted cards.
- Evidence: automated GTK 4.24.1 stylesheet parsing passes without errors and
  `git diff --check` passes in dirty `c8f0e73`. Review of the two presentation edits
  confirms that only fill suppression was removed. Cosmetic-only change: no new
  logic tests. The production iOS Debug simulator build passes with signing off
  using the documented `build-env.py xcodebuild` wrapper and fresh DerivedData at
  `/tmp/momentum-row-background-build`; log: `/tmp/momentum-row-background-build.log`.
  Initial sandboxed package resolution failed on inaccessible Xcode caches; the
  authorized retry outside the sandbox passed. Relative Markdown file targets in
  all four changed documents resolve.
- Status: iOS/Linux Implemented. Native light/dark appearance, selection/drag,
  accessibility and supported Linux runtime acceptance remain outstanding; a Mac
  stylesheet parse does not establish Linux native verification. No installation,
  commit, push or release requested.

## 2026-10-26 — Mac app-settings sync enabled and verified

- Follow-up live inspection of `/Applications/Momentum.app` found working
  Nextcloud task sync and HTTP 200 from the saved server's status endpoint;
  no Mac DNS/VPN reconnect was needed. App-settings sync was Off.
- User explicitly requested enabling app-settings sync and selected Use synced
  settings at the first-exchange review. Applied that choice through native
  Settings. Live readback showed App settings are up to date, Last settings sync
  0 sec and Nextcloud Last synced just now, with the initial review cleared.
- Tasks & Planning independently confirmed Group By Tag and Sort By Created
  after adoption. This records installed-app configuration and live exchange
  evidence, not a new app implementation or a broader platform acceptance pass.
  Repository changes are documentation-only; the user subsequently requested
  commit/push of this handoff and the iOS troubleshooting guidance.

## 2026-10-26 — iOS Nextcloud DNS incident recovered (F-025/F-075)

- Physical iPhone 17 Pro Max, iOS 27.2 (24B119), installed Momentum 0.4.14
  build 415: task sync and the independent app-settings channel failed with
  `failed to lookup address information: nodename nor servname provided, or not
  known`. Four task changes remained pending; the previous successful sync was
  October 25. The production read-only connection probe reproduced the error.
- The same saved server's `/status.php` failed in Safari on the phone, while an
  unauthenticated request from the Mac returned HTTP 200. Tailscale 1.104.2 showed
  Connected and Use Tailscale DNS enabled. This isolated the observed failure to
  the phone's DNS/VPN path; the underlying reason for the stalled resolver is
  unproven. No Momentum-specific transport defect was reproduced.
- With explicit user approval, disconnected and reconnected the existing phone
  Tailscale VPN. Safari then loaded the Nextcloud status response. Reopened
  Momentum and retried its connection probe; live Sync-screen readback at 18:40
  America/Chicago showed Last Successful Sync October 26 at 18:39, Pending
  Changes 0, and App settings are up to date with a fresh settings-sync timestamp
  and no settings error. This verifies recovery of this installed-device incident,
  not every F-025/F-075 acceptance criterion or a permanent Tailscale fix.
- App source at checkout d06a561 remained unchanged; repository edits contain only
  this handoff and the iOS README troubleshooting guidance. Before recovery,
  `cargo test -p momentum-sync --lib` passed 81 tests with two ignored benchmarks
  outside the sandbox (loopback listeners are blocked inside it). The iOS fast
  lane refused stale/unprepared artifacts; native builds/simulator tests were
  unavailable because full Xcode was absent. No app code, credentials, server
  address, encryption, sync folder, format, or provider selection was changed.
- Private screenshots/device inventories remain outside Git. No build distribution
  or release was requested.
  If the DNS failure returns, compare Safari and the connection probe again before
  treating it as a Momentum regression. See [iOS guidance](../ios/README.md#nextcloud-sync).

## 2026-10-23 — B-180 signing pipeline correction and 0.4.15 preparation

- User authorized the pipeline fix, regression tests, commit/push and next patch.
  Branch remains task/desktop-updates; main merge is not requested. Canonical
  versions advance to 0.4.15 (desktop build 415, Android code 4015); internal iOS
  needs the next remote-safe build because TestFlight already has 415 for 0.4.14.
- Live installation exposed a release acceptance gap: 0.4.14 signatures and archive
  authentication pass, but dyld rejects Sparkle under ad-hoc hardened runtime.
  The user-approved local development-signature repair opens; it is not a public
  release fix. B-180 supersedes any inference of launch safety from earlier gates.
- Public packaging now requires Developer ID and notarization, explicitly signs
  nested code, inspects policy on every universal slice, rejects debug/library-
  validation exceptions and exercises the extracted final ZIP before publication.
  The diagnostic exits before user preferences, task stores, workers or permissions.
  Standalone mo preserves the exact signed payload already included in the app.
- Fifteen regressions pass locally with actual macOS dyld/codesign fixtures and an
  explicitly selected existing development identity for the positive loader case.
  Missing guard, credential, notarization and cleanup behavior produced observed
  failures before fixes. Review caught optional notary and short-circuit cleanup;
  both fixed, plus per-slice policy enforcement. Second review has no must-fix issue.
- User explicitly approved dedicated Developer ID issuance and protected Actions
  signing/notary setup. Existing momentum-provisioning profile notarization access
  verified and approved secrets configured without printing values. Apple rejected
  issuance via administrator API as Account Holder-only; Firefox is at the user
  sign-in handoff. No existing certificate is revoked; all private material stays
  outside Git. Actual certificate/notary/archive/channel evidence remains pending.
- Follow-up local verification: all 34 Mac script tests pass, including the real
  signing fixture; 17 Sparkle and 23 release-channel tests pass. Optimized Rust
  artifacts built for both Mac architectures and all installed iOS targets. The
  arm64 Release app compiles successfully without distribution signing; the real
  Nearby Swift bridge test pairs and refreshes tasks in both directions. Workflow
  YAML, shell syntax, version alignment, translation coverage and diff checks pass.
  No production certificate-signed app or notarized archive is claimed yet.



## 2026-10-23 — 0.4.14 tagged delivery evidence (F-076, B-177, B-178)

- Immutable product tag v0.4.14 points to 18d9f8c on task/desktop-updates;
  implementation 6540f80 and patch metadata were pushed and read back. Main is
  unchanged. All 838 indexed files passed exact known-credential/private-seed and
  provider/private-key-pattern scans; committed trees match their audit receipts.
- Required release run [39992412230](https://github.com/dan-hart/momentum/actions/runs/39992412230)
  passed version, translation, formatting, core/CLI, 250 MomentumKit tests and Mac
  build, plus development/optimized native Linux gates on both architectures.
  Attempt 1 caught B-179; both optimized gates passed unchanged in attempt 2.
  Both signed repository exports and all platform packaging jobs also passed.
  Final workflow outcome is success, including authenticated feed deployment,
  Homebrew publication and both signed hosted Flatpak checks. Independent live
  Homebrew formula/cask readback exactly matches 0.4.14 and verified asset digests.
- Android branch run 39992412716 passed build/JVM tests/release lint after retrying
  a corrupt NDK download that failed before project compilation. Release packaging
  separately uses a clean committed-source snapshot and matching source artifacts.
- Internal TestFlight 0.4.14 (415), build 0a920d33-5339-4bcc-8a19-4bbf4fc65af6,
  is VALID / INTERNAL_ONLY / IN_BETA_TESTING. Complete server membership readback
  confirms Internal Testers access and exact English test notes. Exported app/share
  extension signatures, certificate, profile, App Group entitlements, privacy
  manifests, version/build and sound assets passed actual IPA verification.
- Optimized Apple core built all installed macOS/device/simulator targets from the
  tagged inputs. 248 native source/resource files and eleven generated artifacts
  matched the frozen packaging copy. Build logs contained no inherited credential
  values. Temporary signing keychain/password removed; original search list restored.
  Protected IPA/provenance/server receipts remain outside Git in private storage.
- Public [v0.4.14 assets](https://github.com/dan-hart/momentum/releases/tag/v0.4.14)
  independently passed all fifteen SHA-256 entries. Mac app, CLI and relaunch helper
  are arm64/x86_64 and their actual signatures verify. CryptoKit authenticated the
  production Ed25519 archive signature, embedded metadata/key and exact live HTTPS
  appcast bytes. Public Mac/Android files match independently audited candidates.
- Public asset/archive scans checked 20,863 files/members with zero known inherited
  credential or private updater-seed matches. Separate retained iOS scan checked
  118 files/members with zero matches. Android provenance binds version code 4014,
  both ABIs and fresh source archive to 18d9f8c; existing unsigned channel retained.
- Independent isolated Linux public readback verifies trusted signatures and 0.4.14
  for both stable refs: x86_64 6cb0824be5d1e80c3fa58cc9f642c25f7b11b891f0a0fafb0b377b2060db6c3f;
  aarch64 45c543ab2f5a2fd50d1a754844104c2ea3f9a3260ee4fd1d47e0d51fa6b9c223.
  Full trusted primary fingerprint matches the configured release identity. The
  disposable remote never touched installed app data; VM restored to Stopped.
- Native update installation/relaunch acceptance, physical-device interactions,
  notarization and Android signing retain their existing verification boundaries;
  successful publication does not establish these interaction checks.





## 2026-10-23 — 0.4.14 release preparation

- Implementation commit 6540f80 is pushed to task/desktop-updates and read back from
  the remote. All 838 indexed files passed known-secret/provider/private-key scans;
  the committed tree exactly matches the scanned tree. No private signing material
  or exposed shell credential is present in source control.
- Canonical versions advance to 0.4.14 (derived desktop build 414, Android code 4014).
  Internal iOS packaging uses remote-safe build 415 because 414 already exists.
  Release notes and AppStream English/German descriptions cover desktop updates and
  Apple build credential isolation. Existing Android artifacts remain unsigned;
  no Google Play/F-Droid/public App Store submission is requested.
- Publication will use the exact immutable product tag, required release gates,
  signed Flatpak repositories, Homebrew, new authenticated Sparkle archive/feed,
  and separate internal TestFlight delivery. Main remains unchanged.


## 2026-10-23 — Desktop updater/security publication and 0.4.14 authorization

- Dan explicitly authorized committing/pushing the desktop updater and build-security
  work, then the next patch release on all existing channels. The source branch is
  task/desktop-updates; main merge is not requested in this release instruction.
- Preflight confirms the dedicated production Sparkle identity was missing. The
  release now has a dedicated scoped Keychain identity and protected off-repository
  recovery seed; matching public key/Actions secret configured and independently
  verified. No private key is included in source, Git, app metadata, or documentation.
  The immutable public archive/feed gates verify actual use during publication.
- Source publication is gated by an exact staged-tree credential scan, private-key/
  provider-pattern scan, passing regression checks and remote commit readback.
  All prior local implementation/review/native evidence remains scoped below.
- Nearby release validation exposed a missing explicit test opt-in in the new build
  allowlist. The focused regression failed before adding that single known control
  and passes afterward; unrelated credentials remain excluded. The opt-in real-node
  check passed before tagging: one actual two-node test in 12.743 seconds.


## 2026-10-23 — B-178 Apple build credential exposure root cause and fix (local)

- User requested investigation and root-cause correction after an unrelated API
  key appeared in Xcode output. Existing updater changes on task/desktop-updates
  remain intact; no commit/push or remote authentication changes are authorized.
- Confirmed the exact inherited key is configured by the interactive shell. A clean
  interactive shell introduces it, while a clean noninteractive login shell does
  not. Only booleans/configuration line references were inspected; no key value was
  echoed during investigation. The API key has no role in Momentum builds.
- Confirmed Xcode's environment dump as the logging boundary. A disposable native
  project using fake sentinels reproduces scheme leakage both with/without a
  settings target. The supported CLI suppression flag and generated target phase
  flags are distinct; the raw scheme boundary is documented honestly.
- Added explicit allowlist exec launcher, guarded packaging/shared-core/iOS runner/
  CI/README commands, generated phase suppression, owner-only text logs. Review
  caught legacy lock-marker bypass; unconditional clean entry plus locked internal
  implementation fixes it. The original implementation body is unchanged apart
  from guarded nested XCFramework packaging. iOS freshness includes new build files.
- Six environment tests and thirteen iOS runner tests pass. Observed failures before
  fixes show real credential-variable inheritance (fake values) and lock-marker
  bypass; fixes turn those tests green. Canonical signed Debug build through the
  launcher succeeded with a credential-bearing parent; the key and sentinel were
  both absent from the protected log. Generated Mac/iOS phase logging flags checked.
  The final canonical signed Debug repeat after unconditional lock-entry refactor
  also passed: parent credential present=true, credential in log=false, sentinel in
  log=false, environment dump=false, text log mode=0600. Receipt retained privately.
  The audit also
  found credential bytes in generated Xcode caches; three remaining generated logs
  were scrubbed and two contaminated build-cache directories cleared. These were
  disposable local build outputs; installed applications and source were preserved.
- Independent security review finds no blockers to the documented guarded paths.
  Required signing/toolchain settings are preserved. Raw unwrapped xcodebuild or
  Xcode launched from a credential-bearing shell still needs a clean parent or the
  documented launcher; the tool cannot clean its parent environment. Global shell
  auth remains intact. Private log/cache cleanup and rotation remain distinct from
  source control; no credential was committed or pushed.


## 2026-10-23 — F-076/B-177 channel-aware desktop updates (local)

- **Authority/source:** Dan approved macOS/Linux channel-aware updates including
  Sparkle, behavioral unit tests and adversarial review. Work starts from clean
  `e3d2bf0` on local `task/desktop-updates`; no commit, push, release, remote key
  configuration or personal app replacement is authorized/performed in this change.
- **Implementation:** searchable desktop Updates settings and global discovery;
  local default-off automatic checks; exact Homebrew cask ownership and verified
  installation; pinned app-only Sparkle 2.10.0 for direct packaged Release builds;
  bounded signed terminate-first relaunch helper and editing/sync guards. Linux
  native Software check route plus explicitly continuing Flatpak UpdateMonitor,
  parented consent, operation status/cancel and accurate quit/reopen guidance.
  No updater in iOS/Android; iOS category enumeration explicitly filters desktop
  Updates. Shared Rust change is offline directory metadata only; bindings regenerated
  through canonical tooling. Task/sync/backup formats unchanged.
- **Release infrastructure:** public/private Ed25519 configuration gates, checksum-
  pinned tools, exact final archive signing and independent CryptoKit verification,
  embedded version/build/public-key/channel binding, immutable public files before
  upload, scoped feed/key publication and trusted-key/version continuity, final Pages
  readback. Missing keys deliberately fail future releases. Older pre-updater tags
  require their original workflow. [UPDATES.md](UPDATES.md) records setup and limits.
- **Review:** independent adversarial review found and re-reviewed fixes for owner-
  lookup fallthrough, subprocess descendant cancellation, false upgrade success,
  old/new CLI-service overlap, portal delay/parenting/consent/stale state, immutable
  archive retries and explicit workflow-test dependencies. Revised review reports no
  remaining actionable blocker. These draft defects are retained under B-177.
- **Verified so far (dirty worktree):** shared Rust/CLI workspace 468 passing tests;
  desktop-only discovery regression red/green; canonical Apple core/bindings build;
  16 Sparkle/release-policy tests including actual official sign_update + CryptoKit
  interoperability with RFC fixture keys; existing release-channel 23 tests;
  entire MomentumKit suite 250 tests in 51 suites, final focused updater/discovery
  retest 21 tests; canonical signed Debug app/helper build and deep/strict signature
  verification pass. Helper smoke rejects invalid/exited PIDs and registers READY
  only while a live fixture PID exists; no fixture launches the real app. Native
  Linux final full headless harness passes 128 app tests (including seven updater
  policy cases), plus its workspace consumers. A final copied-source mtime was
  touched to force Cargo to rebuild and prove the latest lifecycle case ran.
  Gettext/POTFILES/German checks, version alignment, YAML parsing, package-scoped
  rustfmt, diff whitespace and Apple feature-localization regressions pass.
- **Limitations:** production Sparkle keys/feed are not configured or published.
  Controlled signed upgrade/relaunch and Flatpak portal consent/system Software
  routing need native acceptance; model tests/builds do not verify those operations.
  Source/demo self-update is disabled by design. Linux portal polling is host scheduled
  (normally around 30 minutes), so manual immediate checking opens native Software.
  No new UI tests added. iOS/Android updater intentionally Not applicable.
  Opt-in nearby-device and ignored benchmark tests were not newly invoked because
  this change does not touch synchronization behavior. Accessibility/live portal/
  actual install-relaunch acceptance is not inferred from the passing builds.
  The previously stopped isolated Linux VM was started solely for these tests and
  is stopped again at handoff; no personal Linux installation was updated.
- **Log hygiene:** Xcode producer echoed an inherited unrelated credential into a
  private local build log. Sensitive values were redacted and log permissions
  restricted; subsequent builds use a minimal environment. No credential entered
  repository files or publication.


## 2026-10-23 — F-075 patch release 0.4.13 and main integration

- User authorized a patch release across all four platforms, followed by merging
  `task/native-experience-overhaul` into `main`. This supersedes the preceding
  commit/push-only boundary for release and integration work.
- Versions advance together to **0.4.13**. The release notes describe the nine client
  improvements and explicit optimized-collection upgrade; server administration and
  the proposed speed multiplier remain outside the verified scope.
- Required real-Mac `NearbySyncTests` passed before tagging (one isolated native
  bridge test). Existing branch source gates and current release/version/localization
  checks are retained. The immutable tag workflow will run its own exact-source gates.
- Delivery uses existing channels: macOS/Homebrew, both signed personal Flatpak
  architectures, Android GitHub APK/AAB/source artifacts, and iOS internal TestFlight.
  No Google Play/F-Droid/public App Store submission is implied. The iOS archive uses
  the current server-safe build number with verified app/Share App Group signing.
- Immutable `v0.4.13` product source is `11b93f3d5e518186f22e12e49ebaa7d1b655fa0d`.
  [Release workflow](https://github.com/dan-hart/momentum/actions/runs/39971200518)
  passes every required tag test gate, including all four Linux configurations and
  the macOS core/bindings/unit/app/localization gate. [Momentum 0.4.13](https://github.com/dan-hart/momentum/releases/tag/v0.4.13)
  publishes all desktop/CLI/Android artifacts; all **13** public file checksums match
  both SHA256SUMS.txt and the exact-tag workflow artifacts. Android provenance records
  commit `11b93f3` and versionCode **4013**; APK/AAB are explicitly unsigned under the
  existing configuration. No store signing identity or enrollment was created.
- Homebrew's public formula/cask point to 0.4.13 with matching asset digests. Independent
  Linux-VM readback pulls both public stable Flatpak refs at **0.4.13** and verifies
  signatures against `07BA47734E3A0B72D20267940D8E046EFEEF00F0`:
  x86_64 `ec4e10f8c0eebddf9186b21d6705620da9db9d6326bae5fb41eacf259ad9c31e`,
  aarch64 `16d1a80b9feaca0238fc4ad0cddb12bc1e68205c0389f795b00336049768261d`.
  The universal Mac app and bundled mo have both architectures, valid deep signatures,
  and version 0.4.13; the downloaded ARM Linux mo starts and reports 0.4.13 without
  creating a task store. Mac signing retains the configured ad-hoc/non-notarized
  fallback. Physical installation/interaction remains a separate acceptance scope.
- iOS **0.4.13 (414)** is `VALID`, `INTERNAL_ONLY` and `IN_BETA_TESTING` in the existing
  Internal Testers group. Exact server-side version, complete group membership and
  en-US What to Test notes are read back. Apple build
  `b602c621-47e5-4ecc-8a61-425850bcc6c0`; [TestFlight](https://appstoreconnect.apple.com/apps/6821523171/testflight).
  The signed Release archive/IPA verifies both bundle identifiers, distribution
  identity/profiles, App Group entitlements, privacy manifests and sound masters.
  All 243 native source/resource files and 11 generated core artifacts match the
  frozen source. IPA SHA-256: `5483943b6833b9cd3f028cc45d5c4c614623b7eb09f4ce56efc908bf7c3cdf3a`.
- The old private signing keychain did not accept its saved password. Reusing the
  existing protected distribution backup in a temporary isolated keychain resolved
  signing without changing the identity, profiles or product source. That temporary
  keychain/password were removed after verified export; other user keychains remain.
  Protected IPA/server/provenance receipts are retained under the existing private
  `Momentum-TestFlight/0.4.13-414/` release directory. Build-level export classification
  follows the standard-algorithm/internal-only scope; no source-wide exemption flag,
  explicit tester notification, external beta or public App Store submission added.
- The complete release workflow succeeds, including required Homebrew publication and
  hosted Flatpak deployment/readback. Main integration uses a fast-forward of the
  approved feature branch after these gates; the product tag remains immutable.
  This final handoff changes documentation only. The isolated readback VM is stopped
  after verification; no personal task data is accessed by the artifact/channel checks.
- Supplemental dependency audit found an earlier root `cargo fmt --all` had also
  reformatted the ignored local LibreSync copy. Every differing file exactly matches
  pinned v0.6.0 formatted with Momentum's `max_width=120`; no other differences were
  found. The exact pinned tree is restored and its checksum verified. The iOS private
  receipt retains the actual compiler-input archive/hash and formatting comparison;
  hosted release builders use clean pinned inputs. Use the CI package-scoped fmt
  command to avoid formatting path dependencies.


## 2026-10-23 — F-075 client sync acceleration on the native experience branch

- Scope: nine client improvements on Linux/macOS/iOS/Android, extending
  `task/native-experience-overhaul` from `0ab1aac`. The user explicitly deferred
  server-side changes, will measure the proposed 10× improvement personally, and
  authorized only commit/push. No PR, merge, tag, release, store upload or remote
  server administration is part of this change.
- Shared Rust owns scheduling policy, pooled/conditional transport, settings
  sessions, guarded engine admission, optional foreground Client Push and explicit
  optimized protocol. Native adapters own controls, consent, lifecycle, power and
  credential services. [SYNC-PERFORMANCE.md](SYNC-PERFORMANCE.md) records compatibility,
  one-way per-connection upgrade, failure recovery and intentional native differences.
- Tests began failing before implementation for connection reuse, pending/restart
  conditionals, bounded scheduling, old-record decoding and optimized restore.
  Independent adversarial reviews found and corrected B-176: unchanged optimized
  reads replacing restored data; missing copied-collection initialization witnesses;
  Android push error/provider admission; retained stopped-worker credentials.
  A misleading settings regression depended on serial request ordering; it now
  deterministically damages only task data while settings publish independently.
- Automated evidence (2026-10-23 dirty branch): shared core optimized integration
  **4 passed** covers upgrade/downgrade, failure/pending, checked copy and restore/undo
  after reopen. Optimized protocol **17 passed**, transport **18 passed** and push
  **10 passed** at their targeted gates. Full MomentumKit **235 tests/50 suites** and
  MomentumMobile **175 tests/25 suites** pass; the existing opt-in nearby package suite
  stays outside that default run. Final default and all-features/all-targets Rust
  workspace gates each pass **467 tests**, with five existing ignored checks. The
  Linux VM's actual headless native suite passes **121 GTK/app tests** plus the
  workspace checks (harness exit 0); an initial consent fixture incorrectly assumed
  a new default folder for a legacy connection and now restores its actual effective
  folder. Android passes **118 JVM tests/21 suites**, app/test APK compilation and
  lint after final Rust fixes. Its added credential-failure/consent instrumentation
  cases compile but have not run on a device. Existing iOS 27 simulator transport
  lane passes **8 tests**, with one explicitly configured hosted-server test skipped;
  this includes generated FFI, two offline clients, encryption, retry, cancellation,
  credential recovery and native LibreSync. No new UI automation suite was added.
- Final review also removed a fast password-derived fingerprint from the persisted
  baseline (current authenticated decryption/server authentication prove secret
  validity) and compiled out dependency Debug/Trace logging that could include
  WebSocket authentication frames. Targeted regressions observed RED then GREEN;
  independent focused re-review passes. Final macOS Debug app and iOS simulator app
  builds succeed against the updated native core. Localization extraction, German
  format, Rust formatting, whitespace and 190 local documentation links pass. The
  isolated Linux VM and Momentum simulator are back in their initial stopped state.
- Platform status remains Implemented until the relevant native interaction scope
  is checked. Disposable mock DAV/HTTPS/WSS tests verify transport behavior, not a
  user's Nextcloud hosting. Physical-device/suspended-OS wake timing, real-server
  acceptance, screen-reader interaction and the numerical benchmark remain separate.


## 2026-10-22 — B-172–B-175 contrast and 0.4.12 personal Flatpak release

- User requested Celebrate icon contrast on all four platforms, especially iOS,
  and a new Linux version in the personal signed Flatpak repository. The existing
  unified release pipeline also builds companion artifacts and updates required
  Homebrew; no Flathub submission or main merge is implied by the tag publication.
- B-172 corrects Apple and Linux button color pairing, preserving the selected accent,
  native action/focus semantics and reduced-motion behavior. Target is at least 4.5:1
  for both the label and icon against enabled normal/pressed (Linux also hover) fills.
  Android review then found overlapping focus/press ripple layers reduced normal
  safe pairs below 4.5:1. Celebrate now bounds native ripple opacity using resolved
  primary/onPrimary, including the older API pressed-alpha multiplier. Seven focused
  palette/ripple regressions, debug assembly and lint pass; independent continuous
  compositing measures a conservative minimum 4.5226:1 for all 20 palette/light-dark
  pairs. Wallpaper/device checks remain separate. Root source review found no further
  actionable defects.
- B-173 fixes two real release blockers rather than bypassing gates: unsupported
  Linux Settings ButtonRow subtitles and missing German compiled Settings labels.
  Before/after Blueprint compilation, 66 compiled localization checks, seven importer
  tests and 23 release-channel regressions pass. All platform version copies are
  aligned at **0.4.12**, dated 2026-10-22. Annotated tag `v0.4.12` points to
  `fc54da396d90c5ca4f13b41e500a33ab8276d8fe` on the approved feature branch.
- Apple evidence so far: full MomentumKit **233 tests/50 suites** pass, new contrast
  policy regressions pass, final Mac/iOS simulator builds pass at 0.4.12, and an
  existing in-process iOS component test passes with
  four light/dark × standard/increased renders. Exact orange is 7.153:1 normal and
  5.637:1 pressed with black ink. This adds no XCUITest suite. Linux two new pure
  contrast regressions and app/test compilation pass. The isolated GTK-on-macOS
  fixture measures 54 native resolved color pairs (nine accents × light/dark × three
  enabled states), minimum **4.8186:1**, without CSS errors; this is not Linux runtime
  acceptance. The required opt-in nearby Swift/core integration passes in 12.744s.
  Compiled app/shared German copy checks and complete catalogs pass. Hosted exact-head
  gates have now passed for the immutable tag: all four Linux build/test configurations,
  shared core, release-channel regressions, translations and macOS (233 tests, app build
  and compiled localization). Signed public Flatpak readback also passes, as recorded below.
  Initial hosted translation check caught nine new AppStream release-note keys after
  the version bump; their gettext template entries and German translations are now
  added, with extraction, catalog format and POTFILES checks passing.
- Hosted Linux runtime then exposed an obsolete existing regression expectation: after
  immediate archive it required the old empty page, although completion history now
  intentionally shows the completed-day panel. An isolated main-thread GTK reproduction
  fails at that exact assertion before the change and passes afterward. The corrected
  existing test checks no task rows, the completion title and Celebrate action, and their
  disappearance when a pending task returns. App/test compilation and formatting pass;
  the tagged Linux rerun now passes. No production behavior or test gate was changed.

- B-174 is a separate native sound-selection crash exposed after the corrected
  completion test passed. A fresh isolated GTK reproduction and LLDB backtrace identify
  synchronous ComboRow model replacement during its own selection notification.
  Deferring settings-to-model refresh to idle fixes the unchanged existing sound
  regression (all choices, previews and unknown-value preservation). All four tagged Linux
  build/test configurations now pass; this is not a test bypass or a four-platform UI suite.

- Direct isolated Ubuntu 26.04/aarch64 GTK 4.22/libadwaita 1.9 contrast measurement
  now also passes all 54 native palette/appearance/state pairs, minimum **4.8186:1**.
  Render-node fill and identical icon/label ink are measured using the unchanged
  production color policy. This is an Xvfb fixture, not physical desktop/AT acceptance.
- Existing compact-Settings regression now explicitly opens Appearance before
  measuring its relocated typography controls; scrolling requirements remain intact.
  B-175 escapes plain About heading/legal text at the native markup boundary; existing
  About regression passes without parsing warnings. An isolated GTK-on-macOS diagnostic
  passes 78 existing window regressions across sequences; two platform-specific modifier
  expectations remain Linux-only in that diagnostic; the full tagged Linux matrix now passes.
- Independent late-fix review of `588ff51..fc54da3` found no actionable defects in
  Android ripple compositing, deferred GTK model refresh, markup boundaries or test
  navigation. [Release run 39881411888](https://github.com/dan-hart/momentum/actions/runs/39881411888)
  is **successful**, including both signed exports, GitHub Release, required Homebrew
  update and explicit Pages deployment/trusted public readback.
- [Momentum 0.4.12](https://github.com/dan-hart/momentum/releases/tag/v0.4.12) was
  published at 2026-10-23 01:52 UTC (2026-10-22 locally). All 13 public asset digests
  match `SHA256SUMS.txt`, including both Flatpak bundles. A separate disposable client
  in the isolated Linux VM pulls both public stable refs at **0.4.12** and verifies
  their signatures against the unchanged trusted primary fingerprint
  `07BA47734E3A0B72D20267940D8E046EFEEF00F0`:
  x86_64 `fe1e77dbb73da597d0422ecb4b9e8967a0ab8eb124ebb3f1f3a11c697b87b39d`;
  aarch64 `0505535cf3f2c3257d156f78bea817c55172f99a38eacc2b0c6caa699325a10b`.
  Existing installations update through their personal remote; new installs use the
  [unchanged descriptor](https://dan-hart.github.io/momentum/momentum.flatpakref).
  No real task store, user Flatpak installation, Flathub submission or main merge changed.
- F-071–F-074 remain Implemented for their broader scope: release delivery and the
  recorded automated/native fixtures pass, while physical-device, wallpaper, focus,
  screen-reader and full feature interaction acceptance remain separate. This handoff
  does not promote every platform to Verified from a shared-core pass.

## 2026-10-22 — B-172 internal TestFlight contrast build 413

- **0.4.12 (413)** is available to the existing Internal Testers all-builds group:
  `VALID`, `INTERNAL_ONLY`, `IN_BETA_TESTING`, read back at 2026-10-23 00:45 UTC.
  Apple build `077ce349-ea0f-4411-b9f0-4785d18a4cd9`; exact What to Test notes match.
- Frozen product source is `588ff51536e573ae2c316f0a8188c21f15cbf28c`. Subsequent
  branch changes affect Linux gettext/regression, Android feedback and handoff docs;
  Apple production sources remain identical. The private packaging copy overrides
  build number/manual signing and omits redundant core hooks after canonical optimized
  generation. All 243 checked native files and generated artifacts match their source.
- Optimized Release archive/export and deep strict IPA verification pass: app and Share
  identifiers, distribution identity/profiles, App Group entitlements, privacy manifests
  and bundled sound parity. IPA SHA-256:
  `16779655f59503fc43f889aeab33ac220245f7c795a1461f37b2a17c0ba291ad`.
  Private artifacts and final verification receipt are retained under
  `~/Library/Developer/Momentum-TestFlight/0.4.12-413/`. No explicit notification,
  external beta distribution or public App Store release was requested by this upload.
  Physical-device installation and accessibility acceptance remain unverified.

## 2026-10-22 — F-059 internal TestFlight feature build 412

- User authorized a new iOS TestFlight build of `task/native-experience-overhaul`.
  Uploaded **0.4.11 (412)** from product source `3b7d44bf5758566ddb69efc8d643683740f4b6ed`,
  including F-071–F-074 and the larger Celebrate button/effect refinement.
  No main merge, tag, public App Store release, or other-platform release occurred.
- An isolated committed-source packaging copy overrides only the build number and
  existing manual signing settings. The canonical optimized core producer succeeds
  for both Mac architectures, iOS device and both simulator architectures; generated
  FFI source/artifacts are copied unchanged with matching hashes. Redundant producer
  hooks are omitted only in the private packaging project. All 189 checked native
  source/resource files match the source commit. The development version remains unchanged.
- Signed Release archive and internal-only IPA export pass. Deep/strict signature,
  actual distribution certificate, both exact bundle IDs, Momentum display names,
  0.4.11/412, App Store profiles, signed App Group entitlements, privacy manifests,
  and the new Little Lift resource parity pass for app and share extension. The
  original existing signing keychain unlocked with its matching protected password;
  no certificates, profiles or access permissions changed.
- Apple build `d78962f8-1137-43b1-a1a9-052189290530` is **VALID**, **INTERNAL_ONLY** and
  **IN_BETA_TESTING**. Complete server-side group lookup confirms **Internal Testers**
  with existing all-build access; its existing tester has installed-test access.
  Exact en-US What to Test notes are read back. Build-only export compliance matches
  build 411 and the unchanged sync/encryption implementation; no source-wide flag added.
  Existing automatic notifications remain enabled; no explicit notification sent.
- Private IPA and sanitized provenance/server receipts are retained under
  `~/Library/Developer/Momentum-TestFlight/0.4.11-412/`. IPA SHA-256:
  `78a8b620404dbaf36a424a5d4a308c0033ad5c26547f043033db19986357e151`.
  [TestFlight app record](https://appstoreconnect.apple.com/apps/6821523171/testflight).
  Notes were drafted locally after automatic review blocked external drafting.
- This verifies internal delivery, not physical-device acceptance of the new UI.
  Install/update through TestFlight and check iPhone/iPad layout, settings discovery,
  hidden-period hints, sounds, Reduce Motion, larger text, German, VoiceOver and sharing.
  F-071–F-074 retain their independently documented implementation/acceptance limits.

## 2026-10-22 — F-073 celebration refinement

- User requested a clearer Celebrate button and a larger, more playful effect on
  all four platforms. Native filled, rounded buttons gain a decorative sparkle/star
  icon; colorful confetti, star particles and a halo play only after activation.
  Effects remain brief, decorative and independent of completion sounds. Overlay
  drawing avoids layout jumps; reduced motion keeps a static flourish.
- **Review:** independent source review caught an unavailable Android extended icon;
  the implementation now uses the existing core Star. Apple burst geometry was
  moved above the CTA to fit native list rows. Apple effects reset when switching
  completion contexts, and a named accessibility action supplements the native button.
  No eligibility or task-data changes.
- **Evidence:** follow-up dirty worktree from `94bd8d2`: GTK app/test sources compile,
  app builds, and the existing empty-message regression passes. Full MomentumKit
  **230 tests/49 suites** pass, followed by **9 affected tests/4 suites** after
  native accessibility/lifecycle adjustments. Android **116 JVM tests**, debug APK, lintDebug (zero
  errors), and existing instrumentation source compilation pass. Final Mac and generic
  iOS Simulator (arm64/x86_64) builds pass with accessibility/lifecycle adjustments.
  In an isolated Mac demo (sync off), the filled button and full star/confetti/halo
  burst are visible inside the completion row without shifting surrounding content.
  Native Linux/mobile visual/device checks and all-platform reduced-motion and
  screen-reader acceptance remain outstanding. Mac AX inspection still presents a
  combined completion row; the named action needs actual VoiceOver verification.
  No new rendered UI tests were added. The final Mac app was restarted from
  `/private/tmp/momentum-macos-overhaul/Build/Products/Debug/Momentum.app`; the new
  process and existing-task Today view were checked without changing user tasks.

## 2026-10-22 — F-071–F-074 native experience overhaul

- **Authority/revision:** user approved the combined designs and implementation on
  Linux, macOS, iOS and Android, adversarial review, unit tests, and commit/push to
  `task/native-experience-overhaul` (renamed locally and published from the prior
  `3b17d16` head). No PR, merge, tag or release requested. Evidence below is the
  final dirty worktree unless a narrower check is stated. Designs live under
  [superpowers/specs](superpowers/specs/2026-10-22-settings-discovery-about-design.md),
  with the [execution plan](superpowers/plans/2026-10-22-native-experience-overhaul.md).
- **Task views:** F-071 replaces the originally approved lines with native sun/moon
  headings, whitespace and indentation only in Today/Morning & Night. A centered
  conditional footer counts hidden unfinished Morning/Evening root families and
  opens the appropriate destination; overdue tasks remain visible. Rust provides
  atomic listing/day-status queries so native clients do not infer completion from
  a filtered empty list. F-073 adds 100 English/German messages, scoped/time-aware
  eligibility, stable per-visit selection without immediate repeats, day rollover,
  a local default-on opt-out and explicit brief celebration with reduced-motion
  alternatives. Static copy remains truthful with hidden work or stale done rows.
- **Settings/About:** F-072 adds eight conceptual categories, native Settings search,
  separate Settings results in task search and exact native routes. Existing values,
  controls, consent, sync/bootstrap/folder-copy/retry and backup flows are preserved.
  macOS uses a Settings sidebar; iOS adapts compact navigation to an iPad split view;
  Android uses Compose category/detail pages; GTK uses named AdwPreferencesPages
  and native built-in search. Rich About content uses real app details, project links,
  developer/values, sanitized copy and offline legal notices. Linux retains native
  AdwAboutDialog. Device-local controls remain outside settings sync/transfer.
- **Sounds:** F-074 adds ten original 0.22–0.43-second quiet resonator masters, explicit
  candidate audition before selection even with automatic feedback off, bounded
  local 35% default gain, single-clip replacement/cancellation, and native mute policy.
  Legacy ten choices/assets and opaque future IDs remain readable/round-trippable;
  fresh default is Little Lift. Generator, provenance, licenses and identical native
  copies are included. B-168 records reported loudness versus measured/source proof;
  perceived loudness on physical output devices remains a listening check.
- **Adversarial review/fixes:** B-169 fixes cross-context completion evidence and
  overdue period membership, with four additional Rust regressions (three failed
  before the fix). Native review fixed Android archived-period navigation, competing/
  missing Settings anchors and audition exception/cancellation handling; Apple
  retained-view reselection, stale completed-row claims and route/query fallback.
  GTK review fixed unknown/legacy sound labels, inactive-provider explanations,
  missing background-sync discovery, time-boundary refresh and preview cancellation.
  Reviewers approved the resulting source/spec/quality and meaningful unit coverage.
  A live Mac check additionally found narrow search-row hit areas; these were widened
  and row-center activation was rechecked successfully. Footer actions were separated
  into individual native rows to avoid combining two navigation actions.
- **Automated evidence:** final Rust workspace all-features/all-targets excluding
  GTK: **414 passed, zero failures, five existing opt-in ignores**. Final full
  MomentumKit: **230 tests/49 suites passed**. Portable MomentumMobile: **170 tests**
  passed. Android: **116 JVM tests**, debug APK, lintDebug and existing instrumentation
  source compilation pass with regenerated reviewed native libraries. GTK consumer
  and existing tests compile; three pure native regressions (message stability,
  bounded gain and discovery contracts) pass. No new rendered UI suites were added
  or run; existing sound UI assertions were adapted to the changed contract. Existing
  iOS rendered-test sources compile with build-for-testing; no rendered tests ran.
- **Build/resource evidence:** reviewed macOS Debug and generic iOS Simulator builds
  pass, with subsequent narrow search hit-area/footer changes checked in the final
  builds referenced below. Native GTK app build, Blueprint resource/schema checks,
  all twenty sound master parity/level/endpoint checks, EN/DE catalogs and source
  formatting/diff checks pass. The built-Mac German localization verifier passes.
- **Native inspection/limits:** isolated Mac QA used a separate application ID,
  demo data and disabled sync. Settings categories, search-to-volume highlighting,
  rich About content, global Settings discovery/activation, preserved task query and
  hidden Morning/Evening counts were observed. The final native rows independently
  activated Morning and Tonight; finishing the single demo Morning task showed a
  scoped encouraging completion message while Today still contained unfinished work.
  The demo task was reopened after inspection. Preview did not enable automatic
  sound or change the selected candidate. This is scoped inspection, not full
  VoiceOver/large-text/rotation/animation/listening acceptance. GTK launched with
  isolated demo data/in-memory preferences on macOS; this is not Linux runtime
  validation. Linux runtime, mobile device interaction, TalkBack/VoiceOver, long
  German/large-text layouts, iPad rotation and device listening remain unverified.
  Platform ledgers therefore stay **Implemented**, with exact tested scope above.
- **Evidence paths:** `/private/tmp/momentum-overhaul-{workspace-final,kit-full-final,gtk-check,gtk-build,gtk-units-final,gtk-volume,gtk-discovery,blueprint,localization-check}.log`;
  `/tmp/android-accepted-proof.log`; `/tmp/momentum-apple-acceptance.log` (42 affected
  tests), `/tmp/momentum-{macos,ios}-separate-footer.log` (final builds),
  `/tmp/momentum-ios-adaptive.log`, `/tmp/momentum-apple-localization.log`; `/tmp/momentum-mobile-final.log`;
  `/tmp/momentum-ios-existing-tests-compile.log` (compile only).
  Final publication/head readback is reported in the chat handoff.

## 2026-10-22 — B-167 simplified Linux task entry

- User requested the Linux task-entry prompt match macOS's simple “Add a task”.
  Source already had a short placeholder, but tooltips/accessibility descriptions
  still exposed tag and hour/minute examples. Both main and floating quick-add
  now use the existing localized simple label without examples. Parsing is unchanged.
- Local changes on renamed/published `task/native-experience-overhaul`, based on
  `3b17d16`. Existing proposed overhaul specifications remain separate pending
  design approval. No commit/push of this copy correction yet.
- Source, EN/DE catalog and formatting checks cover this copy-only change; no new
  tests or app rebuild required. Linux runtime visual/accessibility acceptance is
  unavailable on this macOS host, so status is Implemented, not Verified.

## 2026-10-22 — F-071 adversarial review and unit-test follow-up

- **Authority/revision:** user requested a dedicated branch commit/push, adversarial
  review with fixes, and unit coverage without platform UI tests. Initial feature
  commit `6f2bfb4` is published to `origin/task/day-period-sections`. This follow-up
  is reviewed against that commit; no PR, merge, tag or release was requested.
- **Findings/fixes:** B-165 reproduces a hidden day-period neighbor intercepting
  nudge/reorder operations. Listing and ordering now share visible root membership;
  undo retains full stored order. B-166 is the Android source-confirmed startup
  failure path where a portable native-write error prevented a readable local choice
  from being applied. Device-local preferences now apply before those writes and
  independently survive their failure. Independent follow-up reviews approve both.
- **Unit scope:** add table-driven nudge/reorder/undo and separator-boundary Rust
  regressions; compare full preferences, portable bytes, pending operations and sync
  status across the narrow setter and portable updates. Swift/Kotlin exercise empty
  and maximum-index calls through generated bindings. Strengthen Swift selection
  fixtures against silent success and Android export checks against both key spellings.
  A nonrendering Android repository fault/retry regression is compiled, with device
  execution unavailable. Keep existing hostless state/worker and nonrendering model
  persistence tests. Remove only F-071's rendered GTK, Compose and iOS view tests;
  unrelated existing UI tests and historical evidence below remain unchanged.
- **Verification:** final Rust workspace all-features/all-targets excluding GTK:
  403 passed, zero failures, five existing opt-in ignores; core alone: 212 passed,
  two ignores. Both ordering regressions failed before the fix. MomentumKit:
  208 hostless tests; portable MomentumMobile: 170 tests; Android host JVM:
  102 tests, all passing. GTK consumer/tests compile. Regenerated Apple artifacts
  and Android host/both ABI libraries include the final core fix. Android debug app,
  instrumentation APK compilation and lintDebug pass; the latter uses those fresh
  native artifacts rather than rebuilding them a second time. The new Android
  fault/retry repository regression is compiled but remains device-unexecuted.
  No UI tests are run for this follow-up; native interaction and prior device
  deferrals remain explicit rather than requiring new platform UI suites.
- **Evidence:** `/private/tmp/momentum-core-review-{red,green,all-unsandboxed}.log`
  and `/private/tmp/momentum-day-period-review-{workspace,kit-final,mobile-final,gtk-final,android-final}.log`.
  Formatting, localization/schema checks, changed documentation targets and diff
  whitespace pass. Follow-up publication readback is recorded in the chat handoff;
  the prior feature commit remains in history without rewriting the branch.

## 2026-10-22 — F-071 day-period sections

- **Authority/revision:** user approved the [design](superpowers/specs/2026-10-22-day-period-sections-design.md)
  and implementation on Linux, macOS, iOS and Android. Local branch
  `task/day-period-sections`, dirty worktree based on `f9637e2`; no commit, push or
  release requested. The initial checkout had no tracked edits.
- **Scope:** shared Today filtering and conditional Morning → Today → Evening
  separator policy, native EN/DE visibility controls and separator rendering.
  The default-on preference stays device-local and outside settings transfer/sync.
  Today's hidden families remain available in slot destinations; overdue tasks stay
  visible in Today. Task data, sidebar membership and task-wide summaries are preserved.
- **Shared verification:** `cargo test --workspace --exclude momentum --all-features
  --all-targets` passes: 399 tests, zero failures, five existing opt-in ignores. The
  first sandboxed core run could not bind local socket fixtures; the socket-enabled
  workspace rerun passes, including all 208 core tests. GTK consumer/tests compile
  after the final selection fix. Shared separator combinations, filtering under all
  grouping modes, completed families, overdue retention and unaffected sidebar/counts
  are covered. Spec and quality reviews caught and corrected GTK hidden selection
  retention; both reviewers approved the fix. Native Linux display/accessibility
  acceptance remains unavailable on this Mac.
- **Apple:** 207 MomentumKit and 170 portable MomentumMobile tests pass. Shipping
  macOS arm64 Debug and iOS simulator Debug builds pass with signing disabled after
  the final header correction. Two scoped iOS 27 hosted regressions pass: durable
  local preference/worker refresh and production TaskScreen heading order plus
  selection shrinking from three tasks to one. The rendered screenshot was inspected:
  horizontal lines appear above Today and Evening, with all headings visible.
  Native tests exposed a multi-child SwiftUI header losing Today/Evening labels;
  the final single VStack header and explicit heading traits fix that on both Apple
  apps. The selection fixture explicitly injects iPad keyboard capability. These
  checks do not establish macOS live interaction, iOS 26.5, physical-device or spoken
  VoiceOver acceptance.
- **Android:** 101 JVM tests pass, including generated Kotlin/Rust visibility and
  separator-boundary coverage. Debug app, instrumentation APK and lintDebug pass.
  The unchanged notices task initially lacked the cached Guava parent POM; resolving
  its existing public parent metadata through Gradle restored the full gate without
  dependencies or packaging changes. Repository persistence/recovery/transfer and
  four native Compose cases (conditional lines, selection, EN/DE and 2× text) compile.
  Instrumentation could not execute: two fresh owned API37 AVD boots failed with
  unavailable HVF and host mprotect permission errors. No native RED/green or
  TalkBack/physical-device claim is made.
- **Tooling/review:** fresh pinned/checksum-verified LibreSync dependency, regenerated
  Apple bindings/static slices and Android host/both ABI libraries; CI-owned Rust
  formatting, schema validation, gettext checks, Apple/Android resource parsing,
  changed-document file targets and diff whitespace pass. Broad cargo fmt also
  inspects the unchanged pinned LibreSync source; its upstream formatting differences
  are excluded using the repository's existing CI package list. Independent spec
  and quality reviews approve all four implementations. No task data, user settings
  or installed apps were used for fixtures. Owned test simulators/AVDs were removed.
- **Status/next:** F-071 is Implemented on all four platforms. Remaining acceptance:
  supported Linux native interaction/accessibility, macOS live interaction, Android
  native instrumentation and device/spoken checks. Existing unrelated deferrals are
  unchanged. Prior release/runtime evidence elsewhere in this file does not apply to
  this dirty revision; no publication or integration was performed.
- **Evidence:** `/private/tmp/momentum-day-period-workspace.log`,
  `momentum-day-period-{momentumkit,mobile-final,macos-build-final,ios-build-final}.log`,
  `momentum-day-period-android-{green-build,lint}.log` and GTK logs use the same
  `/private/tmp/` prefix. Native worker result:
  `ios/DerivedData/TestReports/day-period-final.xcresult` (worker passed; the earlier
  render failure is retained); final render/selection result:
  `/private/tmp/day-period-selection-fixed.xcresult`. Inspected synthetic screenshot:
  `ios/DerivedData/TestReports/day-period-native.png`. Outputs are local/ignored.

Updated: 2026-10-22. Product rules live in [AGENTS.md](../AGENTS.md); exact capability
and defect status live in [FEATURES.md](FEATURES.md) and [BUGS.md](BUGS.md).

## Current workspace

As of 2026-10-22, the current checkout is `task/day-period-sections` based on
`f9637e2`, implementing approved F-071. The user now authorizes commits and pushes
to this branch; no PR, merge, tag or release is authorized by that request.
The earlier workspace and release authorizations below retain their historical scope.

Current 2026-10-12 work is isolated on `task/native-features-release`, based on
remote main `69682872`. The primary `task/sync-performance-recovery` checkout and
its inherited edits are preserved. This request explicitly authorizes verified
main integration, a patch bump, tagged release and an internal TestFlight build.
The workspace and authorization paragraphs below describe earlier handoffs.

Android integration was merged into local `main` through handoff commit `0839ecd`
in `/Users/danhart/.codex/worktrees/sync-release-0-4-9/momentum`. The isolated
`task/android-native` worktree at `/Users/danhart/.codex/worktrees/android-native/momentum`
is retained with acceptance artifacts. The original Android
checkpoint was committed as `e1f007e`, then its 30 bug IDs were disambiguated as
B-105–134 in `c4bc5da` because main independently assigned B-099–104. Main
`7c583a6` (0.4.9) was integrated in merge commit `e99b9eb`; release packaging
was verified from clean checkpoint `c24b114`. Existing Apple and sync/storage source
is preserved, with the bounded shared parser correction B-135. The final handoff
records the user-authorized local main merge and verification scope. The user explicitly authorized a local merge to main, README
updates and Android release-process integration on 2026-10-11. The subsequent
2026-10-11 request authorizes pushing these merged updates to `origin/main`. Tags,
actual releases and store submissions remain outside that request. The primary checkout remains on
`task/sync-performance-recovery` with its inherited changes preserved. Historical
workspace paragraphs and dated evidence below retain their original scope.

Desktop development was consolidated from `.claude/worktrees/pull-latest-code-70308a`,
based on `0c9c0bf`, using integration branch `task/desktop-mvp` and target `main`.
The commit containing this handoff includes the accumulated macOS/shared-core work,
Linux parity, grouping, configurable summaries and the canonical project guidance.
Preserve any subsequent uncommitted work and inspect current Git state before continuing.

The earlier secret-scanner blocker is resolved: on 2026-09-16 the user explicitly
approved adding `FileCreateFlags::PRIVATE` to `.gitallowed` for the confirmed GIO
enum-name false positive, then committing and pushing to main. The existing scanner
hook remains enabled. Earlier blocked attempts below are historical, not a new request
for approval. The outer checkout's temporary routing guide is superseded by the full
tracked AGENTS.md when main fast-forwards to this integration.

The current uncommitted Linux parity work is on `task/linux-desktop-parity` at
`/var/home/danhart/.config/superpowers/worktrees/momentum/linux-desktop-parity`, based
on `7ec82e93271f`. No commit, push, release, dependency change, or data migration was
performed for this handoff.

## Platform baseline

| Platform | Current state | Verification limits / next direction |
|---|---|---|
| Linux | Established native GTK4/libadwaita MVP using shared Rust engine | Full SDK/GTK tests and broad isolated GNOME Wayland acceptance ran 2026-09-17. Typography, automation and Background Apps count parity are Implemented; remaining feature-specific native gates are listed below. |
| macOS | Established SwiftUI/AppKit MVP using UniFFI/shared core | Local build/tests and many native flows recorded; specific deferred/unverified checks below. |
| iOS | In progress in `task/ios-app`; approved native SwiftUI architecture and real shared Rust core | Four-tab offline workflows build and have scoped iOS 26.5/27 native evidence. Nextcloud and LibreSync are implemented; real simulator notification delivery/actions and App Intents pass. Unit coverage exercises the production background handler, IME boundary, external payload decoding and keyboard fallbacks. Hosted TLS, scheduler-originated execution, separate-device Bonjour and remaining manual system interactions stay open. |
| Android | In progress on `task/android-native`; native Kotlin/Compose/Material 3 app using generated UniFFI and the shared Rust engine | Offline task/editor/list flows, optional Nextcloud/LibreSync, private backups, native reminders and opt-in task counts exist. Frozen gate11h source has 91 passing JVM tests, release APK/AAB, zero lint errors and strict 16 KiB native packaging. Controlled API26↔API37 LibreSync pairing/offline convergence/reopen and native minified SAF replacement pass. B-128 removes the large-emoji layout stall, B-129 protects native text Undo/source ownership, B-133 prevents nondurable edits, and B-134 streams private records within their unchanged bounds. Post-integration full native/minified and clean-source packaging checks pass for the dated handoff scope below; oversized imported-task editing still requires an approved private-draft format design. Physical accessibility, external-server/scheduler checks, optional automation and independent store-builder gates remain explicit in [Android checklist](ANDROID-PARITY-CHECKLIST.md). |

## Current priorities

### 2026-10-13 — required automatic Homebrew and hosted Flatpak channels verified

The user requests every future release to update Homebrew and the existing hosted
Flatpak repository automatically, skipping Flathub. F-070/B-164 implement required
preflight and channel dependencies, a dedicated write-enabled deploy key scoped to
dan-hart/homebrew-tap, checksum-aware publication from final public assets, exact
trusted signed-version readback for both architectures and an explicit legacy Pages
build request. The public fingerprint is pinned in FLATPAK_GPG_FINGERPRINT; the
existing Flatpak signing key is retained. No personal token/key is copied.

The focused implementation checkpoint passes all 23 publisher/workflow regressions,
actionlint 1.7.12 and changed-shell checks. Real Linux OSTree verifies both 0.4.11
refs and Good signature, rejects a stale requested version and an unexpected key,
and tests both-ref downgrade/export guards. Independent plan/code reviews approve
the final plumbing; regressions cover missing credentials and rejected commit/push
errors, including a retry after a failed push. Required OSTree/GPG command packages
are explicit in the hosted readback job.

Main and the retained task/native-features-release branch receive source
[102a978](https://github.com/dan-hart/momentum/commit/102a9787e9295d92227c36e7bc7e7a0bbfb8d499).
The shared [Install channels run 38488293659](https://github.com/dan-hart/momentum/actions/runs/38488293659)
is successful at that exact source: all 23 regressions run on Ubuntu; Homebrew
checks out with the dedicated SSH credential, validates final public checksums
and successfully reruns publication with unchanged 0.4.11 definitions. Public tap
main remains ae3cb0f; both formula/cask bytes match the verified consumer definitions.
All six real Homebrew platform/architecture selections also pass locally.

The hosted job verifies built-in token write access, successfully requests the
legacy Pages build and reads both exact 0.4.11 versions with the pinned trusted
signature. Pages reports built at gh-pages 6928b9f. Public stable commits are
x86_64 646d5de9f2eda7fe7f89ea7796bd670aa29cd7bed5976a6e95cadbbcf696a843
and aarch64 0f0020711d3af4dbb98b225f77d9c9c51ed15b619a8da7319bb61889d7608664.
The configured Homebrew key is write-enabled only on dan-hart/homebrew-tap; its
private half is retained in the encrypted Momentum Actions secret. Task-owned
local key files and their pointer are deleted after successful hosted verification.

This verifies the shared production publisher/readback and required workflow
graph against existing assets. A future new tag/full native release has not been
run. Source version stays 0.4.11; immutable tag source e67ac9d, binaries and TestFlight
411 remain unchanged. No Flathub submission or public visibility change occurs.
Primary branch/HEAD/status and all 23 inherited file hashes match the preservation
receipt. The handoff commit updates records only and is pushed to both branches.

### 2026-10-13 — user confirms self-hosted Linux shipping channel

The user clarifies that Linux should ship through the existing signed repository
on [GitHub Pages](https://dan-hart.github.io/momentum/). That channel is already
0.4.11 for x86_64 and aarch64. Fresh isolated OSTree pulls confirm both versions
and Good signature; live .flatpakref/.flatpakrepo endpoints have the correct stable
app/repository and public key. Homebrew 0.4.11 and TestFlight 411 are also already
delivered. Flathub admission (F-069/B-162) is now explicitly deferred and is not a
blocker for the requested release; no Flathub branch/PR/comment/state is changed.

Live inspection found one remaining customer-facing branding gap (F-067/B-163)
in the separately hosted static page and repository descriptor. [gh-pages commit
6928b9f](https://github.com/dan-hart/momentum/commit/6928b9f9d2a29b7137aefc5f0e8f463ebe1acd41)
changes one description line in each file. Public readback verifies the new
wording. Parsed descriptor key sets, URL and GPG key are preserved; the commit
diff contains no signed ref, summary or artifact changes. No binary rebuild or
version bump is needed. Main-source changes in this follow-up are records only;
the existing primary checkout and its inherited changes remain preserved.

### 2026-10-13 — Homebrew 0.4.11 published; Flathub human submission required

The user explicitly requested updating both channels. Release gate logs confirm
update_homebrew=false and open_flathub_pr=false because HOMEBREW_TAP_TOKEN and
FLATHUB_TOKEN are absent. Direct publishing updates the public [Homebrew tap](https://github.com/dan-hart/homebrew-tap/commit/ae3cb0f1a07b6e5edbeacb649f940c7ff23f9059)
to 0.4.11 for the Mac app and Mac/Linux CLI; unrelated tap packages are retained.
F-068/B-161 cover this packaging scope. The current CLI template failed stock
Homebrew checks before repair; the canonical Mac default and Linux overrides now
pass stock style, strict all-OS/all-architecture formula audit and strict cask audit
without exclusions. The added real-Homebrew consumer check verifies all six simulated
platform/architecture URL, inferred-version and SHA256 selections against final
release bytes. Both Mac packages download successfully, and the installed formula
passes brew test and reports mo 0.4.11. The existing earlier ~/.local/bin/mo shadows
the Homebrew CLI on this machine; the tested executable is /opt/homebrew/bin/mo.
The existing Mac app is ad hoc signed, so its cask retains the notarization caveat;
no app installation/launch or Linux Homebrew installation is inferred.

F-069/B-162 remain Blocked: no Flathub app repository exists, and initial
[PR #10133](https://github.com/flathub/flathub/pull/10133) is closed for its missing
checklist. [Current Flathub policy](https://docs.flathub.org/docs/for-app-authors/requirements#generative-ai-policy)
requires human submission handling and provenance disclosure and prohibits
AI-assisted manifests and AI-agent submission interactions. The existing 0.4.11
reference archive has a verified published checksum and exact Momentum/LibreSync
source pins. No Flathub manifest, submission prose or review reply is generated,
and no external Flathub branch/body/comment/state is changed. Next action belongs
to a human reviewing the current rules, packaging provenance and closed submission.
The signed GitHub Pages Flatpak channel and TestFlight 411 remain already delivered.
No secrets are added; future automatic Homebrew updates still need their scoped token.
The immutable release/tag/assets are retained. This follow-up changes Homebrew
packaging, its consumer check and records; native app feature code remains unchanged.

### 2026-10-13 — verified 0.4.11 release and internal TestFlight 411

The approved fixes and features are delivered from `e67ac9d` on
`task/native-features-release` and remote main. Feature behavior remains the
verified `f23df0a` source; the final correction changes only the isolated Linux
schema fixture, both-profile CI coverage and aligned 0.4.11 / Apple 411 / Android
4011 metadata. The immutable 0.4.10 tag and valid beta 410 are retained after its
production packaging fixture failure.

Candidate [CI](https://github.com/dan-hart/momentum/actions/runs/38468988843),
[macOS](https://github.com/dan-hart/momentum/actions/runs/38468988890) and
[Android](https://github.com/dan-hart/momentum/actions/runs/38468988717) pass at the
exact source. Main [CI](https://github.com/dan-hart/momentum/actions/runs/38471540357),
[macOS](https://github.com/dan-hart/momentum/actions/runs/38471540021) and
[Android](https://github.com/dan-hart/momentum/actions/runs/38471540007) also pass.
The [tagged workflow](https://github.com/dan-hart/momentum/actions/runs/38473564934)
passes all required jobs. Both default and Devel Linux architectures are checked
before packaging. Local optimized/default and development/debug suites each pass
515 tests, including 115 GTK cases, with zero failures and six existing ignores;
original optimized schema RED and all-36-key/default equality establish causality.

The [public release](https://github.com/dan-hart/momentum/releases/tag/v0.4.11)
is neither draft nor prerelease. All 14 published artifact checksums pass.
Android provenance is e67ac9d / 0.4.11 / 4011, and all 725 compared tracked source files match
the tag; the offline-vendor config is intentionally replaced as documented. APK/AAB notices
match; distribution artifacts remain explicitly unsigned. Published APK native
LOAD/RELRO/ZIP alignment passes for all eight libraries. Public Mac app/CLI are
arm64 + x86_64, the app passes deep/strict signature verification and reports
0.4.11 / 411 / Momentum. Both Linux CLI architectures are correct; the tagged ARM
CLI runs in the isolated Linux VM and reports mo 0.4.11, with matching public
checksums. The Flathub source manifest pins e67ac9d. Both signed stable repository
refs report 0.4.11 with valid GPG signatures. Homebrew/Flathub updates are skipped
by the existing optional-channel configuration; no Flathub PR was created.

The signed internal-only IPA is from e67ac9d; both app/share IDs, 0.4.11/411,
certificate/profiles, App Group, deep/strict signatures and privacy manifests pass.
Apple build 5ea8bea8-b8de-4db2-b4b1-29f01a51a785 is VALID, INTERNAL_ONLY and
IN_BETA_TESTING. Exact en-US notes body is read back after the CLI removes the
text file's terminal newline. Existing Internal Testers access is complete and
all-builds; export compliance matches the unchanged 0.4.9 classification. No
explicit tester notification was requested; Apple's autoNotifyEnabled remains true.

Changed native scope is verified: Linux initialized EN/DE picker, copy/editor
feedback, overdue/preview/repeat controls, Preferences/250% scrolling and retained
menu/background action lifetimes; macOS minimum-width German 32pt preview/action
plus EN project/settings/copy checks; iOS first actual Lists touch, reentry/switch
and Today plus 113 hosted views (three existing skips) on 26.5/27, maximum-text
German preview and independent settings controls. Android full opt-in API26 has
156 passes / six assumptions and API37 has 169 passes / three assumptions;
99 JVM tests, two-emulator LibreSync persistence and minified 4 KiB/16 KiB runtime
checks also pass. These native feature sources are unchanged by the metadata/test
correction. Physical installation/vibration/share use, spoken screen-reader/full
GNOME acceptance, external hosted-server/scheduler behavior and historical German
fallbacks remain explicit limits; none is inferred from fixtures or packaging.

F-061–067 and B-139–160 are verified for their recorded scopes. Implementation and
release checkboxes are complete. Primary task/sync-performance-recovery remains at
200f686c with all 23 inherited files/status/hashes preserved. The final handoff
commit changes only documentation; code parity with immutable v0.4.11 is checked.

### 2026-10-13 — production-profile verification and corrected 0.4.11 release

The feature commit `f23df0a` passed all candidate and main CI, including both
development-profile Flatpak architectures and macOS/Android builds. Main was
fast-forwarded to that commit and annotated `v0.4.10` was pushed. Internal
TestFlight 0.4.10 (410) is verified `VALID`, `INTERNAL_ONLY` and
`IN_BETA_TESTING`, with exact en-US notes, the existing Internal Testers all-builds
group and the same export-compliance declaration as 0.4.9.

[Release 38459548121](https://github.com/dan-hart/momentum/actions/runs/38459548121)
retains that source. The first macOS checkout hit an RPC connection reset; its
job and dependents were retried on a fresh runner. All tagged development-profile
checks, universal macOS/CLI packaging and Android packaging pass. Production-profile
Flatpak packaging exposes two failing isolated completion-sound tests: the runner
compiles its private fixture schema as Devel, but the helper looks up the compiled
application ID without parent lookup. Stable builds therefore cannot find that
fixture. The other 113 native tests pass. The repair binds the helper to the
runner's fixture ID and retains nonrecursive lookup, a new memory backend per
fixture and every existing logic assertion; production settings code is unchanged.

Independent specification/quality review approves the fixture repair. Final
0.4.11 local default/optimized and development/debug configurations each pass
515 tests, including all 115 GTK cases, with zero failures and six existing ignores.
Original optimized source reproduces the two schema failures; all 36 schema keys
and defaults are identical across the runner fixtures. Raw logs retain the known
headless D-Bus/graphics and narrow-window warnings. Candidate CI now includes
both default and Devel Flatpak manifests on both architectures,
with distinct artifact/cache names, so this mismatch is checked before tagging.
The corrected release uses 0.4.11 / Apple 411 / Android 4011, preserving the already
public 0.4.10 tag and valid beta 410. Candidate/default-profile checks, final-source
signed IPA, tagged artifacts and public repository validation remain required.
The earlier native interaction evidence applies to unchanged feature source;
version metadata and the isolated test helper are assessed separately.

### 2026-10-13 — final Linux native acceptance and action lifetime repair

Repaired candidate `7e9517e` passes hosted translation/core/format/version gates.
Its ARM Flatpak test process exits with SIGSEGV, without a Rust assertion or native
backtrace; the matrix cancels x86. Retrying the same source reproduces the failure. X11/Xvfb with
MALLOC_PERTURB_=26 reproduces it locally on both default and single-threaded
libtest execution. Native stack/active-test tracing identifies settings-action
notification after disposed windows. A supported retained-menu/normal-close probe
also reaches an invalid action group. B-160 detaches window-owned actions once,
before GTK parent disposal. Exact original `7e9517e` fails; adding only that cleanup
makes all 112 original GTK tests pass with both default and single-threaded X11
execution. The final X11/MALLOC_PERTURB_=26 and Broadway all-feature/all-target
lanes each pass 515 tests (115 GTK), with six existing ignores. Actual shipping
retained-menu close/repeated-destroy and live background action/engine guards pass
in initialized EN/DE probes; the added guards are preservation coverage, while the
unchanged failed-settings retry is the reproduced red/green regression. Independent
specification and quality reviews approve the final source. No action-group or
unpresented-dialog critical remains; three isolated reminder D-Bus fixture criticals
also occur in the original-source comparator. No concurrency or backend switch is
used to conceal the failure. Fresh hosted gates remain required. Main remains
`69682872`.

Initialized English/German native GTK probes pass the changed project picker,
exact clipboard/editor toast, overdue callout, repeat-editor action and Preferences
window/250% scrolling controls. They also expose B-159: the recurring suffix and
hidden bulk-controls minimum push compact 250% previews beyond the viewport. The
repaired final full all-feature/all-target lanes pass 515 tests (115 GTK), with six
existing ignores. Initialized EN/DE native rerenders and independent two-stage
review pass: German 250% preview row is 419×262 in a 440×710 root, with full title,
callout and a reachable schedule action. Exact tooltip/accessible label and actual
repeat-editor activation pass. Final production hashes are `5539175f…db8eb6b`
(window) and `16a0c87a…95520a` (UI tests). The receipt bundle digest is
`4e7da2301e163f11751a2de34673756697dfb5c74bc080f587b7f1af21e204c3`.
Fresh hosted architecture gates remain required. Existing untranslated legacy
German strings, spoken accessibility and physical/full-desktop checks remain
explicit limits outside this changed-feature language and native-fixture scope.

The candidate signed archive and internal-only local IPA export succeed. Deep/strict
app/share signatures, both 0.4.10/410 IDs/display names, existing certificate/profiles,
App Group and privacy manifests pass. Its source is `7e9517e`; the later Linux repair
requires a final-source archive receipt. No TestFlight upload, main push, tag or
public release has occurred.

### 2026-10-13 — hosted candidate failures and release preparation

Candidate `af95d9c` is committed and published on `task/native-features-release`.
Its Android workflow [38443077705](https://github.com/dan-hart/momentum/actions/runs/38443077705)
passes, and clean committed-source unsigned Android packaging passes. Main remains
`69682872`; no tag, release or TestFlight upload has occurred.

The [CI run](https://github.com/dan-hart/momentum/actions/runs/38443077737) catches
two environmental differences: gettext fallback/AppStream rules extract different
release-note keys, and solid window decorations reduce a requested 600×400 parent
to 590×390, bypassing the independent Preferences branch. The latter reproduces the
hosted 390px height; the useful native allocation assertion remains required. The
[Mac run](https://github.com/dan-hart/momentum/actions/runs/38443077676) catches a
Swift 6.3.3 Debug IR-generation crash for the settings-sync Binding setter. Original
production source reproduces the same compiler stack; an explicit forwarding
closure emits IR successfully and all 13 portable-settings tests pass under that
compiler. These repairs require fresh candidate CI before main integration.

Repair regressions are now complete on the dirty candidate: solid-decoration
Preferences fails at 390px before the fix, then ten focused tests pass; the full
Linux all-feature/all-target suite passes 512 tests, including 112 mapped GTK
tests and 250% typography, with six existing ignores. Explicit metainfo ITS rules
retain release-note keys and normalize XML entities. Gettext 1.0, 0.23.2 and the
exact CI 0.21 produce identical 684-key sets and pass the unchanged completeness
check and msgfmt. Four host tooling tests pass; Linux versions run three with one
existing unavailable-Meson skip. All 590 existing active/obsolete German entries
retain exact values/fuzzy flags; all 72 native additions remain translated and
non-fuzzy. Newly extracted release-note entries remain untranslated.

Repair receipts are retained in the ignored native-feature acceptance directory:
`momentum-prefs-{red,green,full}.log`, the native decoration probe, gettext matrix
logs and original/fixed Swift 6.3.3 production-source IR logs. Hosted gates remain
the exact committed-source release condition.

The existing distribution identity was recovered from its verified encrypted
backup into a new private signing keychain. A real codesign/strict verification
probe passes; the old keychain and keychain search list are preserved. Existing app
and extension profiles remain valid. Signed archive/export and internal TestFlight
processing are still pending. Public-only test instructions are prepared; no tester
notification or external beta-review action is planned.

### 2026-10-13 — candidate ready for hosted verification

All current local candidate checks pass for 0.4.10/410/4010, including the final
B-157/B-158 native large-text repairs. The dirty source is frozen for its candidate
commit. Both complete iOS 113-test view suites retain three existing skips;
actual 410 first-project touches pass on 26.5/27. Native German maximum-text iOS
preview shows the full wrapping callout/action, and sync/backup include/restore
controls are independently off. Mac universal Release app passes the exact
German 32pt/680px preview/real-editor gate plus English first-project/settings
regressions. Android final explicitly opted-in suites pass 156/162 on API 26 and
169/172 on API 37 with only documented assumptions; separate production
LibreSync/Keystore two-emulator convergence/reopen passes. Earlier counts/details
below identify source, artifacts and limits.

Existing nonpublishing CI/macOS/Android jobs now run on task/** branches; pinned
actionlint 1.7.12 and independent trigger review pass. This allows both Linux
architecture builds before main integration. Next: candidate commit/branch push,
clean committed-source Android packaging, exact-head hosted gates, authorized
main push and exact-head checks, then tagged assets and signed internal TestFlight.
No main/tag/release/upload mutation has occurred at this handoff. Prior physical,
spoken, external-server/scheduler and store-admission limits remain explicit.

### 2026-10-13 — versioned release candidate checks

The dirty isolated candidate is 0.4.10 / Apple build 410 / Android code 4010. Both Rust
workspace lanes pass 396 tests, with five existing benchmark/unsupported-host
ignores. The supported Ubuntu 26.04 / GTK 4.22.4 / libadwaita 1.9.1 Broadway suite passes
510 tests, with six existing ignores; its 110 mapped GTK tests cover the project
picker, independent 720×700 Preferences, 250% typography, quick-entry tooltip,
editor clipboard/toast, read-only recurring rows and optional settings controls.
MomentumKit passes 204 tests and the separately enabled real Mac nearby bridge
passes 1. MomentumMobile passes 169. Hosted iOS views pass 113 tests (three existing
skips) on both 26.5/27 after B-142; transport lanes run 9 (one existing skip) each.
The actual-touch B-142 regression fails before and passes after the route-container
fix on both runtimes. The actual 0.4.10/410 shipping app and share extension build; first Home/Momentum
selection, reentry, project switches and Today return pass using real touches on
both 26.5/27, with exactly 9/11/5 demo task controls. Compiled iOS German catalog
passes 441/441 entries; all 40 app/shared native feature string checks pass.

Android's 99 JVM tests, default release APK/AAB and release lint pass. APK and AAB
metadata agree on 0.4.10 / code 4010 / min 26 / target 37/nondebuggable; their complete notices
match and the original pinned native/Rust inputs are retained. All eight native
libraries pass 16 KiB LOAD/RELRO/ZIP alignment, including the bundle-generated APK.
That minified APK is installed and read back byte-for-byte on the owned API 26/37
runtimes: Today is visible, the same process remains alive, with 4 KiB / 16 KiB pages.
The final fully opted-in native suites pass: API 26 runs 162 with 156 passes/six
expected assumptions; API 37 runs 172 with 169 passes/three assumptions. Clipboard,
copy feedback, notifications and source-context import all execute. The long-tag
fixture now waits for actual Title focus/IME before scrolling; the import fixture
establishes a genuinely available Morning source and preserves its existing task.
Both have independent review. Their frozen source/APK hashes match the receipts.
The separately enabled two-emulator production LibreSync/Keystore fixture also
passes pairing, five-task encrypted offline convergence/reopen and scoped cleanup.
Optional benchmark and platform-inapplicable clipboard assumptions remain explicit.
No skipped fixture is counted as passing.

Independent final candidate review approves the source scope without a remaining
change-required blocker. Version alignment, explicit-package Rustfmt, 45 Android
release-tool regressions, sound provenance, gettext callback extraction, catalog
tooling, accessibility-audit self-test and updated Markdown targets pass. Earlier
physical vibration, spoken accessibility, external-server/scheduler and store
admission gaps remain separate from these scoped automated/native gates. The
primary checkout's branch, HEAD, status and 23 inherited file hashes still match the
resumed baseline. Mac universal 0.4.10/410 build and all compiled German resources pass. Live demo
inspection verifies first-project navigation, overdue/preview labels, schedule
editing and independent default-off settings controls. B-157 records a newly
reproduced minimum-width German 32pt preview layout issue. The final stacked plain
schedule action and wrapping callout pass the same native 680px/32pt case; its
346pt row contains the 338pt combined child with 4pt bottom padding. English
first-project/preview/settings regressions and real repeat-editor open/cancel also
pass, with no unnamed custom controls in the scoped native window audit.
B-158 gives the iOS preview callout its own wrapping line after the maximum-text
German screenshot exposed metadata ellipsis. Rebuilt iOS app/extension, both 113-test
view suites (three existing skips each), and actual first-touch routes pass again;
compiled German catalog is now 442/442 and all 40 native feature string checks pass.
Committed-source packaging, hosted
exact-head CI, tagged assets and signed TestFlight processing remain outstanding.

### 2026-10-13 — resumed verification after interruption

The implementation is still local/uncommitted on task/native-features-release;
remote main remains 69682872. The authorized patch version is now prepared locally
as 0.4.10, with Apple build410 and Android code4010; final shipping checks follow. Live App Store
Connect readback has one VALID 0.4.9 (409) build and no 0.4.10 build. No release
mutation has occurred. The user confirmed B-142 uses Lists → project on iOS 0.4.9.
Actual simulator touch now reproduces the spinner and second-tap recovery on a
current-source disposable app. The trace shows route identity on the child leaves
an old navigation container reappearing and cancelling the first project load.
The container-identity repair is now applied in the branch with an opt-in actual-
touch regression. The same regression fails before and passes after on 26.5/27;
first selection, reentry, project switching and Today return keep correct counts.
Hosted delayed/stale loads and foreground/sync replacement probes pass.
Independent quality review approves the fix; final exact-source checks follow.
Rapid actual-touch and physical iPad acceptance remain unverified.

Persistent latest iOS reports pass 169 mobile package tests, 113 hosted view tests
(three existing skips) and nine transport tests (one existing skip). The visible
floating-add circle is identical on 26.5 and 27; its test now measures painted
bounds instead of native fitting padding. Android scoped clock/copy/import tests
pass 12/12 on API26/API37 after establishing and restoring fixture touch mode.
Full API26 passes 162. Full API37 exposed an immediate OS cancellation-observation
race in an existing reminder test; independent scoped five-test reproduction
passes unchanged, and bounded fresh-observation waits preserve all data/error/
absence assertions. No Android product cancellation fix is claimed.

### 2026-10-12 — native features and authorized patch release (F-061–F-067, B-139–B-158)

Work is isolated on task/native-features-release, based on 69682872. The primary
checkout and its inherited changes are preserved. Dan explicitly requested
implementation, regression tests, verification, a main push, patch increment and
release including an internal TestFlight build. No commit, push, tag or upload has
occurred yet. Current work is a dirty candidate; a final exact-head handoff will
replace these interim acceptance details.

Approved decisions: preserve existing task/backup/sync formats; retain existing
connections and offer an opt-in verified copy to momentum; transfer/sync only the
nine portable display/task/sound choices with separate default-off consent;
recurring future occurrences are read-only previews with Edit repeat schedule.
Credentials, connections, permissions, fonts, windows and device controls remain
local. [Design](superpowers/specs/2026-10-12-native-features-release-design.md) and
[plan](superpowers/plans/2026-10-12-native-features-release.md) define exact scope.

Interim verification before naming cleanup: both Rust workspace lanes passed
390 tests with five existing ignored tests. Core projection/settings/convergence,
verified folder copy, atomic local-summary updates, fresh native Nextcloud bootstrap
and damaged-store startup integrity have independent specification/quality review.
Linux's supported Ubuntu GTK/libadwaita suite passed all 102 UI tests, including
mapped project selection, useful preferences allocations, exact clipboard/editor
toast, preview/overdue rows, settings controls and unseen synced-key preservation.
Apple native adapter tests verify the independent settings backup matrix,
settings-only task/privacy preservation, local-delta/export freshness and existing
folder defaults. Hosted iOS 26.5 tests passed captured-Today share import/dedup,
editor-local full copy and native settings transfer boundaries. First valid-project
navigation from Lists and shipping-demo Search loaded on a single tap; the reported
spinner route remains unconfirmed (B-142), so no fix is claimed yet.

Android specification and quality reviews approved the native changes, including
coroutine-owned folder-copy cancellation recovery and unknown sound-slug retention
(B-146/B-149). Both repairs have native regressions on API26/API37. The release
APK/AAB build, 99 JVM tests, lint, metadata, dependency notices and native 16 KiB
alignment checks pass at 0.4.9 before the version bump. Full native suites exposed
clipboard test timing gaps: use Compose clock time for Snackbar expiry, await async
Paste completion, and use the accessible Copy action while retaining physical-tap
coverage. A deliberate queued-toast mutant fails the tightened expiry check; all ten
clipboard/import regressions pass on both runtimes. The full API26 suite passes 162 tests. API37 exposed two native-action test
synchronization gaps; scoped tests pass unchanged, and tightened action-commit
checks are being verified before its complete rerun. API37's owned emulator boots with corrected local AVD target metadata;
unrelated emulators are untouched.

Compiler-extracted German catalogs validate all current changed keys (Mac app357,
shared Kit224, iOS/app-share436); all68 new gettext keys have reviewed non-fuzzy
German translations. The new maintainer translation workflow tests nested GTK
callback extraction. Legacy gettext gaps remain explicitly outside this patch.
Separate shipping extraction builds pass; final renamed consumers, localized
native interactions, broad Apple/Android runtime and release packaging remain.

Additional review repairs B-151–153 restore Mac listing refresh, visible local
persistence errors and real retained-intent Retry, plus full native seed recovery.
The Mac package passed 202 tests before the final atomicity repair, and the required
nearby bridge passed. Settings imports now commit in the core before replacing
native retry intent; invalid settings-only/combined files preserve all values and
durable bytes, while successful partial imports retain missing native choices.
Mac15/iOS18 settings tests and independent atomicity/callback checks pass with
specification and quality approval. Final shipping checks follow. Naming cleanup and safe legacy-folder preservation (B-154) have
both specification and quality approval. Fresh controller Rust workspace lanes each
pass 396 tests with five existing ignores after B-156 bounds recurring preview
notes without changing stored templates or actual task materialization. B-155
keeps Android device-only controls usable when optional settings persistence fails;
its ten repository regressions pass on API26/API37 with independent approval.

Next: finish bounded-preview review and remaining native action checks; resolve B-142's reported path;
complete native runtime, shipping build and localization checks; then exact-head CI,
patch bump, authorized main/tagged release and signed
internal TestFlight processing/readback. Physical vibration and spoken screen-reader
output are not inferred from automated fixtures. No release-success claim is made
from signing profiles or an archive alone.

### 2026-10-11 — selectable completion sounds (F-056)

Dan approved all ten shorter preview clips as native choices on Linux, macOS, iOS
and Android, with option 6 Bright Finish as the default selection when enabled, and
explicitly authorized pushing to main. Sound remains off by default. Work is isolated
on `task/completion-sound-choices`, based on remote main `4ffb52a`; the primary
`task/sync-performance-recovery` checkout and its inherited work are preserved.
Native pickers and explicit preview keep saved choices device-local; unknown choices
fall back to Bright Finish. All platforms bundle the same approved PCM WAVs with VCSL
CC0 provenance and notices. Rust task rules, FFI and task formats remain unchanged.
B-138 corrects the existing Android CI SDK-manager path so verification can run.
Tests, build evidence and remaining native acceptance limits follow in the dated
handoff below. This request authorizes a main push, with no tag or release requested.

### 2026-10-11 — F-056 implementation handoff

- **Scope/revision:** implementation tested in isolated `task/completion-sound-choices`
  based on `4ffb52a`, then committed and pushed as `74a2a8b`. All ten approved files match across Linux,
  Apple and Android; `check-completion-sounds.py` checks hashes, PCM format,
  duration, catalog ordering, default and pinned public provenance. No Rust task
  rule, persistence format or generated FFI contract changed.
- **Automated checks:** shared Rust suite 323 passed, 5 existing ignored;
  MomentumKit 178 passed with compiled string catalogs; MomentumMobile 161 passed;
  Android JVM 99 passed and source/build tools 45 passed; release lint passed.
  Linux production and test typechecking passed; four sound logic tests passed with isolated Gio settings and
  the compiled resource bundle. Blueprint, strict GSettings schema, gresource,
  gettext/POTFILES, version alignment and changed Markdown links passed.
- **Apple builds/native:** macOS arm64 and iOS simulator app builds passed; all
  ten WAVs in both actual app bundles and the Android debug APK match the masters.
  macOS compiled German resources passed; iOS catalog validation passed. The full
  hosted iOS 27 suite executed 102 tests with 3 existing skips and no failures.
  The settings test passed both English/German paths, including default 6, disabled picker/preview, unknown-value fallback,
  native activation exposing all ten choices, and native selection writing the
  stable slug. The picker uses the existing native navigation-link style.
- **Android native:** eight focused instrumentation tests passed on a fresh owned
  API 26 emulator. They exercise isolated preference persistence, all ten native
  settings rows and preview, 48 dp controls, successful single/bulk/auto-archive
  completion and silent undo/reopen/unchanged/save-failure/off/background paths.
  SoundPool decodes all ten shipped WAVs without playing through user speakers.
  A fresh API 37 emulator could not boot because of a host `mprotect` failure;
  existing unrelated emulators were left untouched. API 37 acceptance remains open.
- **Acceptance status:** F-056 is Implemented separately on all four platforms.
  Package tests and native fixtures verify their recorded scope; audible playback,
  physical-device silent-switch/volume checks, and VoiceOver/TalkBack interaction
  remain separate acceptance work. Headless Linux GTK interaction tests passed
  on both hosted architectures. No personal task store, sync account or installed
  app was used.
- **Hosted CI / integration:** remote main was verified at `74a2a8b` after the
  explicitly authorized push. All three code-revision workflows passed:
  [CI 38161413969](https://github.com/dan-hart/momentum/actions/runs/38161413969)
  includes x86-64/aarch64 Flatpak builds and the full headless GTK/core test suite
  with all targets/features; [macOS 38161413952](https://github.com/dan-hart/momentum/actions/runs/38161413952)
  includes 178 package tests, app build and compiled German resources;
  [Android 38161413954](https://github.com/dan-hart/momentum/actions/runs/38161413954)
  includes unsigned release APK/AAB, JVM tests, lint, notices, 16 KiB native/ZIP
  alignment and bundle-produced APK validation. B-138 is Verified. Primary branch,
  HEAD, status and all 23 inherited file hashes remained unchanged after the push.
  This follow-up only records verification; no tag or release was requested.

### 2026-10-11 — Android implementation and acceptance

- User-authorized main integration adds F-060 Android release assets and README
  screenshots/build guidance while preserving main 0.4.9's Apple/sync work. B-135
  corrects a reproduced shared URL decoder panic; B-136 drains Android's pending
  private autosave before explicit flush. All 323 Rust tests, 331 Apple package
  tests, 91 Android JVM tests and 45 release/source-tool tests pass. The two API26
  draft failures pass after the correction with unchanged acceptance assertions.
  Both complete final native suites pass (255 passes/nine expected skips), as do
  clean committed-source APK/AAB/source packaging, seven artifact checksums and
  minified runtime on API26/API37. The dated handoff records exact source/artifact
  identities, B-137 metadata correction and remaining hosted/store/device gates.
- Gate11h API26/API37 native acceptance passes after B-133's exact admission
  before editable publication and B-134's format-preserving streamed private I/O.
  Current minified/runtime evidence is linked in the final handoff below. The first API26 near-limit fixture exposed a real 48 MiB recovery
  allocation failure; its failed checkpoint remains recorded. Existing private
  bounds prevent safely editing oversized imported tasks/boundary legacy records;
  all source and recovery references are retained, pending an approved format design.
- B-128/B-129 bound very large native text layout while preserving complete source,
  active composition, focus/caret and section-specific native text Undo. Identical
  shipping-Activity/debug-AVD emoji benchmarks remove the original 30.363/26.725-second
  cold/warm stall; fresh gate11h timing and restoration evidence follows below.
  Keep physical TalkBack/Switch Access, third-party/hardware IME/pointer and broader
  configuration lifecycle checks separate from controlled native fixtures.
- Optional framework AppFunctions automation awaits approval of the concrete
  [proposal](superpowers/specs/2026-10-10-android-automation-proposal.md).
  Existing links/shortcuts and locked-policy safeguards remain available. The
  pending approval does not authorize a public task-query/mutation contract.
- F-043 Nextcloud Test Connection is read-only. LibreSync Sync Now is an exchange;
  a true read-only probe needs a shared protocol/API decision (B-109). Physical
  discovery/hosted-server/scheduler/manual native gates remain open.
- Gate11h release APK/AAB, bundle validation, lint, packaged notices and strict
  LOAD/RELRO/ZIP checks for all eight libraries pass. B-122 rebuilds pinned Graphics
  Path JNI from unchanged source. Local F-Droid metadata/source scanning and fresh
  offline vendored Rust builds pass for their recorded checkpoints; the final
  source snapshot, independent Linux builder, Maven/APK scan, second-host
  reproducibility and admission remain separate gates. CI does not publish.

### 2026-10-10 — internal iOS TestFlight (F-059)

- Dan authorized personal-account app creation and internal iOS TestFlight distribution.
  Work is isolated on `task/ios-testflight`, based on main/release `1ade8ab`; the primary
  dirty checkout is preserved. Shared task/sync rules and data formats are unchanged.
- Live account-holder, provider, and signing-certificate readback confirm the personal
  Daniel Hart account. App Store Connect provider IDs differ from Developer team IDs.
  Dan approved **Momentum Tasks by Daniel Hart** after Apple rejected the shorter names.
  [App Store Connect / TestFlight](https://appstoreconnect.apple.com/apps/6821523171/testflight)
  confirms the app ID, exact `com.codedbydan.Momentum` bundle, and matching SKU.
- The installed app and share extension still display **Momentum**. Exact IPA readback
  verifies both `CFBundleDisplayName` values and no English/German override.
- Both exact bundle IDs are registered and assigned the existing
  `group.com.codedbydan.Momentum`; prior development IDs are preserved. App Store
  profiles for the app and extension match the new Apple Distribution identity.
  Signing files are protected outside Git in a dedicated signing Keychain.
- Optimized Rust/Apple production passes for both Mac architectures, iOS device, and
  both simulators. The canonical device Release build passes (478.681 s, signing
  disabled); log `/tmp/momentum-testflight-build.log`. The first unsigned archive
  compiled and packaged both targets and their privacy manifests (B-104).
- A trial export of that unsigned archive signed both binaries but omitted the source
  App Group entitlement. No such IPA was uploaded. A new signed archive passes, then
  `asc xcode export` produces the corrected internal-only TestFlight IPA. A private
  XcodeGen packaging spec reused the exact-source verified core, omitted only its two
  redundant producer hooks, and supplied the two signing profiles. The canonical
  generated project was restored afterwards; shipping source retains the hooks.
- Final IPA verification passes deep/strict signature checks, both exact bundle IDs,
  0.4.9 (409), personal signing team/certificate, App Store profile type, App Group
  entitlements, and both privacy manifests. Protected evidence is in
  `~/Library/Developer/Momentum-TestFlight/0.4.9-409/ipa-verification-receipt.json`;
  archive/export logs are `/tmp/momentum-testflight-signed-{archive,export}.log`.
- **Verified distribution:** Apple reports 0.4.9 (409) `VALID`, `INTERNAL_ONLY`, and
  `IN_BETA_TESTING`, with a complete server-side membership lookup confirming the
  **Internal Testers** group. That group has all-build access and feedback enabled.
  The sole eligible existing internal user, the account holder, has an issued
  invitation and readback state `INVITED`. English What to Test notes cover sync,
  recovery, offline/reconnect, task actions, sharing, reminders, and lifecycle checks.
- Build-level export compliance is cleared. The implementation uses standard Rust
  encryption rather than OS-only encryption. Apple’s [documentation table](https://developer.apple.com/help/app-store-connect/reference/app-information/export-compliance-documentation-for-encryption/)
  requires a French declaration for standard third-party algorithms only with French
  App Store distribution, which is outside this internal-only request. Apple rejected
  formal declaration creation for the applicable standard/non-French combination;
  `usesNonExemptEncryption=false` was applied to this build and the missing-compliance
  state cleared. No broad future-release encryption flag is added to source.
- Protected upload and final verification receipts are under
  `~/Library/Developer/Momentum-TestFlight/0.4.9-409/`. Final IPA SHA-256:
  `78b9c859ec2a4febc82fa321f8d5fc893142353401d0981b4ce99c753df424ff`.
  Property-list lint, version consistency, 68 changed-document relative links, and
  `git diff --check` pass. Dan subsequently authorized merging `task/ios-testflight`
  into main. Fresh pre-merge checks confirm the source manifests match the uploaded
  IPA, both display names remain Momentum, every version is 0.4.9, both manifests
  pass lint, all 68 relative document links resolve, and 12 runner regression tests
  pass. Remote main still matches `1ade8ab`, so integration needs no source conflict
  resolution. Credentials and signing assets remain outside the repository.
- **Verification limit / next QA:** invitation acceptance and physical installation,
  launch, share-sheet use, and sync/recovery behavior from this TestFlight build remain
  user/device checks. Their existing feature/bug evidence is not upgraded by upload.
  App Store publication and external beta review were not requested or performed.

### 2026-10-10 — sync performance and recovery on all platforms

- F-058 / B-100–B-103: sync work is integrated on task/sync-release-0-4-9
  from current main (13f469d); the original checkout and inherited notes are preserved.
  [Measured workloads and repeatable commands](SYNC-PERFORMANCE.md) define the
  10×/2×/2× targets and distinguish transport timings from full native acceptance.
- Shared Rust now validates idle Nextcloud polls, commits metadata alone for unchanged
  exchanges, retries safe transient reads within the existing deadline, requires verified
  upload validators/size, adopts same-version replacements and classifies corrupt gzip.
  LibreSync batches journals and retains failed receipts/snapshots for retry. English/German
  recovery copy is updated in GTK and the catalog shared by both Apple clients.
- Recorded local measurements: complete shared-engine idle Nextcloud polls 11.6× faster
  (transport alone 87.2×), LibreSync backlog publication 243.9× faster, the specified fault matrix 10/20 → 20/20 successful exchanges,
  and worst one-fault recovery 263 ms. These do not establish general production rates.
- No format migration, dependency upgrade, provider-policy change or personal-store test.
  Dan authorized merging to main and releasing patch 0.4.9 after the local handoff.
  Android has no app in this checkout; native integration and
  equivalent lifecycle/credential/status/recovery acceptance remain Planned.
- Remaining: disposable hosted TLS and separate-device/physical/background performance,
  Linux native runtime checks, and spoken recovery-message acceptance. Automated build/test
  results are recorded in the dated handoff below. Existing unrelated deferrals remain.

### 2026-09-16 — iOS implementation

- Architecture approved; work is isolated in `.claude/worktrees/ios-app`, based on
  `7ec82e9`, with local changes only. See the dated implementation evidence below.
- Current focus: the fast unit-only iOS regression architecture and remaining manual/system
  acceptance boundaries after the resumed LibreSync and integration pass. The default
  accent remains exactly #FF6600 in light/dark; AsNeeded's nine DHFlatUIColors custom
  choices use accessible rendered tones.
- Remaining checks are tracked in [IOS-PARITY-CHECKLIST.md](IOS-PARITY-CHECKLIST.md).
  An implemented screen or successful core test does not establish native parity.

### 2026-09-16 — historical iOS architecture preparation

- Baseline inspected: clean `main`, `7ec82e9`; subsequent local changes are design
  and project-record documentation only. No iOS code, commit or push yet.
- Full existing feature map and mobile equivalents documented in the linked proposal.
  Independent spec review approved the revised sync replacement/cancellation barrier
  and bounded recurring-notification plan. User architecture agreement is pending.
- Environment: Xcode 27.0 (`27A266a`), iOS 27 SDK, iOS 26.5/27.0 iPhone/iPad
  simulators available. Rust has only the macOS target installed. LibreSync dependency
  setup is missing from this checkout; reuse the existing pinned `v0.6.0` dependency,
  not an unverified current checkout. No build/runtime tests were run in this design pass.
- `git diff --check` passed. Next: obtain the requested scaffolding agreement, then
  build generated mobile FFI slices and the isolated native application foundation.
- Follow-up source audit produced [IOS-PARITY-CHECKLIST.md](IOS-PARITY-CHECKLIST.md),
  with separate cases for every bulk action, sorting/grouping choice, badge mode,
  shortcut modifier and automation action. It records source/spec discrepancies:
  archive restoration is via undo, current sync uses one provider, and summary is
  opt-in. All iOS acceptance remains Planned; architecture agreement is still pending.

- **iOS parity:** the user approved the
  [architecture/parity proposal](superpowers/specs/2026-09-16-ios-parity-design.md)
  and requested work through verified macOS feature parity. Android remains planned.

- **F-038: configurable morning summary.** Linux/macOS implementation and automated
  checks pass; Mac Settings off/default readback passed. Finish native time-edit/delivery
  acceptance and Linux Blueprint/runtime checks when those environments are available.
  iOS/Android carry explicit requirements in [NOTIFICATIONS.md](NOTIFICATIONS.md).

1. **F-037: Group By on Linux/macOS, planned for mobile.** Shared Rust grouping, native
   View Options controls, independent platform tests and status. The user approved first-tag-only
   placement and six estimate intervals, plus #tag and project headings in their saved colors. Native Mac
   grouping now defaults to Morning & Night with one exclusive grouping layer. Revised
   automated checks pass; native verification limits are recorded below. No
   data migration is involved.
2. **F-027 / F-028: verify Linux sync parity.** Implementation is complete; run
   Blueprint/resource compilation and GTK tests on Linux, then check provider switching,
   persistent status on empty/populated lists, Details/Retry, and CLI routing. Use isolated
   settings/data. Physical LibreSync testing remains separately deferred by the user.
3. Deliver the requested native iOS app through verified macOS parity. The platform
   order and mobile architecture are approved; implementation is underway.

1. Close only the explicit Linux native gaps below: directed keyboard/drag behavior,
   exact 360×720 observation, GNOME's visual Background Apps surface, successful/progress
   sync states, notification-denial handling, and a safe user-visible cold automation launch.
2. Re-run the Apple build and Swift boundary suites on macOS; this Linux host has no
   `swift`, `xcrun`, or `xcodebuild`.
3. Establish the next mobile milestone with the user; neither mobile app is implicitly
   scaffolded by desktop feature work. Do not choose a delivery order without a decision.
4. Preserve open acceptance gaps; resume user-deferred work only when requested.

## Approved Android decisions — 2026-10-10

- Native Kotlin/Jetpack Compose with Material 3/AndroidX, API 26+, current stable
  target SDK 37, source-built Rust and generated UniFFI Kotlin bindings. Share task
  behavior; Android owns presentation, lifecycle, permissions and credential storage.
- Native offline use is free/account-free; no proprietary Google service, advertising,
  analytics, billing SDK or new sync provider. Optional Off/Nextcloud/LibreSync preserve
  current formats and stored connections. Keystore secrets and private task/draft
  storage are excluded from automatic cloud backup/device transfer.
- F-Droid-compatible source recipe and standard APK/AAB targets support eventual
  alternative-store/Google Play distribution without store-specific functionality.
  Signing is optional local environment configuration; publishing/admission remain
  separate authorized future actions. GPL/LibreSync and dependency notices retained.
- Android equivalent services follow Android limits: foreground-only nearby sync,
  discretionary bounded WorkManager Nextcloud work, AlarmManager reminders with
  truthful exact-access fallback and explicit notification/LAN permission requests.

## Approved decisions — 2026-09-16

- iOS is the next requested app: native Swift/SwiftUI, tab navigation, shared Rust
  behavior, iOS 26/27, smooth accessible UI and battery-efficient lifecycle. The user
  defined macOS feature parity as the completion criterion. No new external service,
  task-data migration, commit or publication was requested.
- Approved tabs: Today, Upcoming, Search, Settings. Default accent #FF6600, custom
  accent selection restricted to DHFlatUIColors, accessible light/dark/increased-
  contrast tones, SF Symbols, and an opaque icon that fills the asset edge-to-edge.

- F-037 revision: Morning & Night is the default; Today/Morning/Evening are tag-based
  groups in that mode only. Other modes show only their chosen grouping. Completed
  remains separate. Applied interpretation of “only grouping”: overdue/upcoming dates
  appear on rows instead of extra date sections; the optional clarification has not
  received a response yet. Preserve explicitly saved grouping preferences.

- F-037: Group By uses the first tag only, six approved estimate ranges, and #tag
  and project headings colored with their saved colors. See [GROUPING.md](GROUPING.md).

- Momentum respects user freedom and prioritizes excellent native experiences on Linux,
  macOS, iOS, and Android. Existing Linux/Mac technology is the architecture baseline.
- Reuse one Rust core for task rules, storage and sync. Native frontends own presentation
  and OS integration; do not duplicate product rules or share a cross-platform UI layer.
- New work covers every existing platform by default. Record concrete mobile requirements
  until those apps exist; thereafter include them by default too.
- Offline-first, account-free core task management; optional sync that is seamless when
  enabled. No advertising, tracking or analytics without explicit approval.
- Code remains open source and free to build, compile, self-host and use. Official-build
  pricing is undecided. Eventual Apple RevenueCat subscriptions and Apple/Buy Me a Coffee
  tips are intentions, not approved integrations.
- v2 aims to leave the SP foundation; format, migration and interoperability are undecided.
- Agents proceed with routine work; ask about major architecture, data migrations,
  dependencies/services, monetization and ambiguous product behavior.
- Verified is the completion bar, with independent per-platform status and evidence.
- Local changes only; commits, pushes and PRs require explicit requests.

## Open acceptance and decisions

| Item | State | Next action |
|---|---|---|
| Android feature/native parity, F-001–F-054 | Native source exists with the exact partial/Planned scope in [Android checklist](ANDROID-PARITY-CHECKLIST.md); no broad Verified status | Complete outstanding code, then record fresh full behavioral/build and native layout/accessibility/OS evidence for each scope |
| Android notification race, B-108/F-007 | Atomic shared-core action API implemented; 26 targeted Rust tests passed during development | Complete workspace/generated-consumer and final Android stale/cold action acceptance |
| Read-only LibreSync connection probe, B-109/F-043 | No read-only shared protocol contract; iOS Test Connection starts a sync cycle; Android exposes Sync Now | Prepare a pinned LibreSync/core protocol proposal; keep Nextcloud-only read-only guarantee and blocked sub-capability visible |
| Android distribution | APK/AAB/signing/source recipe implemented; F-Droid admission, reproducibility and actual store delivery unverified | Verify fresh release/native alignment/notices and independent F-Droid builder/scanner; decide signing/update continuity before an explicitly requested release |
| Physical LibreSync Linux↔Mac, B-001/F-026 | Earlier desktop deferral remains; implementation is not a proven real-device fix | Preserve earlier evidence and diagnostics until desktop physical testing is resumed |
| Spoken VoiceOver, F-020 | Explicitly excluded by the user from the current iOS completion scope; AX/keyboard/contrast checks do not establish spoken output | Keep unverified without blocking the user-approved scope |
| Voice Control and Switch Control, F-020 | Visible touch alternatives, stable labels and named actions exist; live system activation/focus remains unverified | Exercise manually in isolated simulator data |
| iOS hosted Nextcloud and separate-device LibreSync, F-025/F-026 | Opt-in hosted TLS and real local two-peer transport harnesses exist; this run had no disposable hosted credentials or separate device | Run only with isolated credentials/devices when available |
| iOS scheduler/locked automation boundaries, F-007/F-031 | Production handlers and authentication policy compile and pass direct regressions; Simulator cannot force every system launch condition | Exercise scheduler-originated and locked invocation when a supported system harness is available |
| Remaining drag/drop edges, F-014/F-020 | Real single/multi row reorder and project/tag/day payloads are verified on iOS 26.5/27; a real cross-app text/URL gesture and assistive Move Up/Down invocation remain unverified | Drive the outstanding cross-app and assistive gestures in isolated simulator data |
| Linux runtime validation | Needs a Linux desktop or supported Broadway/Flatpak environment | Run Linux checks for affected changes; compilation alone is insufficient |
| Spotlight create/open, F-024/F-031 | User deferred testing after automation could not launch Spotlight | Await request to resume native discovery and warm/cold invocation |
| DND edge cases, F-012/F-013 | Shared tests cover tag/day, descending order, archive exclusion; separate native gestures unverified | Complete targeted native cases when environment permits |
| Linux parity native gaps, F-022/F-027/F-028/F-031/F-032/F-037/F-038 | Broad isolated GNOME Wayland acceptance ran; exact compact layout, directed keyboard/drag, successful/progress sync, notification denial, visual Background Apps status and safe registered-profile cold launch remain unverified | Repeat only the named scenarios in an environment that exposes the required compositor/portal/network interaction; retain Implemented until complete |
| Mac exact minimum width / independent German language review | Not separately verified | Target these when changing affected layouts/copy |
| Universal/release builds and remote CI | Local arm64 development evidence only; remote workflow not executed in the prior pass | Validate separately when release work is authorized |
| v2 SP departure, F-033 | Goal approved; implementation choices open | Propose migration/compatibility design before changing formats |
| Billing/tips, F-034–F-036 | Future intention; pricing and entitlements open | Product decision and current provider/store review before implementation |

## Dated handoffs

### 2026-10-10 — Android restore admission, notification privacy and status receipts

- **B-112/F-029:** generic change events no longer release the restore service
  barrier. Its ViewModel owner explicitly resumes current-policy transport, search
  and reminder services after replacement returns or fails, keeping UI admission
  held until that resume completes. New controlled native regressions cover an
  earlier edit completing during the barrier and successful/failed pause ownership.
- **B-113/F-007/F-038:** foreground/background sync configuration each runs under
  its own guarded step, while local reminder reconciliation runs independently.
  Notification replenishment cancellation precedes optional credential reads.
  An opt-in disposable-emulator regression observes a real private notification
  removed after opt-out despite deliberately incomplete nearby credentials.
- **B-114/F-007/F-029:** private notification source revisions now include the
  existing durable restore epoch. A same-ID/title/reminder backup restore regression
  failed before the fix because the old action changed the restored task. After
  the fix both old Done/Snooze reject, unchanged task/disk/Undo state persists, and
  reopened new source identities accept. `cargo test -p momentum-core --test
  notification_actions --test notification_ledger` passed all 27 tests in this
  dirty `task/android-native` worktree. Two existing atomic deprecation warnings
  remain. No public API or task/store format changed; existing scheduled identities
  intentionally require native reconciliation.
- **B-117/F-025/F-026:** status-write failure is separate from actual sync/recovery
  state. A private synchronized latest desired receipt supports explicit local-only
  save retry; native Sync screens/footer show a localized warning, including when
  the provider is Off. The real damaged-copy recovery fixture now blocks an atomic
  status write, checks genuine exchange success and retained old bytes, then retries
  the latest typed failure and verifies restart without another network exchange.
- **Status/limits:** these Android follow-up changes are Implemented, pending the
  fresh parent-owned debug/release/native API 36/API 37 gates. No Gradle or Apple
  build was run by this subagent. Parent owns whole-workspace/generated-consumer
  and Apple checks for the shared identity change. Earlier native artifacts predate
  these fixes; no broad native, launcher, TalkBack or physical-device pass is implied.

### 2026-10-10 — Android colorful labels, real compact rows and navigation follow-up

- **Source scope:** local dirty `task/android-native`, baseline `200f686c`; Android
  presentation/preferences only. Rust already supplies normalized project/tag/group
  colors, so no task rules, store/sync fields or generated bindings changed here.
- **F-019:** saved colorful-label preference, opaque contrast-adjusted native spans
  and list icons now use those core colors. Names, checkbox marks and selected traits
  retain meaning without color. Public API 36 high-contrast query/change listener
  disables custom labels without changing the saved preference; earlier Android
  versions retain the contrast guard and explicit monochrome opt-out.
- **F-052:** View Options now offers actual Regular/Compact choices. Compact reduces
  native row padding/spacing, uses bounded visible title/metadata lines and retains
  a named notes indicator, full text semantics and 48dp controls. Regular remains a
  Material ListItem. Empty notes-only supporting slots are removed.
- **B-115/B-116:** gate4b still measured the native slider below 48dp after the first
  modifier attempt. Exact Material3 1.4.0 source measures its thumb/track, so the
  public native thumb now has a 48dp minimum. Task/list menu labels name their object,
  correcting misleading View Options labels and the ambiguous toolbar assertion.
- **B-120/F-020/F-022:** parent live German/dark/system-scale-2 inspection reproduced
  bottom-navigation overflow. Width-bounded native labels now use one visual line
  with ellipsis while retaining complete localized semantics and native font scaling.
- **Evidence boundary:** gate4b passed the earlier queue, locale, accent/palette and
  initial-loading regressions but retained five native failures on each tested API
  according to the parent run. Those artifacts predate this label/density/nav/thumb
  source. New four JVM label-contrast/policy tests, three native row/persistence tests
  and one German combined-scale navigation test are saved, unrun. No Gradle was run
  by this subagent. Gate5 plus native visual/accessibility checks remain required.

### 2026-10-10 — Android locale, accent and loading follow-up

- **Gate3 observations:** the parent implementation pass ran 55 native tests on each
  API 36/API 37 (16 KiB) artifact: 51 passed and four failed on each. Two failures
  came from a toolbar test injecting a non-UI Application configuration context into
  native window services; one reproduced a 44dp slider semantic target; the fourth
  was the separate queue fixture owned by the root implementation pass. Logs:
  `android/rust-target/api36-native-gate3.log` and `api37-native-gate3.log`.
  This is an actual failed gate, not a pass for the current dirty source.
- **B-115/F-022:** slider sizing now sits inside its description semantics so the
  semantic target includes the explicit 48dp area. The German toolbar fixture keeps
  the host Activity context, uses Android's real per-app German locale and provides
  Activity-backed Android Density at system scale 2. The debug-only test Activity
  handles locale configuration changes; fixtures restore the prior app locale.
  The existing regressions remain
  unchanged in strength. Both fixes require fresh runtime results.
- **F-021:** release lint exposed non-observable locale/context-resource reads.
  Native UI now reads LocalLocale, composes feedback before effects/callbacks, uses
  observable resource strings, and responds to actual window container width.
  Six count messages have English/German one/other plurals; selection naming avoids
  a private Compose resource collision. Four confirmed unused strings were removed.
  Two new native locale/resource regressions cover hot app-locale changes and grammar.
  The fixture changes Compose's actual owner locale instead of merely overriding
  child resources/configuration, and retains the Activity's display association.
- **F-019:** ten saved native accent choices use the established iOS seed palette.
  Android renders opaque Material primary/container/fixed roles with tone adjustment
  and readable ink; the source target is at least 4.55:1 for normal accent text.
  Separate wallpaper colors preserve the saved accent. Five JVM contrast tests and
  native preference/palette-control tests await execution; colorful task labels and
  wider visual/accessibility acceptance remain open.
- **F-042:** initial task content has static native surface placeholders and one
  polite localized loading status; there are no fake controls or animation. A new
  controlled native first-snapshot test checks status, navigation and stable Add bounds.
- **Review/limits:** platform preference review found no new correctness/privacy
  issue: atomic transforms and enum fallback defaults remain, and settings stay in
  private no-backup DataStore. Changes are local; no Gradle was run by this subagent.
  Current feature sources are Implemented/In progress pending the combined fresh gate.

### 2026-10-10 — second native gate and independent Android typography

- **Gate2:** dirty branch/build baseline still 200f686; 31 JVM tests, debug app/test APK
  build successful in 23s. Both owned API 36 and API 37 arm64/16384-page emulators passed
  all 37 native tests with zero failures in 44.574/43.485s. The set covers eight capture
  queue, ten Compose editor/list, two repository, five text import, three ViewModel
  concurrency, four transport, three reminder observations and two vault cases.
  Evidence: `android/rust-target/debug-build-gate2.log`, `api36-native-gate2.log`,
  `api37-native-gate2.log` in that output directory. App/test SHA-256 values are in
  B-110 and the Android checklist; live file hashes matched those recorded artifacts.
- **B-110/B-111:** Espresso 3.5 input injection failed on API37 because reflection of
  InputManager.getInstance no longer resolves; explicit 3.7.0/v2 Compose rule now passes.
  Controlled suspended task-open/restore and oversized SavedState input cases pass
  on both runtimes. These defect scopes have evidence; broad Android parity is open.
- **Additional live entry evidence:** warm MainActivity share, a second share, force
  stop and cold relaunch retained two private captures and the original editor.
  This was the parent implementation pass's live inspection on disposable data.
  Newly added localized waiting-capture/error surfaces inside both editor dialogs
  are later source and still require the next artifact/native gate.
- **F-022 source:** System/Sans/Serif/Monospace, saved independent 75–200% task/interface
  scales, native percentage controls/previews and reset are implemented in native
  settings/theme. Built-in fonts only; no dependency/service. Content derives from
  unscaled Material styles, preserving OS Density/non-linear font scaling without
  multiplying the interface scale into task text; controls retain 48dp minimums.
  Root/editor/import toolbar heights use the actual converted title line plus padding;
  one-line ellipsis preserves full title semantics. Localized native check actions
  avoid truncating long German Save/Create labels at combined scaling. New real-app
  German toolbar tests exercise OS scale 2 with both saved app scales 2, title bounds,
  visible 48dp actions and editor/import scrolling; their execution is still pending.
  Five JVM and six native tests were added first, but execution is pending the
  combined build while other agents ran immutable artifacts. No red/green claim.
  English/German resource XML/keys and git diff --check pass. German/combined >200%
  layouts and native typography behavior still need fresh platform evidence.
- **F-048/F-051:** native task sheet and compact bulk overflow include Tomorrow plus
  the two following localized weekdays and next week, matching the existing desktop
  contract. Source is Implemented; actual weekday gestures/Undo remain unverified.
- **Shared checks reported by implementation pass:** both Rust workspace gates
  passed 298 tests with one ignored; Mac package 164/iOS package 158 and both Xcode
  Debug products passed. Existing native/manual OS consumer limits stay separate.
  These gates precede typography/AppSearch/recurrence and are not a final release pass.

### 2026-10-10 — native Android implementation, scoped 16 KiB evidence and acceptance inventory

- **Scope/state:** dirty `task/android-native` based on `200f686c5e5c9ca9e35eb97cf434d8e54cee38a6`.
  Source-built Kotlin/Compose app reuses Rust for tasks/import/recurrence/sync and
  generated bindings. Private drafts, failure recovery, task/org/archive/search,
  bulk actions and native drag are present. Platform services provide Keystore,
  SAF backups, optional selected-provider sync, permission-aware alarm/notification
  handling and native entry points. App versionName derives from the Cargo workspace;
  versionCode derives from bounded major/minor/patch fields. API 26 minimum/37 target,
  arm64-v8a/x86_64, pinned public LibreSync/toolchain and optional external signing.
- **Defects:** B-105 actual generated Kotlin Throwable collision corrected by projection
  renaming; B-106 source context persisted independently of navigation; B-107 450 KB
  Unicode notes caused a real Compose layout crash, with bounded editor viewport and
  focused API 36 regression passing; small SavedState/private full draft avoids an
  additional source-risk Binder limit. B-108 source-confirmed validate/mutate race
  fixed through atomic Rust notification actions, with 26 targeted Rust tests passing
  before the final workspace/native gate. B-109 records the LibreSync read-only probe
  discrepancy and missing protocol contract; no live data-loss assertion is made.
- **Earlier checks:** 19 JVM tests passed before final drag/import/action changes;
  ten API 36 instrumentation tests passed before the expanded editor/lifecycle suite.
  These counts describe earlier iterations and cannot validate newer source.
- **16 KiB runtime:** owned API 37 `Momentum_Test_API37_16K`, emulator-5554, arm64,
  reported `getconf PAGE_SIZE=16384`. Eight RepositoryTest/SecretVaultTest/
  CoordinatorTransportTest cases passed on an earlier installed app after explicitly
  granting SDK 37 LAN access to its disposable local-server fixture. App SHA-256
  `a12e37e7465de9cbecc9e2660d2b5569ab41c3b8dfe586010bf6064582db5f7b`;
  test SHA-256 `c0214ae2222218f574a118d90e9bf5f1e2200ce35ddc7d75ed4e6fab72b53e78`.
  The fixture initially failed transport cases without LAN permission; the grant
  changed permission state only, with the same installed artifacts then passing.
  Newer app/notification/UI/release artifacts still require their own 16 KiB checks.
- **Emulator tooling:** its generated AVD metadata incorrectly said `target=android-0`,
  disabling HVF and failing with `qemu_mprotect: Permission denied` on macOS 27.
  Correcting only this owned AVD to android-37 enabled boot with the same API 37
  16 KiB image/emulator; old SDK metadata parsing is a suspected origin, not a proven
  global SDK defect. [Testing guidance](TESTING.md#android-source-and-native-acceptance)
  records isolated-device selection and this narrow recovery.
- **Records/limits:** all 55 feature IDs have Android capability/native-difference and
  remaining-acceptance entries. Existing platform statuses/history are preserved;
  Android remains Implemented/In progress or explicitly Planned/Not applicable.
  Missing typography, complete keyboard/automation/search/count/loading/menu scope,
  localization, native drag/clipboard/IME, TalkBack/large-text/layout, actual OS
  delivery/background/document-provider, hosted TLS and separate-device discovery
  stay visible. Current source/builds are still changing; final evidence comes next.
- **Distribution:** source recipe and local APK/AAB/CI paths do not establish F-Droid
  admission, independent reproducibility or a store release. Full license/corresponding
  source, bundle APK, remote CI and signing continuity gates remain explicit in
  [RELEASING.md](RELEASING.md#android-artifacts-and-future-store-distribution).
  No commit, push, PR, tag, artifact upload, store submission or release performed.

### 2026-10-01 — Public docs refresh: previews, status, sync guidance

- **Screenshots:** all previews recaptured from the 0.4.5 sources in preview mode, light
  appearance: macOS Today (disposable Debug copy, window capture), iOS Today and
  Upcoming (iPhone 18 Pro simulator, iOS 27.2), Linux Today, Coming Up and New Task
  rendered by the GTK app's own capture hook through the native macOS build at
  1100×760. The Nearby Devices image was retired: preview mode starts no transport.
  The hook gained `MOMENTUM_SCREENSHOT_SIZE` and now clears the backdrop state before
  rendering, so a capture launched from a terminal is not dimmed.
- **README:** previews section, platform status dated October 1, a "What's new in
  0.4" list, a condensed "How it is built", sync guidance (cadence, plain-language
  failures, Replace Server Copy, compression), the native-macOS build pointer, and the
  note that the Homebrew cask can lag a release. Screenshot notes rewritten; macOS and
  iOS READMEs updated for the current apps; PLAN.md marked historical.
- **Observed while capturing:** the Linux sidebar header truncates "Momentum" to
  "Mom…" at a 250 px sidebar on the macOS build's font metrics; worth a look on GNOME.
  The Homebrew tap's cask and `momentum-cli` formula are still at 0.4.0 because the
  release workflow's tap job has no token; the README now says the release zip is
  canonical.
- **Checks:** relative Markdown links verified by script; `cargo check -p momentum`;
  the capture hook ran for every Linux image.

### 2026-10-01 — Linux app running natively on macOS; B-094 finalize abort

- **Native GTK on this Mac:** `gobject-introspection` and `adwaita-icon-theme` installed
  with Homebrew (gtk4 4.24 and libadwaita 1.10 were present); Blueprint from a scratch
  virtualenv; resources, schemas and `MESON_RESOURCES_FILE` wired as TESTING.md now
  documents. The app runs in demo mode with the system accent and every icon; the only
  app-bundled icons are `archive-symbolic` and `tag-symbolic`, the rest come from the
  Adwaita theme GNOME and the Flatpak runtime always carry.
- **B-094:** closing that window aborted the process: `MomentumWindow::drop` touched
  the tag popover after finalization. Unparenting moved to `ObjectImpl::dispose`; GTK
  test `closing_a_window_finalizes_it_without_a_panic` added. GTK tests cannot run
  natively (GTK must own the main thread on macOS), so the test runs in CI.
- **Checks:** `cargo check -p momentum --tests` passes; iOS `ViewRenderingTests` 40
  passed; Mac package 142 passed earlier today. Native GTK app relaunched with the fix.

### 2026-09-30 — B-093: macOS crash when the last Today task is completed

- **Diagnosis:** crash report `Momentum-2026-09-30-180335.ips` (and a twin from
  2026-09-29 19:38 during a sync download): SwiftUI's outline-list coordinator
  asserted while AppKit finished a row diff. The user's Mac archives completed tasks
  at once and groups Today by tag, so the last completion empties the listing and the
  view swapped the `List` for the empty state mid-diff. A scan of a copy of the user's
  store confirmed Today has no sections and no all-done panel afterwards.
- **Fix:** `TaskListView` keeps the `List` mounted with the empty state as an overlay;
  sections are keyed by `SectionIdentity` (kind + group) instead of their offset; the
  all-done panel and Show More live in sections of their own.
- **Checks:** Mac package 142 passed (new identity test); Debug build; a demo verify
  copy driven over the CLI socket with the user's preferences completed 28 Today tasks
  to empty and refilled the list without crashing (the socket path never crashed before
  the fix either; the animated checkbox/Space paths could not be replayed because the
  screen was locked — macOS refuses synthetic input then). Signed release reinstalled
  in `/Applications`.
- **Mock test (2026-10-01):** demo copies (`MOMENTUM_DEMO=1`, temp store, `.verify`
  bundle id, `auto-archive`/`group-by tag` written to that defaults domain) driven in the
  background with the computer-use `app_*` tools and `mo --data-dir`. Pre-fix build:
  checkbox on the last task, checkbox during thirty socket inserts, and 28 socket
  completions all survived, so the user's exact trigger (an exchange on another thread,
  a selection-update guard in the trace) was not reproduced. Fixed build: the checkbox
  gesture ends in a clean empty state and the list refills. iOS `ViewRenderingTests`
  40 passed with the new empty-Today test on the iOS 27.2 simulator; the GTK test
  compiles (`cargo check -p momentum --tests`) and runs in CI. Native GTK on macOS: Homebrew gtk4 and
  libadwaita build the app; blueprint needs `gobject-introspection` (not installed) and
  Broadway is absent, so GTK UI tests stay on CI; see the memory note.
- **Pending:** the user's own gesture on their data cannot be replayed without their
  store; if the crash recurs, the next report's selection and sync state will decide.

### 2026-09-29 evening — B-092: a cut-off upload locked every device out; repair, guards, plain-language failures (F-028/F-054)

- **Incident:** the user's phone (cellular, Tailscale relay) hit the 30 s exchange
  deadline mid-upload; Nextcloud behind a streaming nginx stored the 4.85 MB partial
  body; the Mac then failed with "Invalid input length: 4849657". Full account in
  BUGS B-092. The phone's nine edits stayed pending, so nothing was lost.
- **Repair:** corrupt file and both stores backed up under the Mac's Momentum
  `backups/before-replace-2026-09-29/`; the Mac app was quit, `mo sync --replace-remote`
  (new) published the Mac's copy as version 84 with the damaged copy parked as
  `sync-data.json.damaged`; the phone (Debug build with the fixed core) downloaded it,
  re-applied its edits and published version 85 at 19:38 CDT; the Mac downloaded 85.
  Server, Mac and phone metadata agree (same ETag).
- **Core:** upload guards (`OC-Checksum`, `X-Expected-Entity-Length`, PROPFIND size
  read-back → `UploadIncomplete`), 300 s foreground / 25 s background budgets with
  20 s connect and 45 s first-byte limits, `Decrypt` vs `WrongEncryptionPassword`,
  `SyncFailureKind` on `CoreError::Actionable`/`Transient`, `replace_remote`,
  `Engine::sync_nextcloud_with_budget` and `replace_remote_sync_file`. The first
  read-back used HEAD and reported "kept 0 bytes" against the real server (nginx answers
  HEAD without Content-Length); PROPFIND replaced it. `sha1` is now a direct dependency
  of momentum-sync (already in the graph through other crates).
- **Apps:** MomentumKit `Strings.syncFailureHeadline/Remedy` shared by macOS and iOS;
  macOS popover with headline, remedy, Details disclosure, Try Again and Replace Server
  Copy… (confirmation); Linux dialog with the same and a `replace` response plus a confirm
  dialog, 31 German strings; iOS failure section with headline, remedy, Trying again…/Last
  tried, Try Again, Replace Server Copy… (confirmation) and Details; background wakes use
  the 25 s budget through `nextcloudBackgroundOperation`.
- **Checks:** momentum-sync 18 passed; core 141 passed (transport fixture answers PROPFIND);
  workspace tests excluding the GTK app pass; GTK app and tests compile
  (`cargo check -p momentum --tests`; the new dialog test runs in CI's Flatpak jobs);
  Mac package 141 passed (strings coverage test added); iOS fast lane 157 passed; iOS
  `SyncSettingsIntegrationTests` 12 passed on the iPhone 18 Pro iOS 27.2 simulator (the
  failure section is mounted on its own as `SyncFailureSection`: the whole form only
  materializes the rows that fit its viewport); Mac Debug build passed. Catalogs synced
  from instrumented builds: MomentumKit 186/186, Mac app 320 keys, iOS 379/379 German.
- **Installed:** signed Mac release 0.4.3 replaced `/Applications/Momentum.app` (previous
  copy kept in the session scratchpad) and synced on relaunch; phone Debug build 0.4.3
  (403) installed; its launch waits for the phone to be unlocked. Live: the phone synced
  version 85 with the fixed core before the UX build.
- **Remaining:** live check of the new failure section and the desktop popover/dialog
  with a real failure (no failure exists now that sync works); recommend turning on
  Compress Sync File on both devices (user's setting; not changed); Linux runtime
  unverified here.

### 2026-09-29 — iOS sync badge in the toolbar, round Add button; Morning first in Morning & Night (F-019/F-020/F-028/F-037)

- **Core:** Morning & Night groups now order Morning → Today → Evening (`group_order`);
  core, GTK and macOS tests updated (the overdue-first rule now applies within the Today
  group). GROUPING.md revised.
- **iOS:** `SyncStatusPresentation` (main-actor) is the single source for the symbol and
  wording; `SyncStatusToolbarButton` sits in every list's navigation bar (spinner while
  syncing, provider symbol in the accent color, orange when attention is needed) and opens
  Settings › Sync. A fixed capsule beside Add task was built, installed, and then removed
  at the user's request; the text status row at the end of the list (`SyncStatusLink`)
  stays, so the German strings for the capsule are now stale in the catalog. The footer
  row is its own section with 6 pt section spacing and no vertical row insets, so it sits
  just under the last task rather than a full inset-grouped gap away.
- **iOS Add task (F-019/F-020):** the floating control is now a round plus button
  (`FloatingAddTaskButton`): accessibility label "Add task", hover help, Large Content
  Viewer at accessibility text sizes, a 44 pt minimum target with a circular content
  shape, the contrasting on-accent ink and the existing press/reduced-motion policy. The
  render test asserts the circle (about 58 pt; a 44 pt inner frame first produced a 74 pt
  slab), a height of 44–64 pt, and that the plus glyph itself grows at AX5, measured from
  the dark render where the only white ink is the glyph.
- **Checks:** core 141 passed; GTK compiles; macOS package 140 passed after rebuilding
  the core (a stale xcframework first failed the order test). iOS view lane on the
  iPhone 18 Pro iOS 27.2 simulator: `ViewRenderingTests` 39, `StoreRecoveryIntegrationTests`
  3 and `SyncSettingsIntegrationTests` 11 passed (badge tinted red in the fixture and the
  ink read back; Off renders nothing). The signed Debug build (0.4.2, build 402) installed
  and launched on the user's iPhone 17 Pro Max with the accent badge, the tightened list
  footer and the round Add button. Demo mode keeps sync Off, so the badge was not seen in
  the simulator; no live confirmation from the device yet.
- **Lessons:** wrapping a control in `NavigationStack` inside the render fixture fills
  the 10 000 pt probe height and surfaces as a "caught error"; render controls bare. The
  view-lane `--filter` takes one suite; regex alternation runs 0 tests and the runner
  still exits 0, so read "Executed N tests" before chaining an install.

### 2026-09-29 — weekday moves on every platform, iPhone landscape sidebar, desktop parity (F-025/F-051/F-052/F-053)

- Same dirty worktree as the iOS handoff below; local changes only.
- **Core:** `Engine::move_to_day(ids, day)` with `Message::MovedToDay`/`TasksMovedToDay`
  (the UI names the day); the internal `move_to_day` takes a closure. Core test covers a
  weekday target, the batch message, one undo and an invalid day.
- **Context menus:** the Move To submenu on Linux (`ctx-in-2-days`/`ctx-in-3-days`),
  macOS (`AppState.moveInDays`) and iOS (`OrganizationCommand.day`) lists the two days
  after tomorrow by weekday name, computed from `day_offset` and `day_label`. GTK test
  asserts the submenu order and the move; macOS and iOS package tests cover the move and
  the toast wording; Linux/macOS toasts reuse "Moved to …" with the day name.
- **iPhone landscape:** `TaskWorkspacePolicy.presentation` now depends on width alone
  (≥ 700 pt) and `TaskWorkspace` draws the sidebar and list side by side itself in a
  compact size class; policy test for an 874-point compact width. Portrait view tests
  keep their 390-point expectations. Rotation on a device or simulator not exercised.
- **Desktop parity from the mobile pass:** View Options › Layout (Regular/Compact) on
  macOS (`TaskRowView`) and Linux (`row-density` GSettings key, `compact-row` style
  class, GTK test); sync cadence halved on both desktops (150 s idle, 10 s debounce).
  Pull-to-refresh and Liquid Glass headers have no desktop equivalent; grouped menus,
  background sync and on-page view options already existed there.
- **Checks (2026-09-29):** core 141 passed (1 ignored) and CLI 27 passed; GTK app
  and tests compile (`cargo check -p momentum --tests`), rustfmt clean, `msgfmt` and
  POTFILES pass; macOS package 140 tests in 32 suites passed and the Debug app built,
  catalogs 305/305 and 160/160 German; iOS package lane 155 tests in 23 suites passed,
  the app built for the iPhone 18 Pro (iOS 27) simulator, and the view lane's
  `ViewRenderingTests` (39 tests, including the new 874-point landscape test that
  finds both columns) passed after one fix to the test itself. Simulator inspection:
  the Move To submenu lists Tomorrow, Thursday, Friday, Next Week. Not verified: the
  GTK tests at runtime, a Mac live look at the Layout picker and weekday items, device
  rotation, German rendering of the new items.

### 2026-09-29 — iOS: pull-to-refresh, on-page View Options, 2× sync cadence (F-025/F-037/F-050)

- Worktree on `task/macos-app-updates-a4f5d9` at `27bf43b` (= main, 0.4.2), dirty; local
  changes only.
- Requested items already present in 0.4.2 and confirmed in the iOS 27 simulator with
  demo data: Upcoming is one section per day (Tomorrow, Friday, Monday…); the task context
  menu is grouped with a Move To submenu (Morning, Evening, Tomorrow, Next Week, Project);
  adding a task opens one full editor (Title, Project, Schedule, Tags, Notes) and no other
  sheet; Settings › Sync › Sync in the background exists. The phone last received 0.4.0
  (2026-09-20), which explains the "two views" and the ungrouped Upcoming.
- **New:** `.refreshable` on every task list → `MobileAppModel.pullToRefresh` (reload
  external changes, one exchange with the selected provider, status refresh, redraw);
  the ••• toolbar menu is now View Options with Group By (disabled in Upcoming), Sort By,
  Order and, in Upcoming, the 7/30-day range, as titled submenus persisted under the same
  keys as Settings › Task Lists; cadence halved to 10 s coalescing, 150 s idle poll and a
  15-minute background floor. German "View Options" added.
- **Checks:** package lane 153 tests in 23 suites passed with the new cadences; iOS app
  Debug build for the iPhone 18 Pro (iOS 27) simulator; View Options and the Move To
  submenu inspected there; in Upcoming the Group By submenu opens with every choice
  greyed and the Upcoming range appears. View-lane `TaskMutationIntegrationTests`, with
  the new Off-path pull-to-refresh test, passed on the same simulator
  (`views-1790715621102160000.xcresult`). iOS catalog 366/366 German. Not verified: the
  live pull gesture with a real provider, a real background wake, German rendering of
  the new menu.
- **Follow-up the same day:** pull-to-refresh exists only while a provider is selected
  (`PullToRefresh` modifier); Settings › Sync gained a Background section holding the
  "Sync in the background" switch (disabled with a note for LibreSync) and the Options
  section lost its copy; `momentumNavigationCanvas` now keeps the Liquid Glass bar with
  the soft top scroll-edge effect instead of B-039's opaque surface, and the root tab
  view hides only the bottom edge effect; task rows use 7 pt List insets (was the
  system 11) with 3 pt title/metadata spacing, and View Options › Layout adds Compact
  (2 pt insets, one-line metadata, two-line titles) under the shared `row-density`
  key (default regular, covered by the macOS package defaults test); Compact rows also
  drop the 44-point minimum row height to 36 while the checkbox keeps a 44-point hit
  area. iOS Debug build succeeded; the whole view lane passed on the iPhone 18 Pro
  simulator (93 tests, 2 intentional skips, `views-1790716093266670000.xcresult`) with
  the glass header; catalog 372/372 German. Simulator inspection: the list scrolls
  visibly under the glass title, Regular rows are tighter, View Options › Layout
  switches to Compact. Not verified: German rendering of the new rows, Dynamic Type at
  accessibility sizes with Compact, VoiceOver on the shorter rows.

### 2026-09-29 — Linux and iOS: grouped context menu, Coming Up note, Search, background sync (F-016/F-045/F-047/F-048/F-049)

- Worktree `.claude/worktrees/pull-latest-code-70308a` on `task/macos-app-updates-a4f5d9`
  at `26fa1b5` (= main, the 0.4.1 release), dirty; local changes only, no commit or push.
- **Shared core:** `slot_of_tag_names` (UniFFI export) hands native menus the Morning/
  Evening tag rule so no Swift duplicates it; a core test compares it with `task_menu`.
- **Linux:** the task context menu is act / plan (Plan for Today, a `gio::Menu` Move To
  submenu: Morning or Today, Tonight or Today, Tomorrow, Next Week, Project…) / Repeat /
  Delete, and every `ctx-*` action now acts on the whole selection when the clicked row is
  selected (`selection_or`). The empty search title is "Search". New GSettings key
  `background-sync` (default on) with a Preferences › Desktop switch gates the 300 s timer,
  the 20 s debounce, the startup sync and the LibreSync transport on `is_visible()`;
  `sync_availability_changed` catches up when the window returns. gettext: new msgids with
  German entries, "Search Everything" removed; `msgfmt --check` and POTFILES pass. GTK
  tests: submenu order, subtask exclusion, selection behaviour, the sync gate and the
  preference binding — **compiled here (`cargo check -p momentum --tests`), not run on
  Linux**; CI's Flatpak job runs them.
- **iOS:** `TaskActionsMenu` grouped with a Move To submenu (Project as a nested submenu)
  and Add Tag holding New Tag…; Today/slot labels come from `dueDay == today()` and the
  core's slot rule. Search prompt "Search". Settings › Task Lists footer says Upcoming is
  always grouped by day (the picker is global). Background sync: `PrefKey.backgroundSync`
  toggle in Settings › Sync, `BackgroundSyncPolicy` (30-minute floor), a second
  `BGAppRefreshTask` `com.codedbydan.Momentum.ios.sync.refresh` registered and submitted
  beside the notification refresh, `MobileAppModel.syncInBackground` and
  `NextcloudSyncState.syncInBackground`, which bypasses only the foreground term and
  cancels the operation when the wake expires. iOS catalog synced from a simulator build,
  361/361 German. Selection-mode drag already carries the whole selection (F-011) and was
  left as is.
- **Checks:** core 140 passed; macOS package 139 passed; macOS Debug build; iOS app
  Debug build for the simulator succeeded; iOS fast lane
  `NextcloudSyncStateTests|BackgroundSyncPolicyTests` 25 tests in 2 suites passed after
  the expiry path was corrected to cancel the operation explicitly (the first version
  hung the fixture); the whole fast lane then passed 153 tests in 23 suites. The view
  lane's `SyncSettingsIntegrationTests` (the screen that hosts the new toggle) executed
  10 tests with 0 failures on an iOS 26/27 iPhone simulator
  (`views-1790629536643666000.xcresult`). Not done: a
  simulator inspection of the new menu and settings rows, a real system wake, a Linux
  runtime run.

### 2026-09-28 — macOS toolbar, Coming Up by day, multi-drag, one window, Move To menu, background sync, 0.4.1 (F-003/F-037/F-045–F-049, B-091)

- Worktree `.claude/worktrees/pull-latest-code-70308a` on `task/macos-app-updates-a4f5d9`,
  base `175f2bc`, dirty; local changes only. No commit, push, tag or release.
- **Shared core (Linux/macOS/iOS):** `listing::listing` returns one `SectionKind::Day`
  section per day for Coming Up, soonest first, and `group_listing` skips Coming Up, so
  Group By never applies there; rows in Coming Up no longer carry the repeated day label
  (`task_row`). Core tests rewritten for the contract (day order, Tomorrow first, dates
  past a week, all five modes ignored). `mo upcoming` is unaffected (own query).
- **macOS:** single `Window(id: "main")` scene plus `ToolbarCommands`; identified
  customizable toolbar items; Group By picker disabled in Coming Up; grouped context menu
  with a Move To submenu; `dragContainer`/`dragContainerSelection` with one
  `TaskTransfer` per lifted task; search prompt and empty title "Search"; Settings › Sync
  "Sync in the background" (default on) gating the periodic cycle, the debounced upload
  and the LibreSync transport on `AppState.mainWindowVisible`, reported by the content
  view, the window close notification and the background launch path. Five German
  strings added; "Search Everything" removed from both catalogs.
- **Linux:** `win.group-by` is now a stateful SimpleAction mirrored to GSettings so it can
  be disabled in Coming Up; the Coming Up UI test asserts the Tomorrow heading, the
  disabled/re-enabled action and unchanged headings under Group By. GTK app and test
  targets compile on this Mac; **not run on Linux**.
- **Version:** `build-aux/release.py bump 0.4.1` set Cargo.toml/Cargo.lock, meson.build,
  macOS and iOS project.yml (the script now covers `ios/project.yml`, build 40001),
  CHANGELOG and metainfo; `release.py check` passes.
- **Checks (2026-09-28, this dirty worktree):** `cargo test --workspace --exclude momentum`
  all green (core 139 passed, 1 ignored; CLI 27; others as listed); `cargo fmt --check`
  clean; `cargo check -p momentum --tests` passes; `swift test` (swiftbuild) 139 tests in
  32 suites passed, NearbySync opt-in skipped; Xcode Debug build succeeded; compiled
  German resource check and `localize.py --require-complete` pass (302 app / 159 package).
- **Live inspection (isolated demo copy with a `.verify` bundle id, background AX only):**
  Coming Up rendered Tomorrow / Thursday / Sunday sections with no repeated day on rows;
  the Group By submenu items read disabled in Coming Up and enabled in Today; View lists
  Customize Toolbar…, which read enabled once the list had focus, but an AX press did not
  show the palette and the check was abandoned because activating the copy stole the
  user's keystrokes. Not live-verified: the palette itself, the Dock reopen (fix is
  structural: a `Window` scene cannot present twice), the Move To submenu rendering, a
  real multi-selection pointer drag, and a timed background sync pause. Two
  pid/bundle-id AppleScript queries mistakenly reached the user's installed Momentum
  app (its View menu was opened and closed); no data was changed.
- **Next:** manual Mac checks of the four unverified items above; run the Linux UI test
  on a Linux/Broadway host; iOS: disable its grouping control in Upcoming (F-045) and
  re-run the Upcoming acceptance that assumed plain sections.

### 2026-09-20 — stale Morning loading state fixed (F-003/F-004/F-018/F-039, B-090)

- The conditional Morning detail could finish loading with `viewExists == false` after a
  sidebar-to-detail race, then return before accepting the completed snapshot. That left the
  disappearing screen's local snapshot nil and allowed “Loading tasks” to remain indefinitely.
  `TaskScreen` now accepts every completed snapshot before applying its existing dismiss or
  workspace-fallback policy. The same correction covers Evening and deleted project/tag routes.
- A host-based SwiftUI regression reproduced the missing assignment and stuck loading state
  before the fix, then passed after it. A companion test drives the compact sidebar into a
  valid Morning destination and verifies its task appears. The complete portable lane passes
  156 tests in 23 suites. The native view/integration lane passes 95 tests with two intentional
  opt-in skips on iOS 27 (`views-1789915849541309000.xcresult`) and iOS 26.5
  (`views-1789915881809201000.xcresult`). No XCUI test or production data was used.
- A fresh Xcode 27 signed device build completed, but dip17pm changed from available to
  unavailable before CoreDevice could begin installation. The install request failed without
  modifying the existing app, so the physical device still has the preceding build. Reconnect
  and unlock it before installing this correction; no physical-device acceptance is claimed.
- Work remains local on dirty `task/ios-app` at base
  `7ec82e93271fdddfae7dce5731bdec12a2ec141b`; no reset, commit, push or release occurred.

### 2026-09-20 — optimized F-044 build installed and launched on dip17pm

- A fresh signed Debug device bundle was built from the current dirty `task/ios-app`
  worktree with Xcode 27 and automatic development signing, then installed over the
  existing dip17pm app while preserving its data container. Bundle readback was
  `com.codedbydan.Momentum.ios`, version `0.4.0`, build `1`.
- CoreDevice launched the new installation and confirmed Momentum running as PID 22544
  from the new bundle URL. Per the user's request, this was build/install/launch only:
  no device tests, fixture population, task inspection, sync connection, data reset,
  commit, push or release occurred.

### 2026-09-20 — lazy task-list indexing and measured first-load performance (F-001/F-003/F-004/F-039/F-044, B-055/B-089)

- Investigation of slow task loading found that every non-search `Engine::listing` call
  eagerly built the global `SearchIndex`: it lowercased all live titles, notes, project/tag
  names and deserialized both archive tiers before Today, Upcoming, project or tag rows could
  render. The existing cache was already mutation-aware; the defect was when it was built,
  so no second persisted or SwiftUI snapshot cache was introduced.
- The shared engine now builds that index only for Archive; Search retains its dedicated
  cached path. Startup recurrence deduplication checks archive entity-map IDs directly rather
  than deserializing every archived task. A focused test failed on the eager Today behavior
  before the fix, then passed with Archive still creating the cache. Archived-repeat coverage
  preserves the no-respawn rule across old/minimal archived payloads.
- The opt-in Release unit/view benchmark now times a cold persisted-store reopen, startup
  recurrence checks and the actual first actor/core/native snapshot, not only repeated reads
  of an already-created array. With 1,000 imported Today tasks it passed at 80.811 ms on
  iOS 27 (`ios/DerivedData/TestReports/performance-cold-27-20260920.xcresult`) and 67.001 ms
  on iOS 26.5 (`performance-cold-265-20260920.xcresult`), both under the new 100 ms guard.
  These simulator measurements establish the local data-to-first-snapshot boundary; they do
  not claim physical-device, launch-animation or network-sync timing.
- Fresh generated Apple core artifacts and the portable mobile lane pass: 156 tests in
  23 suites. The complete native view lane passes 93 tests with two intentional opt-in
  skips on iOS 27 (`views-1789914770554241000.xcresult`) and iOS 26.5
  (`views-1789914801803173000.xcresult`). The Rust workspace passes 23 CLI tests,
  131/132 core tests with one manual latency sample ignored, 21 notification-ledger tests
  and all remaining workspace/doc tests. MomentumKit passes 136 tests in 32 suites with
  the opt-in nearby test skipped. The runner's 12 self-tests pass, localization reports
  364/364 German entries, and the full generic iOS Simulator app build succeeds.
- Two existing day-movement tests assumed Tomorrow and Next Week differ. On Sunday both
  correctly resolve to Monday, so the core regression now conditionally undoes only a real
  second move and the native integration uses a fresh task for Next Week. Both focused tests
  and the complete suites pass without changing production scheduling behavior.
- Work remains local on dirty `task/ios-app` at base
  `7ec82e93271fdddfae7dce5731bdec12a2ec141b`; no reset, commit, push or release occurred.

### 2026-09-20 — F-043 build installed and launched on dip17pm

- After the user unlocked dip17pm, the previously verified signed production bundle was
  installed over the existing app and launched. Bundle readback before installation was
  `com.codedbydan.Momentum.ios`, version `0.4.0`, build `1`; CoreDevice then confirmed a
  live Momentum process at the new installation URL. The app container was preserved.
- No device tests, fixture population, sync connection, task inspection, data reset,
  commit, push or release occurred. Simulator and automated evidence for F-043/B-084–B-088
  remains in the preceding 2026-09-19 handoff; process readback does not claim physical
  touch, layout, network-provider or accessibility acceptance.

### 2026-09-19 — compact sync, transient feedback and colorful list metadata (F-004/F-017/F-019/F-020/F-025/F-026/F-028/F-039/F-043, B-016/B-084–B-088)

- Dirty local `task/ios-app` at base `7ec82e93271fdddfae7dce5731bdec12a2ec141b`
  now gives every configured iOS provider a **Test Connection** action. Nextcloud uses a
  cancellable authenticated read-only WebDAV probe, including account-root success when
  the configured collection does not exist. LibreSync returns an outbound cycle ID and
  completes only the matching test, including event-before-return, timeout, cancellation
  and provider-transition handling. Neither path changes tasks, pending operations or
  persistent last-sync status.
- Task screens move sync state to a compact 44-point footer after list content and keep
  Add Task in a stable bottom-trailing overlay without a full-width background. One
  root-owned Liquid Glass toast now presents operation results: 3.5-second information,
  5-second exact-batch Undo and persistent focused `SaveFailed`. Projects and tags use
  fully filled saved-color symbols and display canonical unique unfinished-family counts;
  Increase Contrast, Differentiate Without Color and Colorful Labels fallbacks remain.
- Fresh UniFFI preparation passes. The portable iOS lane passes 156 tests in 23 suites.
  The complete native view lane passes 93 tests with two documented opt-in skips on iOS
  27 (`ios/DerivedData/TestReports/views-1789851438050310000.xcresult`) and iOS 26.5
  (`views-1789851495540195000.xcresult`). The real loopback transport lane passes eight
  tests with one hosted-TLS skip on iOS 27
  (`transport-1789851540899726000.xcresult`) and iOS 26.5
  (`transport-1789851590318444000.xcresult`). No XCUI or ViewInspector is present.
- `cargo test --workspace --exclude momentum` passes after granting its isolated CLI
  Unix-socket fixtures local socket access: 23 CLI tests, 129/130 core tests with the one
  manual latency sample ignored, and all remaining workspace/unit/doc tests pass. The
  first sandboxed attempt failed only because five socket fixtures received
  `Operation not permitted`. MomentumKit passes 136 tests in 32 suites after its event
  fixtures adopted the additive LibreSync cycle IDs. The runner's 12 self-tests pass,
  iOS localization is complete at 364/364 German entries and `git diff --check` passes.
- Hosted Nextcloud still requires disposable `MOMENTUM_NEXTCLOUD_TEST_*` credentials;
  separate-device Bonjour/LibreSync and spoken assistive technology remain unverified.
  Loopback transport does not establish those boundaries. No personal sync connection or
  task store was used.
- A warning-free generic simulator build succeeded and the isolated iOS 27 demo was
  installed, launched and visually inspected. It confirms the continuous canvas and
  stable bottom-trailing Add Task capsule in the running app. A signed physical bundle
  also built successfully and reads back bundle `com.codedbydan.Momentum.ios`, version
  `0.4.0`, build `1`. Installation on dip17pm stopped before modifying the app because
  CoreDevice reported that the phone was locked and could not mount its developer disk
  image. No physical-device test or data inspection ran.

### 2026-09-19 — functional compact sidebar correction installed (F-018/F-020/F-039, B-083)

- The prior replacement button changed `TaskWorkspaceState` but did not pop the compact
  split view, matching the user's dip17pm report. Apple documents that column visibility
  is ignored after `NavigationSplitView` collapses into a single stack. The replacement
  button now invokes the detail view's native dismiss action; SwiftUI performs the same
  compact pop as its synthesized Back control and reports `.sidebar` through the existing
  preferred-column binding. The button remains root-only, so nested pushes retain Back.
- The regression now requires rendered behavior instead of accepting model state alone:
  after activating the real leading control, the sidebar marker must become visible, the
  detail marker must disappear and the binding must report `.sidebar`. It fails against
  the previous implementation and passes after the fix on iOS 26.5 and 27. Focused
  results are `ios/DerivedData/TestReports/views-1789843028168990000.xcresult` and
  `views-1789843051432737000.xcresult`; complete current-source gates pass 152 portable
  tests in 23 suites plus 90 native tests with two intentional skips at
  `views-1789843082398583000.xcresult` and `views-1789843116992846000.xcresult`.
- Localization remains complete at 353/353, all 12 runner regressions pass and
  `git diff --check` passes. A warning/error-free signed `0.4.0` build `1` was installed
  over the existing dip17pm app while preserving its container. After the user unlocked
  the phone, CoreDevice launched the corrected build, read back version `0.4.0` build `1`
  and confirmed a live Momentum process. Touch interaction is not inferred from process
  readback; no tests or data inspection ran on the phone.

### 2026-09-19 — compact Today sidebar control installed on dip17pm (F-018/F-020/F-039, B-074/B-083)

- Dirty local `task/ios-app` at base `7ec82e93271fdddfae7dce5731bdec12a2ec141b`
  now gives the compact root `TaskScreen` one leading **Show lists** button with the
  `sidebar.leading` SF Symbol and hides the split view's synthesized Back item. The
  sidebar action is injected only at the workspace root, so task/project/tag pushes keep
  their normal back navigation. English/German localization is complete at 353/353.
- The new public-API hosted regression renders the real compact workspace, verifies one
  actionable leading control and no Back accessibility element, invokes the control and
  observes the sidebar state. Complete current-source gates pass on iOS 26.5 and iOS 27:
  152 portable tests in 23 suites plus 90 native tests with two intentional opt-in skips
  per runtime. Native results are
  `ios/DerivedData/TestReports/views-1789830169875490000.xcresult` (26.5) and
  `ios/DerivedData/TestReports/views-1789830206313302000.xcresult` (27). The focused
  results are `views-1789830122195492000.xcresult` and
  `views-1789830141434207000.xcresult`, respectively.
- XcodeGen exposed B-074's remaining source: its plist properties still generated
  literal version strings. The generator and produced plist now reference
  `$(MARKETING_VERSION)` and `$(CURRENT_PROJECT_VERSION)`; regeneration plus all 12
  runner regressions preserve them. `git diff --check` passes. A warning/error-free
  signed device build reads back bundle `com.codedbydan.Momentum.ios`, version `0.4.0`,
  build `1`, and installs over the existing dip17pm app without replacing its container.
  After the user unlocked the phone, CoreDevice launched the app and confirmed a live
  Momentum process. No tests, fixture population or data inspection ran on the phone;
  device interaction beyond installation and launch is not claimed.

### 2026-09-19 — F-042 installed and launched on dip17pm (F-039/F-042, B-074)

- At the user's explicit request, the current dirty `task/ios-app` source was built for
  the paired physical dip17pm with the existing automatic development-signing identity.
  The production Momentum target was installed over the existing app and launched in the
  foreground. `devicectl` reads back bundle `com.codedbydan.Momentum.ios`, version `0.4.0`,
  build `1`, and a live Momentum process. Existing app-container data was preserved; no
  tests, fixture population, task inspection, reset, commit, push or release was performed
  on the phone.
- The required pre-install bundle readback caught B-074 recurring in the dirty source:
  `Info.plist` had returned to hardcoded `1.0`/`1` despite project settings declaring
  `0.4.0`/`1`. The signed bundle was not installed in that state. The plist again uses
  `$(MARKETING_VERSION)` and `$(CURRENT_PROJECT_VERSION)`, and a new host regression keeps
  those references from drifting. The corrected signed build completed without compiler
  warnings/errors before installation. The local strict trust check reports
  `CSSMERR_TP_NOT_TRUSTED` for the development chain; successful CoreDevice installation
  and launch are the device-acceptance evidence rather than that host trust result.

### 2026-09-19 — adaptive iOS Today startup skeleton (F-019–F-021/F-039/F-042)

- Dirty local `task/ios-app` at base `7ec82e93271fdddfae7dce5731bdec12a2ec141b`
  now replaces only the root Today's first-load spinner with an adaptive skeleton. The
  real native navigation and four-tab hierarchy remains mounted, redacted and disabled,
  so the transition retains production geometry. A section placeholder and five task-row
  placeholders use semantic system fills and scaled metrics; loaded content appears with
  a restrained 0.2-second opacity transition. Later refreshes and non-Today screens retain
  their existing presentation and never replay the startup skeleton.
- `RootView` owns one latched startup phase. Cold Spotlight/Search and reminder/Open Task
  routes permanently supersede the skeleton without consuming or replaying their route;
  a summary that selects Today remains eligible. `StoreUnavailableView` wins immediately,
  and a successful retry returns through skeleton to ready content. A deterministic
  snapshot-loader seam covers these cases without adding a second store or task owner.
- The shimmer schedule is capped at 30 fps and pauses under Reduce Motion, Low Power Mode
  or an inactive scene. Reduce Motion also removes the content fade. Placeholder rows and
  the native tab hierarchy are hidden from accessibility during loading; one localized
  frequently-updating `Loading Momentum` status is exposed instead. The production
  hierarchy returns when the first valid Today snapshot is assigned. English/German
  localization is complete at 352/352.
- Fresh current-source unit gates pass on iOS 27
  (`681FF376-73A1-4EFC-807E-E858C7B5B7C2`) and iOS 26.5
  (`6C0B4007-CD8B-49DD-BF15-9A887BC80D9D`): each runs 152 portable tests in 23 suites
  plus 89 public-`UIHostingController` native tests, with two documented opt-in skips and
  no failures. Result bundles are
  `ios/DerivedData/TestReports/views-1789827764194576000.xcresult` (27) and
  `ios/DerivedData/TestReports/views-1789827801088568000.xcresult` (26.5). The focused
  iOS 27 lifecycle capture is
  `ios/DerivedData/TestReports/views-1789827669345409000.xcresult`; the full bundles retain
  separate loading/ready attachments plus adaptive component output for both runtimes.
- The generic iOS Simulator production build exits successfully with no warning/error
  diagnostics after regenerating the current Rust/UniFFI artifacts. The 12 runner
  regressions pass and continue to reject XCUITest targets, `XCUIApplication` and
  ViewInspector. `git diff --check` and the project-shape scan pass. No physical device,
  personal store, hosted account, commit, push or release was used. Hosted screenshots
  prove component pixels and transitions; their in-process safe-area emulation is not a
  substitute for a physical-device layout or energy claim.

### 2026-09-18 — iOS navigation and interaction correction automation (F-003–F-006/F-010/F-018–F-020/F-023/F-025/F-028/F-037/F-039, B-075–B-082)

- Dirty `task/ios-app` at base `7ec82e93271f` implements eight recorded corrections:
  stable first-snapshot Add Task geometry; an adaptive leading task workspace; atomic
  Quick Add identity and root-sequenced editor routing; observer-only Sync Settings;
  iPad-only shortcut discovery; a live accent checkmark/selected trait; one selection
  affordance per row; and shared Morning & Night grouping limited to Today-style views.
  Restrained selection/success haptic triggers remain preference-controlled and their
  140–220 ms transitions remove nonessential movement under Reduce Motion.
- Both requested QA destinations were available: iOS 26.5
  `6C0B4007-CD8B-49DD-BF15-9A887BC80D9D` and iOS 27
  `681FF376-73A1-4EFC-807E-E858C7B5B7C2`. Fresh
  `python3 ios/scripts/test.py prepare` regenerated UniFFI Swift and the Apple XCFramework.
  The complete `unit` lane passed on each destination: 152 portable tests in 23 suites,
  then 80 hosted SwiftUI tests with 2 intentional opt-in skips and no failures. Native
  results are
  `ios/DerivedData/TestReports/views-1789782845258366000.xcresult` (26.5) and
  `ios/DerivedData/TestReports/views-1789782886345777000.xcresult` (27).
- The runner's 10 self-tests passed and continue to reject an XCUITest target,
  `XCUIApplication` dependency or retired UI-test directory. No XCUI or ViewInspector
  test was added or run. `swift test --package-path ios/Packages/MomentumMobile` passed
  152 tests/23 suites and `swift test --package-path macos/Packages/MomentumKit` passed
  136 tests/32 suites; each has its documented unavailable nearby-runtime suite skip.
- `cargo test -p mo --test cli` passed 23/23 after rerunning outside the filesystem
  sandbox so its local Unix sockets were permitted. Both
  `cargo test --workspace --exclude momentum` and the `--all-features --all-targets`
  variant passed; the manual latency sample remained ignored by design and the only
  diagnostic was the existing unused-`mut` warning in `momentum-store` tests.
  `macos/scripts/build-core.sh --debug` completed all macOS/device/simulator slices.
  `build-aux/test.sh` could not start because this Mac has no `flatpak` executable, so
  Linux runtime behavior remains unverified rather than passed.
- `xcodegen generate --spec ios/project.yml` succeeded. Unsigned Debug Momentum builds
  reported `BUILD SUCCEEDED` for both QA simulator destinations. `git diff --check`
  passed, and every Swift file in the untracked iOS tree plus every tracked modified
  Swift file passed `swiftc -parse`.
- Remaining acceptance is deliberate: no physical-device installation/test occurred;
  no whole-app XCUI flow was used; and the affected flows still need visual/manual
  simulator inspection in portrait/landscape, light/dark, normal/Reduce Motion,
  representative Dynamic Type, iPhone/iPad shortcut presentation, leading-edge sidebar
  interaction, Quick Add sheet handoff, Sync back navigation, accent selection and
  selection-mode touch/assistive behavior. Existing F-020 spoken/alternate-input and
  F-023 external-key boundaries remain open; prior Verified feature scopes were not
  downgraded.

### 2026-09-18 — iOS native task transfer and clipboard import (F-011–F-015, B-063–B-064)

- Added `MomentumDragDropFoundationTests`, a focused shipping-app scheme with a reset
  disposable store. Its real gesture selects one task and then a two-task selection,
  drags the selection-mode SF Symbol handle onto a shipping row destination, verifies
  relative ordering and uses the visible Undo action after each move.
- The first iOS 27 native run reproduced B-063: SwiftUI List edit mode consumed the
  selection gesture before the row `.draggable` session began. Selection mode now uses a
  44-point UIKit `UIDragInteraction` handle that publishes the same custom-UTI JSON and
  plain-text proxy as shared `TaskTransfer`. Ordinary rows retain their SwiftUI drag.
- Added a compact, horizontally scrolling destination strip above the selection actions.
  Today, Morning, Evening, each project and each tag are 44-point SF Symbol targets that
  accept the same `TaskTransfer`, provide equivalent accessible buttons and animate
  targeting only when Reduce Motion permits it. A two-task payload reaches a project;
  separate native payloads reach a tag and Morning on iOS 26.5/27. F-011 and F-013 are
  Verified for iOS.
- The first long-distance destination runs exposed B-065: the redundant row context menu
  captured the selection-mode drag before it reached the strip. Context menus are now
  limited to ordinary browsing; selection mode keeps the same commands in Actions.
- The clipboard case copies content inside Momentum so iOS 26.5 and 27 exercise the
  app-owned system pasteboard. It verifies no pasteboard read when Quick Add appears,
  insertion at the native cursor, selected-text replacement, two-task multiline import,
  URL title normalization and exact original URL Notes.
- That case exposed B-064: shared URL and paragraph import discarded its source `View`,
  putting a successful Today import into Inbox. A new failing core assertion and the
  shipping failure in `/tmp/momentum-paste27-r2.xcresult` captured the defect. The
  view-aware notes helper now applies every parser branch through the supplied source;
  the public explicit notes API retains its existing behavior.
- The original combined schemes pass 2/2 with no failures or skips: iOS 26.5 in 145.198s
  (`/tmp/momentum-drag-drop26-final.xcresult`) and iOS 27 in 142.540s
  (`/tmp/momentum-drag-drop27-final-v2.xcresult`). The expanded three-test iOS 27 scheme
  passes in 254.406s (`/tmp/momentum-drag-drop27-destinations-final.xcresult`); after
  correcting the reorder gesture to target the row body rather than its nested drag
  source, the final iOS 27 scheme also passes in 260.529s
  (`/tmp/momentum-drag-drop27-destinations-final-r2.xcresult`). Its project/tag/day case
  moves two project tasks plus one tag and one Morning task. The
  corrected iOS 26.5 reorder target passes independently in 55.397s
  (`/tmp/momentum-drag-reorder26-focused-r2.xcresult`), and the complete three-test iOS
  26.5 scheme passes in 267.075s
  (`/tmp/momentum-drag-drop26-destinations-final-r2.xcresult`). F-011–F-013 are Verified
  for iOS. Real cross-app
  text/URL drag, assistive Move Up/Down invocation and marked-text IME acceptance remain
  open under F-014/F-015/F-020.
- Focused shared-core checks pass all six reorder tests plus destination routing, selected
  drag and paste/drop parsing. Generated-core preparation passes in 3.725s. The full fast
  mobile lane passes 125 tests across 21 suites in 9.267s (4.484s framework time). Native
  views pass 48 tests with two intentional opt-in skips on iOS 26.5
  (`views-1789733164414563000.xcresult`, 10.368s) and iOS 27
  (`views-1789733179955910000.xcresult`, 6.123s). Only simulators were used; dip17pm and every
  other physical device were excluded. No account, network, commit, push or release.
- The broader sandboxed `cargo test -p momentum-core --lib` run discovered 126 tests:
  105 passed, the manual latency sample was ignored and 20 IPC/Nearby/loopback transport
  cases were rejected with `Operation not permitted`. The scoped parser, destination and
  reorder regressions remained green; this environment result is not a core pass.

### 2026-09-18 — iOS completion, archive and bulk-selection acceptance (F-009/F-010, B-062)

- Added `MomentumArchiveFoundationTests`, a focused shipping-app scheme using the
  disposable demo store. It completes, reopens and completes a task again; checks that
  Archive Completed is disabled before it applies and enabled afterward; archives the
  result; and verifies one Undo restores the batch.
- The auto-archive case creates a child through the production editor, enables the real
  Task Lists preference, completes the parent, and verifies the top-level family in the
  read-only Archive. It finds the archived child through Search with its parent context
  and no Open/Complete controls, then proves one Undo restores parent and child together.
- A third shipping case uses touch selection to bulk-complete and bulk-delete every
  visible Today task, Undo each batch, switch lists without leaking the selection, exit
  with Done Selecting and confirm Archive offers no selection controls. The complete
  three-test scheme passes on iOS 27 in 143.082s
  (`/tmp/momentum-archive-selection27-final.xcresult`) and iOS 26.5 in 147.787s
  (`/tmp/momentum-archive-selection26-final.xcresult`), with no failures or skips.
  Only simulators were used; dip17pm and every other physical device were excluded.
- Shared-core coverage now explicitly combines `archiveYoung` and `archiveOld` in newest
  completion order while preserving read-only task detail. Existing regressions verify
  100-row paging, family and multi-task restoration, and automatic family archiving.
- All eight archive-filtered core tests pass. After the final view-state fix,
  generated-core preparation passes in 2.851s and the fast mobile lane passes all 125
  tests across 21 suites in 8.644s (4.045s framework time). The native lane passes 48
  tests with two intentional opt-in skips on iOS 27 (2.928s framework,
  `views-1789728053774684000.xcresult`) and iOS 26.5 (2.841s framework,
  `views-1789728071928713000.xcresult`). Swift parsing, Rust formatting, diff whitespace,
  every generated scheme XML file and Xcode scheme discovery also pass.
- A broader sandboxed core run passed 105 tests, ignored the manual latency sample and
  rejected 20 unrelated IPC/nearby/loopback cases with `Operation not permitted`; the
  scoped archive suite remained green. LibreSync work and physical-device testing were
  not resumed.
- Expanded organization acceptance applies both an existing tag and a newly named tag
  to a selected parent/subtask family. The first iOS 27 run exposed B-062: New Tag applied
  correctly but retained selection, unlike every sibling action. The production alert now
  clears selection after the awaited shared-engine result. The full flow passes on iOS 27
  in 118.447s (`/tmp/momentum-organization-new-tag27-r2.xcresult`) and iOS 26.5 in
  118.510s (`/tmp/momentum-organization-new-tag26-final.xcresult`). Existing native
  planning and family-move matrices plus shared-core batch tests complete the remaining
  F-010 action evidence; keyboard dispatch issues B-046/B-047 remain under F-023.

### 2026-09-18 — iOS notification permission boundaries (F-007/F-038, B-011)

- Added two focused shipping-app schemes around the real notification authorization
  prompt and the disposable Debug system store. Denial requires `Off in iOS Settings`
  and the Open Settings recovery action. An independent fresh grant requires `Allowed`
  plus the native planning horizon. Both clear the temporary system-test marker and do
  not enable sync, Spotlight or a personal task store.
- Both boundaries pass through their final split schemes on iOS 27: denial 20.697s
  (`/tmp/momentum-notification-permission-denial-scheme27.xcresult`) and grant 20.645s
  (`/tmp/momentum-notification-permission-grant-scheme27.xcresult`). They also pass on iOS
  26.5: denial 17.479s (`/tmp/momentum-notification-permission-denial26.xcresult`)
  and grant 17.612s (`/tmp/momentum-notification-permission-grant26.xcresult`). Each
  bundle contains one executed test with no failure or skip.
- Existing portable coordinator tests verify cancellation while unauthorized, edit
  coalescing, explicit cancellation, crash/restart and failed-readback recovery. Shared
  Rust tests cover the seven-day horizon and 59/60/61-request capacity edges. Those
  checks complement the native permission state without duplicating product rules in
  Swift.
- The installed Simulator toolchain lists no notification service for `simctl privacy`.
  Its Settings switch also rejected the cross-app XCTest tap after a real denial, even
  though the recovery destination was reachable. The two native runs therefore prove
  the denied and granted boundaries independently, not an uninterrupted Settings
  transition. That transition remains manual/physical acceptance. Only simulators were
  used; dip17pm and every other physical device were excluded.
- Final generated-core preparation passes in 2.827s. The fast lane then passes all
  125 tests across 21 suites in 9.133s (4.482s framework time). Swift parsing, every
  generated scheme XML file, Rust formatting, diff whitespace and Xcode scheme
  discovery also pass.

### 2026-09-18 — iOS planning and recurrence acceptance (F-007/F-008)

- Added `MomentumPlanningFoundationTests`, a focused shipping-app scheme backed by a
  fresh disposable store. Its reminder case enables the default 09:00 time, opens and
  selects None, at time, 5/10/15/30 minutes, 1 hour and 1 day before, saves one day,
  reopens, then clears time and verifies the task remains scheduled as a plain due day
  with no reminder.
- Its recurrence case switches the native picker through Daily, Yearly and Monthly,
  verifies singular interval labels, visits same-date and last-day monthly rules, saves
  a paused last-Friday rule, reopens the exact description/state and stops recurrence.
  Its validation case clears the default Monday-Friday selection, receives the core's
  `Pick at least one weekday` error, selects Monday and saves successfully.
- The complete three-test scheme passes with no failures, skips or runtime warnings on
  iOS 26.5 (`/tmp/momentum-planning-foundation26-final.xcresult`, 3/3, 176.212s). The
  same cases pass individually with no failures, skips or runtime warnings on iOS 27:
  reminder 69.251s (`/tmp/momentum-planning-foundation27-reminder-r1.xcresult`), repeat
  controls 70.401s (`/tmp/momentum-planning-foundation27-repeat-r1.xcresult`) and weekly
  validation 38.550s (`/tmp/momentum-planning-foundation27-weekly-r1.xcresult`). No
  physical device, account, network or personal task store was used.
- The retained portable suite already round-trips cycle, interval, start date, pause and
  each monthly rule. The full shared-core pass in this worktree verifies day-move
  time/reminder clearing and Undo, deterministic recurrence identities, weekly/monthly/
  yearly rules and newest-missed catch-up: 124 tests pass with one intentional manual
  performance sample ignored, followed by 21/21 notification-ledger tests.
- The localized editor case enters 14:30 with German 24-hour wheels, saves into the
  disposable demo store, relaunches in English, verifies the same hour/minute, clears
  time and reopens the task with its scheduled day intact. It passes on iOS 27
  (`/tmp/momentum-planning-locale27-r5.xcresult`, 1/1, 34.794s) and iOS 26.5
  (`/tmp/momentum-planning-locale26-r1.xcresult`, 1/1, 32.597s). Stable editor
  accessibility identifiers keep the test independent of translated labels.
- After that production-source change, preparation passes in 3.04s; the fast suite
  passes 125 tests/21 suites in 4.333s framework time (8.898s lane). Native views pass
  48 tests with two intentional opt-in skips on iOS 27 (2.922s framework,
  `views-1789723645534160000.xcresult`) and iOS 26.5 (2.873s framework,
  `views-1789723661320383000.xcresult`). Only simulators and disposable stores were used.

### 2026-09-18 — iOS source-aware task creation acceptance (F-006/F-020, B-061)

- `MomentumTaskCreationContextTests` launches the shipping app with the disposable demo
  seed and enters More Details from Today, Home, urgent, Morning and Evening. It verifies
  the scheduled Today default, selected project and selected tag before creation, then
  proves each created task remains in its source destination. Morning and Evening also
  verify the scheduled default before the Rust core applies the exclusive slot tag.
- The initial iOS 27 run passed the Today, tag and both day-period paths but could not
  inspect the selected project: the native picker exposed an empty accessibility value.
  `TaskEditor` now gives that picker a stable identifier and the visible selected project
  as its accessibility value; the focused Home regression then passed.
- The complete three-test shipping scheme passes without failures, skips or runtime
  warnings on iOS 27 (`/tmp/momentum-task-creation-context27-final.xcresult`, 3/3,
  76.019s test operation) and iOS 26.5
  (`/tmp/momentum-task-creation-context26-final.xcresult`, 3/3, 76.733s). The pre-fix
  accessibility failure is retained in
  `/tmp/momentum-task-creation-context27-red-r2.xcresult`. No physical device, network,
  account or personal task store was used.
- A fourth focused shipping flow creates a complete draft, chooses Home, retains the
  Today schedule, enters a 90-minute estimate, selects `urgent`, creates `Zebra`, `Alpha`
  and `Middle`, and enters multiline notes. It then terminates the app, relaunches the
  same disposable store without reseeding it, finds the task in Search and verifies every
  value after reopening. It passes on iOS 27
  (`/tmp/momentum-task-editor-mapping27-r5.xcresult`, 1/1, 57.236s test) and iOS 26.5
  (`/tmp/momentum-task-editor-mapping26-r1.xcresult`, 1/1, 59.142s test operation), with
  no skips or runtime warnings. The portable `fullFormRoundTripsAndPreservesTagOrder`
  regression in the complete fast pass separately proves retained and newly created tag
  ordering at the shared model/core boundary.
- The editor safety flow saves `Original note`, reopens the task, uses Copy the note and
  Command-V to prove the system pasteboard received the exact note, then cancels that
  pasted title and confirms the original task remains. A final reopen clears the entire
  title and verifies Save becomes disabled. It passes without failures, skips or runtime
  warnings on iOS 27 (`/tmp/momentum-task-editor-safety27-r2.xcresult`, 1/1, 60.176s
  test operation) and iOS 26.5 (`/tmp/momentum-task-editor-safety26-r1.xcresult`, 1/1,
  61.500s).
- The task-family action flow selects the demo parent, invokes Copy Title through the
  shipping keyboard command and proves its exact system-pasteboard value in the editor.
  It adds `Bring insurance card`, moves the selected parent with the native project
  sheet, confirms parent and child in Momentum, then duplicates the parent through the
  editor. It passes without failures, skips or runtime warnings on iOS 27
  (`/tmp/momentum-task-family-actions27-r2.xcresult`, 1/1, 48.600s test) and iOS 26.5
  (`/tmp/momentum-task-family-actions26-r1.xcresult`, 1/1, 49.163s). The new Rust
  regression proves the child inherits its parent's project and that moving and undoing
  the parent changes and restores the whole family. The full `momentum-core` run passes
  124 tests with one intentional manual performance sample ignored; all 21 integration
  tests pass. No physical device or personal task store was used.
- Final generated-core preparation passes in 3.028s. The portable lane passes 125
  tests/21 suites in 4.501s framework time (9.046s lane). Native SwiftUI/model suites
  execute 48 tests with two intentional availability skips and no failures on iOS 27
  (2.892s framework; `ios/DerivedData/TestReports/views-1789720557347349000.xcresult`)
  and iOS 26.5 (2.898s framework;
  `ios/DerivedData/TestReports/views-1789720574287184000.xcresult`).

### 2026-09-18 — iOS Quick Add parser and autocomplete acceptance (F-005/F-039, B-060)

- `MomentumQuickAddFoundationTests` launches the shipping app against an empty,
  disposable store. One flow creates an existing tag, enters
  `Prepare launch #existing #fresh 1h 30m`, and proves the Rust parser strips the
  metadata from the title while retaining the 90-minute estimate and both tag
  relationships across relaunch.
- The autocomplete flow creates two overlapping tag names and verifies the first
  selection, Down Arrow movement, Tab acceptance, native Return input and touch
  acceptance. The multiline UIKit editor preserves Unicode-scalar cursor positions and
  gives autocomplete priority commands for Up/Down, Tab, Return and Escape. Suggestions
  expose selected state and never require color to communicate selection.
- The complete two-test scheme passes on iOS 27
  (`/tmp/momentum-quick-add-foundation27-r2.xcresult`, 2/2, 80.567s) and iOS 26.5
  (`/tmp/momentum-quick-add-foundation26-r2.xcresult`, 2/2, 78.330s). Focused legacy
  rejected-input retry, Unicode replacement and More Details parsing pass 3/3 on iOS 27
  (`/tmp/momentum-quick-add-regression27-r1.xcresult`, 38.250s).
- XCUITest on these simulators does not deliver direct Return/Escape `typeKey` events to
  the focused multiline text view. Return is therefore exercised through its native
  text-input delegate path; the in-process native lane verifies priority Return/Escape
  responder commands are present and dispatch their actions. Arrow and Tab use hardware
  key injection in the shipping app. No physical device was used, per user instruction.
- Final generated-core preparation passes in 3.117s. The portable lane passes 125
  tests/21 suites in 4.039s framework time (9.065s lane). Native view/model suites execute
  48 tests with two intentional availability skips and no failures on iOS 27 (2.918s;
  `ios/DerivedData/TestReports/views-1789719784251416000.xcresult`) and iOS 26.5
  (2.796s; `ios/DerivedData/TestReports/views-1789719810528016000.xcresult`). No account,
  personal store, commit, push or release was used.

### 2026-09-18 — iOS project/tag organization and saved-color acceptance (F-004/F-037, B-059)

- `MomentumOrganizationFoundationTests` launches the shipping app with an empty,
  disposable store. It creates a custom-color project and tag, creates a parent plus
  subtask in the project, proves both remain independently selectable as `Actions (2)`,
  applies the tag and verifies the complete task family in both destinations.
- Project/tag symbols in Lists and project/tag grouped headings now render the saved
  color instead of a fixed secondary color. Colorful Labels off, Increase Contrast and
  Differentiate Without Color use the readable secondary-text fallback. Native trailing
  swipe actions expose the existing project/tag editors without relying on a long press.
- The flow opens both native editors to verify the saved custom-color state, terminates
  and relaunches without resetting the store, repeats the saved-state checks, confirms
  the project deletion dialog reports exactly two tasks, deletes the disposable project
  and verifies the tag remains editable. An inspected retained iOS 27 screenshot shows
  the saved-color symbols on one uniform grouped canvas:
  `/tmp/momentum-org-r7-export/8EA604E8-0352-4B47-8A1D-DFDDD220CFCA.png`.
- The exact flow passes on iOS 27
  (`/tmp/momentum-organization-foundation27-r7.xcresult`, 1/1, 100.758s) and iOS 26.5
  (`/tmp/momentum-organization-foundation26-r1.xcresult`, 1/1, 102.163s test time;
  104.118s session time). Earlier iOS 27 iterations corrected only the XCTest switch
  interaction and cleanup path; the retained run is the final product evidence. No
  physical device, account, personal store, commit, push or release was used.
- Generated Apple-core preparation passes in 3.389s. The terminal portable lane passes
  125 tests/21 suites in 4.485s framework time (9.088s including the command/build
  boundary). Native SwiftUI/model suites execute 47 tests with two intentional
  availability skips and no failures on iOS 27 (2.946s framework, 10.331s lane;
  `ios/DerivedData/TestReports/views-1789717384497012000.xcresult`) and iOS 26.5
  (2.809s framework, 6.022s lane;
  `ios/DerivedData/TestReports/views-1789717402876038000.xcresult`). The first portable
  attempt was denied access to the host Swift cache by the sandbox; the identical
  authorized command is the retained pass.
- The final management expansion also renames both contexts, verifies their custom
  colors after editing, prevents Inbox deletion, confirms tag deletion leaves the task
  family in its project, and checks the surviving project/new tag after cold relaunch.
  It then confirms project deletion reports exactly two affected tasks.
- B-066 fixes a standalone New Tag edge where Rust correctly resolved `OUTDOORS` to an
  existing `outdoors` ID but Swift then renamed that tag and cleared its color. The
  mobile actor now reports whether the Rust-returned ID was already present; no identity
  rule moved out of Rust. The focused regression passes, organization package tests pass
  7/7, and the full fast lane passes 126 tests/21 suites in 4.396s framework time.
- The expanded shipping flow passes on iOS 27 in 180.056s
  (`/tmp/momentum-organization27-final-r2.xcresult`) and iOS 26.5 in 187.383s
  (`/tmp/momentum-organization26-final-r2.xcresult`). F-004 is Verified for the approved
  simulator scope. No physical device, account, personal store, commit, push or release
  was used.

### 2026-09-18 — iOS Upcoming range and grouping acceptance (F-003)

- `MomentumUpcomingFoundationTests` launches the shipping app with the disposable demo
  seed and proves the default seven-day window includes Tomorrow while excluding a
  task 21 days away. The Tomorrow row keeps its localized due-day accessibility value
  under Morning & Night, None, Project, Tag and Time Estimate grouping.
- The same flow selects Next 30 Days through the shipping Settings screen, confirms the
  day-21 task appears with its project and date still exposed, then terminates and
  relaunches the app without resetting its store to prove the selected range persists.
  The disposable demo gained only the day-21 task needed to distinguish the ranges.
- The focused flow passes on iOS 27
  (`/tmp/momentum-upcoming-foundation27-r1.xcresult`, 1/1, 88.547s) and iOS 26.5
  (`/tmp/momentum-upcoming-foundation26-r1.xcresult`, 1/1, 82.139s). The initial
  sandboxed 26.5 invocation could not access CoreSimulator or Swift caches and exited
  before launch; the authorized identical simulator command is the retained passing
  evidence. No physical device, account, personal store, commit, push or release was used.
- Generated Apple-core preparation passes in 3.082s. The affected Rust package passes
  123 library and 21 notification-ledger tests, with its manual latency benchmark still
  intentionally ignored. The terminal portable iOS lane passes 125 tests/21 suites in
  4.408s framework time (9.689s including the command/build boundary).

### 2026-09-18 — iOS grouping, sorting, search and Archive closure (F-016/F-018/F-037)

- The shared Rust suite already owns the projection rules: five exclusive grouping
  choices, first-tag and family placement, six estimate intervals and exact boundaries,
  missing/duplicate contexts, saved colors, all five sort keys and directions, every-word
  search across title/notes/project/tags, live/archive children, caps and truncation notes.
  No duplicate Swift rule tests were added.
- `MomentumUpcomingFoundationTests` now drives Manual Order, Title, Due Day, Estimate and
  Created through the shipping Settings UI in both Ascending and Descending order, checks
  a known row pair after each selection, and proves None/Created/Descending persist after
  a cold relaunch. Its existing flow still selects every grouping and persists the 30-day
  range. Both tests pass on iOS 27 in 318.085s
  (`/tmp/momentum-presentation-upcoming27-r1.xcresult`) and iOS 26.5 in 304.594s
  (`/tmp/momentum-presentation-upcoming26-r1.xcresult`).
- `MomentumTabStateTests` now verifies the cleared Search prompt, `orca contrast`
  every-word matching, rapid replacement without a stale row, project and tag result
  navigation, and returning to the cleared prompt. The first run exposed only that a
  lazy project section needed scrolling after matching task rows; the corrected test
  passed on iOS 27 in 37.828s
  (`/tmp/momentum-presentation-search27-r2.xcresult`). The complete two-test suite passes
  on iOS 26.5 in 91.547s (`/tmp/momentum-presentation-search26-r1.xcresult`); its existing
  cross-tab state case also passed on iOS 27 in the earlier combined run before its result
  bundle was interrupted during failure cleanup.
- The complete three-test shipping Archive suite passes on iOS 27 in 143.296s
  (`/tmp/momentum-presentation-archive27-r1.xcresult`) and iOS 26.5 in 145.075s
  (`/tmp/momentum-presentation-archive26-r1.xcresult`). It proves read-only archived
  parent/child results, complete/reopen, auto-archive, list-scoped selection and Undo.
- Current native state/row evidence remains applicable: empty/all-done, offline,
  persistent error/retry, compact Add/tab placement and complete metadata semantics have
  dedicated shipping/view/accessibility tests recorded under B-015, B-016, B-048 and
  F-028. F-016 and the iOS column of F-037 are Verified for the approved simulator scope.
  Spoken VoiceOver, external input and physical-device behavior remain separate; no
  physical device, account, personal store, commit, push or release was used.

### 2026-09-18 — iOS Today and day-period foundation acceptance (F-003)

- `MomentumTodayFoundationTests` launches the shipping app with the disposable demo
  seed. It confirms an unfinished overdue task stays in Today with its local due-date
  value, the 15:30 task exposes the simulator's native 12/24-hour value, and completing
  an open task moves it beneath `Completed (1)` with a Reopen action.
- The flow then opens the only Morning task, selects it through the native list action
  menu and moves it to Evening. The vanished Morning screen dismisses back to Lists,
  its stable day-period destination disappears without confusing the separate Morning
  tag, Evening remains, and the same task appears in the Tonight destination. Stable
  `list-morning`/`list-evening` accessibility identifiers distinguish those native
  day-period links from identically named user tags without changing visible UI.
- The focused flow passes on iOS 27
  (`/tmp/momentum-today-foundation27-r7.xcresult`, 1/1, 27.893s) and iOS 26.5
  (`/tmp/momentum-today-foundation26.xcresult`, 1/1, 27.466s). Earlier r1-r6 bundles
  refined locale-safe clock matching, the counted Completed heading, duplicate visible
  names and the test interaction path; one long-press probe exposed an iOS 27 context-menu
  animation wait, so final acceptance uses the app's ordinary selection menu. No physical
  device, account, personal store, commit, push or release was used.

### 2026-09-18 — iOS independent tab state and shared refresh acceptance (F-001/F-002/F-004)

- `MomentumTabStateTests` drives the shipping app through the exact Today, Upcoming,
  Search and Settings tab bar. It leaves Today on Archive, Settings on About Momentum
  and Search with `Cross tab`, then verifies each state survives switches and mutations.
  Creating `Cross tab refresh` in Today refreshes the retained Search results; completing
  it in Search refreshes Today to Reopen while the query and navigation stacks remain.
  The flow uses native Search submission to dismiss the software keyboard before tab
  selection and a tab-bar coordinate fallback only when XCTest retains a stale hit point.
- The focused flow passes on iOS 27
  (`/tmp/momentum-tab-state27-r8.xcresult`, 1/1, 54.758s) and iOS 26.5
  (`/tmp/momentum-tab-state26.xcresult`, 1/1, 52.406s). Earlier r1-r7 bundles were
  harness probes for keyboard/tab-bar hit testing; their temporary product experiments
  were reverted and are not recorded as app defects.
- The exact iOS 27 simulator product used by the acceptance run links UIKit/SwiftUI and
  no AppKit according to `otool -L`; its symbol table contains none of MomentumKit's
  desktop AppState, CLI socket or external-change service symbols. On the same dirty
  revision, MomentumKit passes 136 tests/32 suites in 12.265s and the macOS Momentum
  Debug app builds successfully with Xcode 27 after rebuilding all shared-core Apple
  slices. No physical device, personal data, commit, push or release was used.

### 2026-09-18 — iOS offline create/edit persistence acceptance (F-001/F-002/F-006)

- Refreshed shipping-UI acceptance now covers both sides of the first foundation
  persistence case. One flow creates a task, completes and undoes it, force-terminates
  Momentum and finds the active task after relaunch. The second creates and edits a task,
  saves it, deletes and undoes it, force-terminates Momentum and finds the edited title
  after relaunch. The portable `offlineTaskPersistsAcrossReopen` regression separately
  opens the same isolated on-disk store through a new engine worker.
- Both UI tests pass 2/2 on iOS 27
  (`/tmp/momentum-offline-persistence27.xcresult`, 53.203s) and iOS 26.5
  (`/tmp/momentum-offline-persistence26.xcresult`, 48.894s) using the freshly built
  Debug app and disposable test store. Sync is unavailable in this mode, so the result
  establishes account-free local persistence without relying on transport. It does not
  claim crash-during-write recovery, physical-device storage behavior or the remaining
  broader editor/parity cases. No device, personal data, commit, push or release was used.

### 2026-09-18 — iOS morning-summary atomic editing and real delivery (F-038, B-058)

- The first real iOS 27 summary run exposed B-058: changing an inline hour/minute wheel
  wrote each component directly to preferences. Reconciliation accepted a past
  intermediate time and the shared at-most-once ledger then correctly rejected the
  intended final time for the same day. The pre-fix result is
  `/tmp/momentum-notification-summary27-r2.xcresult`.
- Settings now presents a native medium time sheet with SF Symbol Cancel/Save actions.
  Its draft remains local until Save commits the final hour and minute together. The
  summary preference observer, Rust eligibility rules and persisted daily ledger are
  unchanged. Focused Settings suites verify badge/summary separation, opt-in persistence
  and their existing contrast boundary on iOS 27
  (`/tmp/momentum-notification-settings27-atomic.xcresult`, 2/2) and iOS 26.5
  (`/tmp/momentum-notification-settings26-atomic.xcresult`, 2/2).
- `MomentumNotificationSummarySystemTests` uses the shipping notification adapter and an
  isolated Debug store. One Today task produces a real **Good morning** SpringBoard
  notification with `Today: 1 · Morning: 0 · Tonight: 0`; tapping it returns to Today,
  and a cold relaunch retains the opt-in and exact saved time. The flow passes on iOS 27
  (`/tmp/momentum-notification-summary27-r3.xcresult`, 100.790s) and iOS 26.5
  (`/tmp/momentum-notification-summary26.xcresult`, 81.800s).
- Final preparation passes in 3.154s; portable checks pass 125 tests/21 suites in
  4.378s framework time (9.156s lane).
  All 47 native view/model tests pass with the two existing intentional availability
  skips on iOS 27 (`views-1789712354629536000.xcresult`) and iOS 26.5
  (`views-1789712369303784000.xcresult`). The iOS 27 diagnostic accessibility traversal
  now opens the staged time sheet and completes all 32 screens
  (`/tmp/momentum-summary-accessibility27-r2.xcresult`, 300.124s). Its 117 raw findings
  remain tracked diagnostic candidates and are not presented as an accessibility pass.
  No device, personal store, sync account, commit, push or release was used. F-038 remains
  **In progress** only for its separately tracked background/locked-device/physical acceptance.

### 2026-09-18 — iOS notification background replenishment (F-007/F-038)

- Momentum now registers `com.codedbydan.Momentum.ios.notifications.refresh` before
  application launch completes, declares the permitted identifier and `fetch` background
  mode, and requests a short discretionary `BGAppRefreshTask` when the app enters the
  background and notification authorization permits scheduling. The request has a
  one-day minimum cadence; iOS can defer it based on system conditions.
- The handler opens the existing shared engine owner, reconciles only the local
  notification plan, installs its expiration callback before work starts, reports a
  cancelled or issue-bearing reconciliation as failed, and requests the next wake. It
  does not start Nextcloud or any other network sync. Preview, UI-test and Debug system
  acceptance stores cannot request background work.
- iOS 27 uses the new async scheduler submission API; iOS 26 uses its supported legacy
  submission path. Five portable policy tests cover allowed/denied authorization, the
  no-current-request case needed for the bounded horizon, cadence and completion. The
  full portable suite passes 125 tests/21 suites (4.061s framework time), and `prepare`
  passes in 3.097s.
- All 47 native view/model tests pass with two intentional availability skips on iOS
  26.5 (`views-1789711162778599000.xcresult`) and iOS 27
  (`views-1789711173935765000.xcresult`). Production app builds and isolated simulator
  installs/launches also pass on both runtimes, including launch-time task registration.
- Apple's Simulator does not execute `BGAppRefreshTask` launches. System-triggered
  suspended execution, timing and expiration therefore remain unverified and explicitly
  user-deferred with physical-device testing. dip17pm was not used. F-007/F-038 remain
  **In progress**; no commit, push or release was performed.

### 2026-09-18 — iOS system notification delivery/actions and cold callback crash (F-007/F-038, B-057)

- A live iOS 26.5 simulator reminder delivered through SpringBoard and exposed the
  registered **Done** action. The action mutated the isolated shared store and removed
  delivery, but the cold-launched app then crashed while UIKit saved background state.
  The exception required the call on the main thread. Source and stack inspection traced
  this to the async `UNUserNotificationCenterDelegate` bridge resuming UIKit's completion
  after leaving the main actor, not to the Rust mutation or notification plan.
- `MobileAppDelegate` now uses the completion-handler delegate form and performs the
  shared-engine action, delivery removal and UIKit completion on `MainActor`. The
  Objective-C completion is wrapped only for that one actor transfer. Invalid routes and
  actions also complete on the main actor. No task rule moved out of Rust.
- A Debug-only `--system-notification-testing` marker gives OS cold launches the existing
  disposable QA store with live notifications while keeping sync and Spotlight disabled.
  Release ignores the marker; teardown clears it. A focused model regression verifies
  arm, cold reuse and clear behavior so the system test cannot route into user data.
- `MomentumNotificationSystemTests` drives the native editor, real permission state,
  calendar-trigger delivery and actual Notification Center actions. Cold task-body
  activation, cold **Done** and resident **Snooze 1 hour** pass **3/3** on iOS 26.5 in
  `/tmp/momentum-notification-system-final26.xcresult` (343.071s) and iOS 27 in
  `/tmp/momentum-notification-system-final27.xcresult` (340.348s). The body opens the
  exact task editor, Done reaches the completed Today state after termination, and
  Snooze removes delivery while leaving the task open. Portable action tests separately
  verify one shared engine owner, deduplication, the exact one-hour replacement request
  and Done's shared auto-archive behavior.
- Final gates on the regenerated project/core pass: `prepare` in 2.828s; 120 portable
  mobile tests in 20 suites; and 47 native view/model tests on each runtime with the two
  intentional availability skips and no failures
  (`views-1789709961898217000.xcresult` on iOS 26.5 and
  `views-1789709971527465000.xcresult` on iOS 27). The result bundles report no runtime
  warnings. The native lanes compile the final Swift 6 callback bridge.
- This closes native simulator action routing and B-057's reproduced crash scope. It does
  not establish locked-device, Focus, physical-device or background-replenishment
  behavior. Physical testing remains explicitly user-deferred, and dip17pm was not used.
  F-038 remains **In progress**. No commit, push or release was performed.

### 2026-09-17 — iOS system App Intents acceptance (F-031, B-056)

- Actual Shortcuts.app acceptance now invokes all five Momentum App Shortcuts on both
  supported simulator runtimes. Discovery/Create, Find, Complete, Plan for Today and
  Open Task pass **5/5** on iOS 26.5 in
  `/tmp/momentum-appintents-all-actions26.xcresult` (147.090s) and **5/5** on iOS 27 in
  `/tmp/momentum-appintents-all-actions27.xcresult` (180.360s), with no failures,
  skips or runtime warnings. Create persists after relaunch; Complete changes the real
  task; Plan selects an unscheduled task and moves it to Today; Open foregrounds the
  exact editor; cold Find returns the exact task through a visible system dialog.
- The first Plan probe reproduced B-056: `MomentumTaskQuery` suggested `.today`, so
  the system picker could not offer an unscheduled task. Suggestions now use the
  shared `.all` active-task scope. Find also returns a localized count/title dialog
  while preserving its machine-readable task-entity array. English and German app
  catalogs contain the new result strings.
- A Debug-only `--system-app-intents-testing` mode keeps system-launched cold intents
  on the disposable UI-test store across process launches. It disables notifications,
  Spotlight and sync through the existing isolated launch policy; Release ignores the
  marker, and test teardown clears it. The focused launch-mode integration regression
  passes on iOS 27. Simulator logs show Plan and Find executing without foregrounding
  Momentum; cold Find passes after explicitly terminating the app.
- The iOS 26 discovery failure during this pass was a test defect: the global **All
  Shortcuts** preview exposes only Momentum's first four tiles, and the helper mistook
  that row for the provider page. Generated metadata contained all five actions. The
  helper now requires the **Momentum** navigation page; focused discovery/Open passed
  2/2 before the clean 5/5 run above.
- Final regression gates after refreshed Rust bindings: 119 portable mobile tests pass;
  native view/model lanes execute 46 tests with two intentional availability skips and
  no failures on each iOS 26.5/27 simulator
  (`views-1789706958770505000.xcresult` and
  `views-1789706974629780000.xcresult`); 136 MomentumKit tests pass; and the macOS Debug
  app builds. The AppIntentsTesting target still skips only Apple's Customer OS error
  803 and is not counted as acceptance.
- F-031 remains **In progress**. The default Complete tile proves `completed=true`,
  while the `completed=false` reopen parameter is covered at the portable boundary but
  not yet by a constructed system shortcut. Simulator tooling cannot establish
  authenticated locked-device behavior, and the user explicitly deferred further
  physical-device testing. Mac cold Shortcuts invocation remains unverified. No commit,
  push, phone installation or release was performed.

### 2026-09-17 — iOS system Spotlight result acceptance (F-024)

- A live system-UI probe found that the named `MomentumTasks` index journaled data but
  did not surface a Momentum result in SpringBoard Spotlight. The shipping client now
  uses `CSSearchableIndex.default()` and keeps deletion/reconciliation scoped to
  Momentum's existing domain identifier. The normal two-second mutation debounce,
  delta updates, foreground cancellation and reindex delegate remain unchanged.
- Added `MomentumSpotlightSystemUITests`, a Debug-only acceptance lane that uses the
  disposable UI-test task store while enabling only the real Core Spotlight adapter.
  Its zero-delay test configuration avoids timing the production debounce; Release
  builds ignore the launch argument. The test creates a unique task through the
  production UI, backgrounds Momentum, opens system Spotlight from SpringBoard,
  searches for and taps the result in the **Momentum** section, then verifies Search
  is selected with the exact query and current task. It deletes the disposable task
  through the production UI so the normal index deletion delta runs before exit.
- Terminal passes: **1/1** on iOS 26.5 in
  `/tmp/momentum-spotlight-system26/Logs/Test/Test-MomentumSpotlightSystemUITests-2026.09.17_22-29-59--0500.xcresult`
  and **1/1** on iOS 27 in
  `/tmp/momentum-spotlight-system27/Logs/Test/Test-MomentumSpotlightSystemUITests-2026.09.17_22-29-00--0500.xcresult`.
  The earlier native index tests still cover exact add/update/delete and recovery;
  isolated model/UI tests cover cold and warm route semantics. No physical device or
  user task store was used. F-024 is Verified for iOS; the macOS Spotlight deferral and
  F-031's remaining App Intent actions stay separate.
- Generated-core preparation passes. The terminal fast lane passes **119 tests / 20
  suites** in 3.875s. Native view/integration coverage passes **45 tests** with the two
  intentional opt-in skips on each runtime in
  `ios/DerivedData/TestReports/views-1789702570387552000.xcresult` (iOS 26.5) and
  `ios/DerivedData/TestReports/views-1789702586434828000.xcresult` (iOS 27). The generic
  Momentum iOS Simulator build succeeds in `/tmp/momentum-ios-spotlight-final`.
- That build exposed the existing iOS 26 deprecation on styled task-subtitle `Text`
  concatenation. The row now uses SwiftUI's styled-text interpolation; the final build
  is quiet for that path and both native suites above pass with the rendered change.
  `git diff --check` is clean. No commit, push, device install or release was performed.

### 2026-09-17 — real iOS Home Screen badge acceptance (F-032)

- Added a Debug-only system-badge acceptance mode: task data/preferences remain in the
  disposable UI-test store, while notifications use the production
  `SystemNotificationCenter`. Sync and Spotlight remain disabled for the isolated store;
  Release builds ignore the launch argument.
- Test-first launch-mode coverage distinguishes ordinary UI tests, demo, production and
  the badge lane. The native test creates one Today task, grants notification access
  through the real iOS prompt, refreshes through the production coordinator, reads
  SpringBoard's actual `1 new item` icon value, completes the task and verifies the
  badge disappears.
- Fresh-install simulator runs pass **1/1** on iOS 26.5 and **1/1** on iOS 27 in
  `/tmp/momentum-badge-system-26.log` and `/tmp/momentum-badge-system-27.log`.
  The first 26.5 attempt already proved the real badge but exposed duplicate SpringBoard
  icon nodes; the regression now scopes readback to Home Screen icons. A second harness
  failure found tab selection could settle on Upcoming after returning from SpringBoard;
  the final test uses the app's verified Command-1 navigation and waits for Today.
- Existing shared/core tests cover None, due/scheduled Today, Today including overdue,
  zero hiding, family/subtask counting, permission denial, coalescing and failures.
  Physical-device delivery and system-initiated background App Intent execution remain
  outside this simulator-only result.

### 2026-09-17 — initial iOS Spotlight indexing and activation routing (F-024)

- **Implementation:** unfinished tasks project to a platform-neutral search document,
  then the initial named Core Spotlight index. The first snapshot reconciles the
  app domain; later snapshots delete only removed identifiers and index only new or
  changed tasks. A two-second cancellable debounce coalesces mutation bursts, work is
  cancelled outside the foreground, and Core Spotlight recovery callbacks can request
  all or selected current items without rewriting unchanged data on every activation.
- **Activation:** the app accepts only `CSSearchableItemActionType`, resolves the task's
  current title through the shared Rust engine, selects Search and focuses that query.
  Stale identifiers are ignored and an already-presented add draft remains intact.
- **Evidence:** test-first projection, delta, recovery, activity-decoding and route
  coverage passed. The complete fast lane passed **119 tests / 20 suites**. Native
  view/integration lanes passed **42 tests** with two intentional opt-in skips on each
  iOS 26.5 and 27 simulator. Real custom-index add/update/delete passed in
  `/tmp/momentum-spotlight-native-26.log` and `/tmp/momentum-spotlight-native-27.log`.
  Isolated production-UI cold/warm routing passed **2/2** in
  `/tmp/momentum-spotlight-activation-26.log` and
  `/tmp/momentum-spotlight-activation-27.log`.
- **Limit at this stage:** XCUITest had not yet delivered a tap from the system Spotlight
  UI into the app. The later system-result handoff above identified the named-index
  visibility problem, moved production indexing to the default system index and closed
  the iOS simulator gap. The macOS Spotlight deferral is unchanged.

### 2026-09-17 — iOS 1,000-task search/edit performance evidence (F-001, F-039, B-055)

- Added opt-in production-view search and representative short-title edit samples to
  the existing isolated 1,000-task QA fixture. Search resets through the native Clear
  Text action; edit asserts the resulting row and floating Add task button remain
  hittable and inside the app frame.
- The iOS 26.5/27 search matrix passed in
  `/tmp/momentum-ui-search-edit-matrix.xcresult`: means were **1.430 s / 0.155 s CPU /
  90.491 MB peak** and **1.571 s / 0.257 s CPU / 103.959 MB peak**, respectively.
  Wall time includes XCTest and the deliberate 120 ms debounce.
- The representative edit matrix passed in
  `/tmp/momentum-ui-edit-representative-matrix.xcresult`: iOS 26.5 mean **6.489 s /
  2.462 s CPU / 98.683 MB peak**; iOS 27 mean **6.043 s / 2.146 s CPU / 105.969 MB
  peak**. Xcode stalled collecting diagnostics after the completed iOS 27 test; a
  focused rerun passed the frame assertions and retained a correct screenshot in
  `/tmp/momentum-ui-edit-layout-red27.xcresult`. The clipped diagnostic attachment was
  not reproduced as an app layout defect. Existing B-012 invalid-frame warnings remain.
- Source audit confirms store/query work stays behind EngineWorker, Nextcloud I/O uses
  a utility detached task, and search/sync/notification/badge/Spotlight work is bounded,
  cancellable or coalesced. iOS has no desktop CLI socket/polling loop. Simulator
  measurements do not establish physical-device energy behavior; device testing is
  explicitly deferred by the user.

### 2026-09-17 — Linux desktop parity native acceptance (F-022, F-027, F-028, F-031, F-032, F-037, F-038)

- **Scope and isolation:** tested dirty worktree `task/linux-desktop-parity` at
  `/var/home/danhart/.config/superpowers/worktrees/momentum/linux-desktop-parity` on
  GNOME Wayland. The one persistent test profile is
  `/var/tmp/momentum-linux-parity.TlekM6`, with task data in `data`, keyfile settings
  in `config`, and user-data integration files in `xdg-data`. It contains synthetic
  tasks only and was preserved for relaunch evidence. No normal Momentum settings or
  task files were changed.
- **Build:** `flatpak run org.flatpak.Builder --user --install --force-clean flatpak_app
  build-aux/io.github.dan_hart.Momentum.Devel.json` exited 0. Its packaged Meson run
  passed 4/4 targets, including the workspace cargo-test target. The focused compact
  typography test passed 1/1. The focused private-D-Bus open suite passed 3 tests with
  its activation helper intentionally ignored (1).
- **Final automated verification (dirty worktree based on `7ec82e93271f`):** focused
  checks passed 8 shared count tests, 6 selected `mo open` tests, 18 typography tests,
  and 7 background-status tests. `./build-aux/test.sh` passed 264 tests with one
  intentional private-D-Bus helper ignored; portable all-features/all-targets testing
  excluding GTK passed 186 with the same one ignore. The Rust UniFFI boundary built.
  The two established Rust warnings remained (`MockDav::gets` unused and one unnecessary
  `mut`); headless GTK also emitted IBus-unavailable, null test D-Bus connection, and
  Adwaita width-pressure warnings without test failures.
- **Final static/localization evidence:** package formatting, strict temporary-schema
  compilation, POTFILES completeness, `msgfmt --check`, LINGUAS/catalog parity,
  whitespace checks and changed-document relative links/fragments passed. The rebuilt
  Devel Flatpak passed all 4 Meson targets, including the complete cargo test target; a
  fresh isolated launch then exposed 243 objects through AT-SPI with no unnamed controls
  on the main surface. The runtime lacks a supported German locale and warned that it
  fell back to C, so this post-catalog audit does not replace the earlier German layout
  limits. `Cargo.lock` remained unchanged. The host had no `lychee`, so the exact
  read-only [Python fallback command](TESTING.md#run-it) was used; it checked 33
  relative links across 9 changed Markdown files with zero missing targets or fragments.
  `msgfmt` reported 125 translated, 96 fuzzy, and 278 untranslated German messages while
  validating the catalog successfully.
- **Apple boundary limit:** `macos/scripts/build-core.sh --debug` could not create the
  XCFramework because `xcrun` and `xcodebuild` are absent; `swift test`, the accessibility
  self-test, and the localization checker could not start because `swift` is absent.
  These are unavailable checks, not inferred passes; the fallback
  `cargo build -p momentum-ffi --features momentum-core/ffi` succeeded.
- **Isolation correction:** the first custom-store launch joined the already-running
  stable app through the intentional shared LibreSync identity and copied its snapshot
  into the otherwise isolated store. No mutation command had run. Devel alone was
  stopped; only the copied files under the test directory were removed; the stable
  snapshot hash was verified unchanged. Every subsequent launch used
  `--unshare=network`. `XDG_CONFIG_HOME` and `XDG_DATA_HOME` were exported by a shell
  inside the sandbox because Flatpak replaces those two `--env` values before exec.
- **F-022:** live AT-SPI extents demonstrated independent scaling: at content/UI
  100/100 the task-title and View Options heights were 24/34 px; 250/100 produced
  58/34; 100/250 produced 24/58; and 250/250 produced 58/58. A deliberately missing
  font still exposed readable named text. Scale/font choices survived relaunch. The
  250% German pass exposed 270 named main-window objects with zero unnamed controls;
  Quick Add, New Project, and Nearby Devices also reported zero. The task editor had
  two unnamed list items, Preferences had three, and libadwaita `AdwSpinRow` scale/time
  controls did not appear on the live AT-SPI bus despite widget-level accessible
  properties. Directed keyboard input and screenshots were blocked by Wayland focus
  policy and GNOME's `ScreenshotWindow` authorization. The display/compositor expanded
  the requested 360×720 window and libadwaita reported width-pressure warnings, so the
  exact compact native layout was not observed. New parity strings were still English
  during this pre-localization build. Linux F-022 therefore remains Implemented.
- **F-031:** bundled `mo` created, found, completed, reopened, and planned synthetic
  tasks with the documented JSON shapes; live sync while Off returned the documented
  machine-readable error. GNOME SearchProvider returned the exact task plus create
  result and activated the native editor. Exact GAction and URI opening both exposed
  `Plain today` in the task editor, with identical `state.json` and `pending.json`
  hashes before/after. Missing, ambiguous, deleted/stale, and archived action requests
  were also non-mutating. Private-bus tests supplied safe stable/Devel warm, cold,
  coexistence, and real nonreply-timeout coverage. The injected activation runner
  covered rejection, disappearance, and malformed acknowledgements. Live `mo open`
  was not aimed at a custom or personal registered store. Keep Linux F-031 Implemented
  rather than treating the private bus as a full user-visible cold-launch observation.
- **F-032:** live portal calls published `9 tasks due today`, then `10 open tasks in
  Today` after including overdue work, then the neutral `Momentum is running` message.
  The choice retained `today-including-overdue` while Run in Background was disabled
  and survived relaunch. GNOME's visual Background Apps surface was not automatable in
  this session, so F-032 remains Implemented.
- **F-027 / F-028:** Off exposed neither provider group; Nextcloud exposed only its
  connection controls; LibreSync exposed only Manage/Sync Devices. Switching back
  restored the synthetic URL, user, and folder, and `cli-config.json` matched the one
  selected provider. A Nextcloud failure produced persistent Details/Retry and the
  native `Nextcloud sync is not configured` dialog. LibreSync CLI handoff returned
  requested, then Details reported `No linked devices`, with no Nextcloud fallback.
  A real successful exchange, progress-state timing, and linked-device transfer were
  unavailable in this networkless profile; retain Implemented.
- **F-037:** each native stateful action read back its saved value. Morning & Night
  rendered Today/Morning/Evening and Completed; Project rendered Inbox and Completed
  with no day-period headings; Tag used only each task's first tag and an Untagged
  bucket; Time Estimate rendered Up to 15 min, 16–30 min, 31–60 min, 1–2 hours,
  Over 2 hours, No estimate, then Completed; None left only the Completed division.
  Overdue row metadata remained visible and the saved `none` choice survived relaunch.
  Pointer drag, directed keyboard reorder/Undo, cross-group drag rejection, and visual
  high-contrast/color fallback were not available, so F-037 remains Implemented.
- **F-038:** default Off/08:00 was read before changes. Enabling and changing the time
  updated keyfile settings immediately; enabled 09:45 survived app/Preferences relaunch.
  At an eligible synthetic time the live app made one accepted
  `org.freedesktop.portal.Notification.AddNotification` call with ID `morning`, title
  `Good morning`, body `9 tasks today, 1 this morning, 1 tonight`, normal priority,
  and default action `app.today`; no second call appeared on the next timer interval.
  The live SpinRows were absent from AT-SPI, denial/failure delivery was not available,
  and new German strings awaited catalog regeneration, so F-038 remains Implemented.
- No product defect was changed during acceptance and no BUGS entry was added. Native
  observations that could not meet the full gate remain explicit rather than being
  promoted to Verified.

### 2026-09-16 — Morning & Night default and exclusive grouping (F-037, B-003)

- **Request:** Morning & Night becomes the default; Today/Morning/Evening derive from
  tags only in that mode. Project/Tag/Time Estimate ignore those divisions. This
  supersedes the earlier nested-grouping design and None default below.
- **Behavior:** one flat set of open tasks is sorted, then grouped once. Default
  sections are Today (no time-of-day tag), Morning, Evening, in that order; matching
  is case-insensitive and Morning wins when both tags exist. None is a flat list.
  Completed stays one separate section. Overdue tasks remain visible and Coming Up
  retains its date window, with due dates shown on rows instead of date sections.
  Search retains result-type separation. Explicit saved grouping choices are preserved.
- **Implementation:** shared Rust rules and smaller base-list construction; native
  GTK/SwiftUI menu/default mappings; regenerated UniFFI; English/German strings;
  tests updated to the new contract rather than the superseded section structure.
  Mobile requirements and MVP.md now reference the same exclusive-grouping contract.
- **B-003:** dual-tag drop/toggle previously treated raw tag presence as the active
  day period. Resolve the actual period and remove opposing matching tag IDs; regression
  covers mixed case, both tags, parent/subtask placement, moving groups and undo.
- **Evidence (dirty worktree based on 0c9c0bf):** default portable Rust and all-features/
  all-targets suites each pass 164 tests (72 shared-core); Swift passes 123 tests in
  29 suites, with the existing opt-in nearby-network test skipped. arm64 Debug Xcode
  build succeeds. GTK application/tests compile. Strict GSettings schema compile and
  isolated memory-backend readback confirm `morning-night` as the default.
- **Localization/quality:** compiler extraction reports complete German catalogs
  (286 app / 159 package strings); built resource checks include Morning & Night and
  Evening. Seven localization-tool tests, formatting, whitespace and changed-doc links
  pass. No new dependencies, data migration, commit or push.
- **Native evidence:** rebuilt isolated Mac preview shows only colored Home/Momentum
  project sections, combining Morning/Evening tasks and retaining overdue row dates.
  Further menu automation repeatedly reported “user changed the app”; preview left
  available without fighting concurrent interaction. Default-mode native selection,
  revised grouped gestures, spoken VoiceOver and native Linux acceptance remain open;
  core and Swift tests do cover default switching, None, family placement and undo.
- **Next:** finish native menu/keyboard/grouped-move acceptance when the UI is available;
  run the Linux Blueprint/GTK suite in a supported environment. Prior real-device
  LibreSync and Spotlight testing remains deferred by the user.


### 2026-09-16 — Group By implemented (F-037)

- **Workspace:** new local edits on the staged, uncommitted desktop baseline at
  `0c9c0bf` in `pull-latest-code-70308a`. No commit, push, scanner exception, dependency,
  data migration or mobile scaffold was added.
- **Shared core:** None/Project/Tag/Time Estimate; first valid stored tag only;
  approved six contiguous estimate intervals; alphabetical named groups; preserved
  date/completion sections, family placement, search caps and archive paging. Manual
  reordering and keyboard nudges stay inside a group and undo restores full order.
  Group metadata includes saved project/tag colors. See [GROUPING.md](GROUPING.md).
- **Linux:** native settings-backed radio submenu, persistent `group-by` preference,
  localized headings and colored project/#tag names with safe markup escaping,
  wrapping and neutral high-contrast/color-preference fallback. GTK tests compile;
  schema compilation and supported-choice readback pass. Native Blueprint/GTK runtime
  checks still require a Linux desktop/SDK (unavailable on this host).
- **macOS:** native Picker in View Options and View menu, local persistence, localized
  list sections and saved project/#tag colors. Existing color accessibility policy and
  typography apply; date context stays neutral and overdue context stays red.
- **Automated evidence:** five new core grouping regressions cover exact boundaries,
  first-tag uniqueness, subtasks, per-group sorting, metadata colors, grouping without
  writes, None restoration, reorder/nudge/undo, search truncation and archive paging.
  Portable Rust suites pass in default and all-features/all-targets configurations
  (159 tests each). Final Swift suite reports 123 tests in 29 suites passing, with the
  existing opt-in nearby-network test skipped. Final arm64 development Xcode build
  succeeds. GTK application and test binary compile; runtime tests were not run.
- **Native Mac evidence:** isolated `MOMENTUM_DEMO=1` preview with sync disabled;
  native menu selection/readback for Project, Tag and Time Estimate; screenshots
  confirm colored project and #tag headings and separate overdue context. Grouped
  rows retain the demo tasks and expected ranges. The feature has not separately
  repeated real drag gestures, spoken VoiceOver, or every font/contrast/window size;
  core reorder regressions and existing accessibility policy tests pass.
- **Localization/checks:** compiler-extracted catalogs are complete (285 app and 158
  package German entries); compiled German grouping strings and existing interpolation/
  plural/intent resources pass. Seven localization-tool tests, Rust formatting and
  whitespace checks pass. German wording has not had independent language review.
- **Mobile:** explicit iOS/Android native control, shared-core behavior, persistence,
  accessibility, reordering and test requirements recorded in GROUPING.md. Both Planned.
- **Next:** native Linux acceptance (including menu/schema resources, grouped row
  ordering, selection and color fallbacks); targeted grouped native drag/accessibility
  checks where available. Real-device LibreSync and Spotlight remain user-deferred.


### 2026-09-16 — Integration into main authorized

- User explicitly requested committing and pushing to `main`; this authorizes this
  integration, without changing the local-only default for future work.
- Remote main was fetched and matched the development base; integration can fast-forward.
- The full native Mac/shared-core work, Linux sync parity, AGENTS.md and platform ledgers
  were staged. Generated binaries, personal data/recovery files and signing identities
  remain excluded. Integration and replacement of the routing guide did not occur.
- Commit stopped at a scanner false positive; the proposed allowlist exception was
  rejected by automatic approval review and is awaiting explicit user approval. No
  exception was written and no commit/push occurred.
- Formatting, whitespace and seven localization-tool tests passed. Fresh regression
  checks passed: 24 CLI tests; Swift reported 120 tests in 28 suites with its opt-in
  network test skipped. Existing Linux native UI and deferred physical LibreSync/
  Spotlight limits remain unchanged; pushing is not verification.

### 2026-09-16 — Project guidance and parity ledger established

- Created the full AGENTS.md and three ledgers from the user's explicit decisions;
  added an outer-checkout routing guide to preserve the current development location.
- Seeded platform status conservatively from current source and recorded acceptance.
  No blanket “Verified” migration from the older “MVP implemented” description.
- Found a current source-backed gap: Linux GSettings/preferences bind independent
  `sync-enabled` and `p2p-enabled` switches, while macOS selects one provider. The user
  requested Linux parity; work is active as F-027/F-028.
- Documentation links, ledger IDs/status cells and whitespace were checked. No commit/push.

### 2026-09-16 — Linux sync parity implemented (F-027 / F-028)

- Replaced the independent Nextcloud/nearby switches with one native libadwaita ComboRow.
  Only the selected provider's settings are shown. Legacy dual-enabled preferences resolve
  to LibreSync as on macOS; no tasks, secrets or pairings are migrated/deleted.
- Manual/automatic/CLI sync respects the selected provider. Switching cancels a queued
  Nextcloud debounce, stops unselected LibreSync, and waits for an in-flight Nextcloud
  cycle to finish before starting LibreSync. Preview mode never starts a sync transport.
- Added a persistent content footer for Off/provider/progress/last-success/setup state,
  including empty lists. Failures retain Details and Retry. LibreSync lifecycle events
  now update native progress/error state rather than merely repainting a caption.
- Export/import non-secret connection settings for the desktop CLI; selected method is
  owned by native preferences. Linux keyfile resolution honors Off/LibreSync even with
  cached Nextcloud credentials and rejects unknown methods rather than falling back.
- Updated English/German UI strings, schema, user-facing sync docs and feature statuses.
- **Validation:** native GSettings provider-policy test passed using an isolated memory
  backend; two CLI policy tests and all 22 CLI integration tests passed. The first CLI
  attempt could not create sandboxed Unix sockets; the permitted isolated rerun passed.
  `cargo check -p momentum`, `cargo test -p momentum --no-run`, Rust formatting, strict
  GSettings schema compilation, POTFILES completeness, German PO compilation and whitespace
  checks passed. Existing dependency warning: `block v0.1.6` future incompatibility.
- **Limits:** this Mac has no Blueprint compiler, Broadway display, or active Linux
  container. The new GTK settings/empty-state/error regression compiles but has not run;
  Rust compilation does not compile Blueprint resources or verify native Linux UI.
  Linux-only keyfile loading integration is source-reviewed; its parsing policy is tested
  on this host. No real-service/physical LibreSync test, remote CI, release, commit or push.
- **Source/evidence:** dirty worktree based on `0c9c0bf`; tests live in
  `crates/app/src/prefs.rs`, `crates/app/src/tests/ui.rs`, and `crates/mo/src/main.rs`.
  Local diagnostic logs: `/tmp/momentum-linux-check-final.log`,
  `/tmp/momentum-linux-sync-policy.log`, `/tmp/momentum-linux-cli-verified.log`.
  These ephemeral logs are supporting evidence, not portable project dependencies.

### 2026-09-16 — Prior desktop acceptance evidence (carried forward)

This is historical evidence from [MACOS-MVP-CHECKLIST.md](MACOS-MVP-CHECKLIST.md),
not a claim that those commands were rerun while writing this guide. Source state:
dirty worktree based on `0c9c0bf`; affected changes must be revalidated.

- Portable Rust: 152 tests per default/all-features variant; GTK compilation and test
  compilation; formatting and gettext/catalog checks passed in the recorded sweep.
- Swift: 120 tests reported across 28 suites, including one skipped opt-in network test.
  Signed Mac Debug build and compiled German resource checks passed.
- User confirmed native single/multi-project drag, reorder/Undo and external text/URL
  drops. Native Mac keyboard, fonts, empty-state and contrast checks are documented.
- AX audits reported zero unnamed controls (22 main-window, 36 task-editor controls).
  Spoken VoiceOver is not covered by those audits.
- Normal Mac app was reopened on the user's store with Today selected, system accent
  background and contrasting star. Nextcloud success was observed. Real-device
  LibreSync and Spotlight checks were explicitly deferred, not passed.

## Handoff format

Append a dated entry with feature/bug IDs, platforms changed, observable behavior,
source revision or dirty state, actual commands/results and native/user evidence,
remaining gaps and next steps. Refresh current priorities and ledger cells in the same
change. Never include private tasks, credentials or machine-specific server addresses.

## 2026-09-16 — F-038 configurable morning summary

- **Scope/state:** dirty development worktree based on `0c9c0bf`; inherited staged
  changes preserved. Linux/macOS Implemented, iOS/Android Planned. No commit/push.
- Replaced the hard-coded automatic 05:00 rule with shared-core opt-in and local time.
  Off by default, initially 08:00, independent task reminders. Native settings retain
  the time when disabled and update the running engine. English/German copy explains
  local time, next-launch catch-up and the running-app requirement.
- Regenerated UniFFI through `macos/scripts/build-core.sh --debug`; native GTK and
  SwiftUI controls map to the same Rust preference record. Mac notification adapter
  must be attached before consuming reminders/summary eligibility.
- **Automated:** 166 Rust tests passed in each default and all-features/all-targets
  workspace configuration (excluding GTK runtime); 74 shared-core tests include default
  off, before/at selected minute, late launch, persisted once-per-day claim, next-day
  eligibility, disable/re-enable/time edits, empty tasks and independent task reminders.
  126 Swift tests passed in 29 suites; existing opt-in nearby integration remains skipped.
  New Swift tests cover preference persistence/validation and notification adapter gating.
- **Build/settings/localization:** signed arm64 macOS Debug build passed; GTK test binary
  compiled on this Mac; strict GSettings schema compilation and two memory-backend
  preference tests passed. Linux native regression for switch/time bindings and immediate
  engine updates added and compiled, not executed. German coverage: app 290/290, kit
  159/159, permission strings 2/2 and shortcuts 5/5; runtime bundle check and seven
  localization-tool tests passed.
- **Native Mac readback:** opened isolated demo Settings → General. Accessibility tree
  exposed Notifications, Morning summary Off, disabled system time picker at 08:00,
  and the explanatory copy. Subsequent screenshot targeted a changed main window rather
  than Settings, so visual layout/time-edit interaction and actual OS summary delivery
  are not marked verified. No test enabled morning notifications in the user's settings.
- **Limits/next:** run Blueprint/resource compilation and GTK UI regression on Linux;
  verify native time editing, restart persistence and system delivery using an isolated
  notification profile, including denial, larger text and German layout. Mobile app
  foundations remain absent. LibreSync and Spotlight real-device deferrals unchanged.
- Local logs: `/tmp/momentum-morning-{core,ffi,swift,build,linux,schema,rust,rust-all}.log`.

## 2026-09-16 — F-019 macOS centered task checkboxes

- User explicitly scoped this refinement to macOS. Changed `TaskRowView`'s outer
  HStack from first-text-baseline to center alignment. Checkboxes, archived checkmarks
  and trailing badges center against the entire title/metadata stack, including when
  text wraps; subtask indentation and native checkbox behavior are unchanged.
- Verified scope: signed arm64 Debug build passed (`/tmp/momentum-checkbox-build.log`);
  launched the updated isolated demo and visually inspected Today, Morning and Evening
  rows with title plus metadata. Checkboxes and reminder/repeat icons are centered.
  Larger text and wrapped-title variants were not separately exercised this pass.
- No logic change or new unit tests; no Linux/mobile changes requested. Preview is
  open with the rebuilt app. Existing staged work preserved; no commit or push.

## 2026-09-16 — Local Release installation

- User requested a release installation on this Mac. Built current dirty-worktree
  source as optimized arm64 Xcode Release, Momentum 0.4.0 (build 1), with local Apple
  Development signing. Installed at `/Applications/Momentum.app`; application data and
  preferences retained in their existing locations. Updated the existing development
  `~/.local/bin/mo` symlink to the installed app's bundled companion.
- Release initially failed loading Rust proc-macro helpers. A minimal `extern crate`
  reproduction exposed `mis-aligned LINKEDIT string pool` on macOS 27, matching
  [Rust issue 157750](https://github.com/rust-lang/rust/issues/157750). Local build override
  `CARGO_PROFILE_RELEASE_BUILD_OVERRIDE_STRIP=none` avoids stripping compiler helpers;
  app/CLI release optimization and LTO remain enabled. Use that environment variable
  for release builds on this toolchain. No project-wide compiler setting was changed.
- Verification: Xcode Release build succeeded, installed app and bundled `mo` passed
  strict/deep code-signature validation, installed executable hashes match the built
  release, German bundle checks passed, and the installed CLI responds to `--version`.
  Launched the installed app successfully with Today selected and existing task data.
  This is a local installation, not a notarized distribution or published release.
- Logs: `/tmp/momentum-release-install.log` and `/tmp/momentum-release-core-fixed.log`.
  Previous feature verification/deferred acceptance remains as recorded. No Git commit,
  push, tag or publication occurred.

## 2026-09-16 — Desktop integration approved after release installation

- User requested commit/push and explicitly approved the enum-name scanner exception.
  The exception is limited to `FileCreateFlags::PRIVATE`; the pre-commit secret hook
  remains enabled. Consolidation includes all 127 reviewed pending files plus the
  approved `.gitallowed` update; installed/generated app bundles remain excluded.
- Remote main matched base `0c9c0bf` at preparation. Integration uses a normal
  fast-forward push from `task/desktop-mvp`; no force push or history rewrite.
- Formatting, staged whitespace checks, localization-tool tests and the full cached
  secret scan are integration gates. Recent Rust/Swift, GTK compilation, GSettings,
  localization, Debug/Release builds and native acceptance are recorded above.
  This integration does not promote any deferred or unverified platform checks.

## 2026-09-16 — iOS implementation authorized

- User approved the design with four tabs: Today, Upcoming, Search, Settings.
  Projects/tags, Morning/Evening and Archive remain accessible within Today via Lists.
- Work is isolated in `.claude/worktrees/ios-app`, branch `task/ios-app`, base `7ec82e9`.
  No commits/pushes. Rust iOS device and simulator targets installed; pinned LibreSync
  v0.6.0 unpacked into the ignored dependency directory without modifying its source repo.
- Existing Rust workspace suite passed with local socket permission; initial sandbox
  CLI failures were permission errors. iOS Rust compilation is in progress.
- [Implementation plan](superpowers/plans/2026-09-16-ios-parity.md) tracks delivery
  and reviews. All iOS features remain unverified until code/build/native evidence.

## 2026-09-16 — iOS foundation and offline editing in progress

- Dirty `task/ios-app` worktree at base `7ec82e9`; local only. Real Rust core with
  LibreSync builds for arm64 iOS device and arm64/x86_64 simulator. One locked Apple
  build producer preserves Mac and mobile slices. Independent source review passed;
  Release and full iOS → Mac → iOS sequencing remain outstanding.
- MomentumKit portable support compiles for device/simulator; desktop boundaries
  retain AppKit on macOS. Existing 126 Mac tests passed, plus public AutomationTask
  construction tests. Evidence: `/tmp/momentum-portable-kit-mac-tests.log` and
  `/private/tmp/momentum-portable-kit-ios-build.log` (automated).
- Native four-tab target builds with Swift 6 using the real shared Engine. Eight
  isolated mobile tests passed for create/relaunch, completion/undo, archive guards,
  grouping/organization, full form mapping, recurrence and task-family actions:
  `/tmp/momentum-ios-mobile-all.log`. UI code exists for lists, selection, editors,
  recurrence, context management, native drag/drop and initial preferences.
- First iOS 27 simulator UI run passed create/complete/undo/settings/relaunch checks
  but failed the tab-order assertion: the special Search role moved Search last.
  Changed it to a regular tab to preserve Today, Upcoming, Search, Settings. Integrated
  unsigned simulator build passed (`/tmp/momentum-ios-integrated-build.log`);
  native retest is pending. No full parity or accessibility claim is made.
- Native scheduling-clear regression is under test; sync, notifications, automation,
  full localization, performance and both-version acceptance remain outstanding.

- User refinement: iOS global accent **#FF6600**, defined once in the native sRGB
  AccentColor asset and applied at the scene root; simulator readback pending.

## 2026-09-16 — iOS native editing and appearance refinements

- Four iOS 27 native tests passed in `/tmp/momentum-ios-editor-green.xcresult`:
  exact Today/Upcoming/Search/Settings order, create/complete/undo/relaunch;
  scheduling removal stays unscheduled after reopening; quick-add expansion parses
  the existing grammar; Unicode replacement remains usable. Tests used a disposable
  store, dirty `task/ios-app` at `7ec82e9`. Further editor draft-action fixes are under
  review; this is scoped evidence, not full parity.
- User approved SF Symbols throughout navigation/settings/actions/editor sections,
  exact default #FF6600, a DHFlatUIColors-only custom accent picker, an edge-to-edge
  icon, and readable light/dark/high-contrast rendering. Pinned the requested package
  at `821b077fc94ba45422ded8f38ee5b532dbabfd3e`; no transitive dependencies. Three
  palette tests pass across every source color, normal 4.5:1/increased 7:1 text targets,
  default fallback and persistence. Native appearance/audit still pending.
- Icon replaced with full-bleed artwork preserving the existing mark; packaging
  inspection confirms 1024×1024, no alpha, fully opaque corner/edge pixels. Its
  generated background has slight color variation; exact #FF6600 is maintained in
  the accent model, not asserted for every bitmap pixel.
- Appearance value tests passed for independent relative sizes and corrupt defaults;
  lifecycle tests passed for 23/25-hour DST days and one engine owner under concurrent
  bootstrap. Native font picker, completion haptics, reduced symbol motion and a
  cancellable midnight wakeup are implemented but await expanded native acceptance.
- iOS 26.5 demo launched and its first layout was inspected at iPhone 17 Pro size
  (`/tmp/momentum-ios26-before-polish.png`); later appearance changes require fresh
  captures. iOS 26 acceptance is not yet equivalent to the iOS 27 workflow evidence.

- Focused organization boundary tests now cover disappearance of deleted project/tag
  destinations, last-task Morning/Evening movement, and clearing custom colors across
  reopening. Five tests passed in `/tmp/momentum-ios-context-periods.log`; independent
  source review passed. Lists uses core sidebar availability and active screens
  recover from a removed destination. Native navigation recovery remains to verify.
- Native accent audit caught a contrast-nearly-passed finding on iOS 27. Palette
  math passes, but native contrast is not yet accepted; diagnosis is in progress.

## 2026-09-16 — bounded notification planner and native contrast investigation

- Pure shared Rust notification planning now covers seven local dates, the 60-request
  budget, reminder priority, four optional summary snapshots, date-only recurrence,
  stable identities, consumed-occurrence suppression and overflow counts. It shares
  repeat task construction with the existing engine and preserves ordered day queries
  while replacing quadratic membership scans. No early tasks or delivery claims.
- The revised planner passed independent spec/quality review. Agent-run affected
  regression evidence: 87 core, 31 model and 24 CLI tests plus FFI compilation;
  these counts are scoped to this dirty worktree pass, not iOS delivery evidence.
  Persistent acceptance/reconciliation and native scheduling are the next layer.
- Six iOS 27 launch/editor tests passed after B-006 save-first fixes. Palette math
  passes across the complete DHFlatUIColors catalog, but native B-005 contrast
  acceptance remains open. Explicit readable text and a hard native scroll edge
  address observed rendering issues; audits of complete visible previews and
  light/dark/increased-contrast appearances are in progress.

## 2026-09-16 — durable mobile notification scheduling boundary

- Added core-owned `notification-schedule.json`, separate from task data and desktop
  delivery claims. The generated boundary exposes desired plans, OS reconciliation,
  and acceptance only after successful scheduling. Stale revisions are rejected;
  missing future requests can be rescheduled and elapsed identities remain consumed
  across restart or clock rollback. Atomic/read failures are surfaced without claiming
  success. Revision metadata is private and must never enter logs.
- Independent source/spec review passed. Agent-run verification in the dirty
  `task/ios-app` worktree: all-features core 87 + ledger 21 + model 31 + CLI 24 tests
  passed (`/tmp/momentum-ledger-all-features.log`); no-default pass 161 tests
  (`/tmp/momentum-ledger-regression.log`); FFI compile passed
  (`/tmp/momentum-ledger-ffi.log`). Native scheduling, actions and delivery remain
  outstanding; these results do not make F-007/F-038 verified on iOS.
- Accent acceptance distinguishes calculated contrast from native rendering. The
  iOS 26.5 audit identified retained list text wholly behind navigation chrome. Audit
  evidence is retained; visible/unknown findings remain failures. Current native
  appearance matrix is still in progress, including Dynamic Type and dark mode.

- The full mobile Swift package suite passed: 20 tests in six suites, including all
  catalog contrast calculations, persistence, editing, organization and lifecycle
  boundaries (`/tmp/momentum-ios-mobile-complete-current.log`, same dirty worktree).
  Localization validation passed with 175/175 German entries. Icon resource readback
  confirms 1024×1024 with no alpha; visual inspection confirms orange reaches every
  edge. Native chrome-aware contrast test source passed independent review; this
  does not replace its pending simulator appearance results.

- Full-bleed icon also confirmed on the iOS 26.5 Home Screen, with normal OS corner
  masking (`/tmp/momentum-ios26-home-icon.png`). Native accent persistence and both
  palette previews reached Today in the current fresh build; the audit then caught
  a standard section heading with insufficient contrast. The task-section header now
  uses the same readable secondary color; revalidation remains outstanding.

- The corrected heading/type-declaration build succeeded, but its test runner exited
  inside UIKit/CFBundle initialization before running tests (not an app test failure).
  `/tmp/momentum-ios26-accent-readable-headings.log` records the bootstrap error.
  Dedicated Momentum QA simulators were created for 26.5/27.0 and the already-built
  tests are being replayed there. No existing simulator data was erased. The preceding
  failed audit collector stalled and was terminated after preserving its failure log
  and live screenshots; do not treat that incomplete result bundle as a finished run.

## 2026-09-16 — fast task flows and focused Settings

- User refinement: Momentum Default remains exactly #FF6600 in dark mode, including
  Increase Contrast, and receives only the minimal readable darkening in light mode.
  Custom palette choices retain normal/increased adaptation; neutral text remains
  independently readable. Earlier appearance results do not verify this new policy.
- F-019/F-020: Settings now leads to Task Lists, Appearance and About pages. Task
  grouping/sorting/archive options stay together; accent, label colors, text and
  feedback stay under Appearance. Native sheet actions use SF Symbols; schedule
  changes have short transitions disabled by Reduce Motion, and rows offer leading
  completion/edit swipes plus trailing delete with existing Undo.
- Quick Add now retains the draft if the core reports no saved mutation, exposes
  feedback in the sheet, and restores typing focus. Previous code dismissed even
  on failure; B-008 records the scope. Native flow and localization checks ongoing.
- Prior dark/increased iOS 26.5 v2 audit did not execute: the XCTest runner bundle
  disappeared during bootstrap (`/tmp/momentum-accent-ios26-5-dark-contrast-enabled-v2.log`).
  It was a runner failure, not a new contrast finding.

- Mobile package verification passed: 27 tests / seven suites, including all custom
  palette rendered/fill contrast combinations and exact dark default policy
  (`/tmp/momentum-mobile-polish-tests.log`). German catalog: 180/180 after compiler
  sync. Independent source review passed after fixes for save-in-flight editing and
  stale failure feedback.
- iOS 27 native build succeeded. Eight launch/editor tests passed, covering capture,
  complete/undo/relaunch, schedule clearing, Unicode replacement, rejected input and
  retry, expanded details, repeat/duplicate draft preservation, and save/swipe-delete/
  undo/relaunch. The additional Settings test failed because its center tap did not
  toggle the switch; corrected to target the visible switch and rerun pending.
  Full run is therefore not green: `/tmp/momentum-ios-flow-polish-v2.xcresult`.
- Visually inspected exported Settings index, Task Lists, Appearance and task editor
  screenshots. Native symbol-only toolbar presentation retains accessible action
  labels; Save is accent-filled with contrasting ink. Source snapshots under
  `/tmp/momentum-flow-polish-evidence` and `/tmp/momentum-editor-polish-evidence`.

- iOS 26.5 dark/normal contrast: full native suite passed **10/10** in
  `/tmp/momentum-ios26-flow-polish.xcresult` (2026-09-16, dirty worktree). Includes
  corrected Settings preference persistence, Settings/Appearance contrast audits,
  custom/default accent persistence and visible contrast, and all seven editor flows.
  This verifies the focused polish scope on that simulator, not entire iOS parity.

- Additional appearance checks passed: Settings preference/contrast + custom/default
  accent persistence/contrast on iOS 27 light/normal, iOS 26.5 dark/Increase Contrast,
  and iOS 27 dark/Increase Contrast. Bundles:
  `/tmp/momentum-accent-ios27-0-light-contrast-disabled-polish.xcresult`,
  `/tmp/momentum-accent-ios26-5-dark-contrast-enabled-polish.xcresult`,
  `/tmp/momentum-accent-ios27-0-dark-contrast-enabled-polish.xcresult`.
  Native palette audits exclude only exact palette rows wholly covered by top chrome;
  visible, partially covered, unknown and Today findings still fail.
- Visual inspection separately caught B-009: native toolbar promotion did not retain
  the intended dark filled-action foreground. Explicit symbol rendering is being
  rebuilt and inspected; functional and palette audits alone did not establish that
  button's readability. Large Dynamic Type, spoken VoiceOver and energy profiling
  remain outstanding.

## 2026-09-16 — notification coordinator foundation

- Added injected Sendable center/core boundaries, immutable OS records and a single
  coalesced scheduling drain. Pending/delivered observations reconcile with the Rust
  ledger; obsolete exact revisions require cancellation readback before replacement.
  Add precedes acknowledgment; rejected/error/cancelled-before-ack adds are removed,
  while accepted catch-up requests survive cancellation after the commit point.
- No permission prompts, native center, OS registration or app wiring in this layer.
  Status contains sanitized categories and capacity/horizon data, never task text or
  private revision metadata. Individual waiter cancellation does not kill the drain.
- Source review found a permission-revocation race during add. After correction,
  agent-run host package suite passed **48 tests / eight suites**, including real
  ledger crash/restart recovery and gated concurrency/failure regressions
  (`/tmp/momentum-ios-coordinator-revocation-all.log`, same dirty worktree; parent read
  the test output and reviewed the correction). Native scheduling/actions/background
  delivery still remain; F-007/F-038 are In progress.

- B-009 correction built successfully for iOS, including the new coordinator module.
  Capture/retry and save/delete/undo tests passed again on iOS 26.5 dark mode in
  `/tmp/momentum-sheet-ink-fix.xcresult`. Visual inspection of
  `/tmp/momentum-sheet-ink-fix-evidence/F51669F3-7DE7-4DBC-A1F4-14C1064BB249.png`
  confirms the explicit black Save checkmark on the orange fill; localized accessible
  Create/Save names remain usable by native tests. iOS 27 light recheck ongoing.

- Final B-009 iOS 27 light recheck passed both native tests in
  `/tmp/momentum-sheet-ink-ios27.xcresult`; inspected screenshot
  `/tmp/momentum-sheet-ink-ios27-evidence/216FC456-3B76-4367-A6A2-DACDCDA45B82.png`
  confirms white Save ink. Final compiler localization sync: 180/180 German entries;
  `git diff --check` passed. No commits or remote writes. The focused task/Settings
  polish is implemented and verified in the recorded simulator scopes; full parity,
  physical-device/accessibility/performance acceptance remains in progress.

## 2026-09-16 — native notification integration and focused Settings

- F-007/F-038: added the live `UNUserNotificationCenter` adapter and immutable typed
  reminder/summary routes. Native adds await Apple's actual callback even after
  cancellation; errors expose fixed categories. Delegate/category registration occurs
  before launch finishes, with SF Symbol Done and Snooze 1 hour actions and body routes.
- App composition connects the coordinator after its shared engine opens. Foreground,
  successful task changes and preference edits refresh scheduling. Settings →
  Notifications separates explicit permission, opt-in Morning Summary/time, and
  horizon/overflow/retry. Preview/UI-test stores use a fake center, never request real
  permission, and preview preferences now have a separate defaults suite.
- Done/Snooze callbacks use the same engine owner as the UI, with in-process duplicate
  protection; persistent cross-process action receipts are not implemented. Reminder
  body navigation queues behind an active capture/task editor instead of discarding a
  draft. System callback/body navigation acceptance remains outstanding.
- B-010: fixed shared Snooze accepting completed tasks. Regression failed before the
  fix and passed after; the full all-feature/all-target workspace suite (excluding GTK)
  passed after rerunning outside the sandbox for isolated CLI sockets
  (`/tmp/momentum-notification-native-core.log`). Final focused regression adds actual
  deletion (`/tmp/momentum-stale-snooze-final.log`). Shared FFI build succeeded for
  Mac, iOS device and both simulator architectures through the existing generator.
- Host verification: all 51 mobile package tests passed (nine suites), including
  coordinator failure/cancellation handling and concurrent callback deduplication
  (`/tmp/momentum-notification-native-mobile.log`). The final two action tests also
  verify one-hour timing and completed-task rejection through Swift/UniFFI
  (`/tmp/momentum-notification-action-final.log`). Existing macOS package tests:
  127 passed, 30 suites (`/tmp/momentum-notification-native-macos-package.log`).
- Native iOS 26.5: two existing launch/Settings flows passed in
  `/tmp/momentum-notification-native26.xcresult`; the newly compiled notification
  Settings test required a separate run and passed in
  `/tmp/momentum-notification-settings26.xcresult`. It covers off-by-default opt-in,
  time picker visibility, persistence, no live permission prompt in isolated mode,
  and contrast audit. Screenshot `572ACA57-FEE3-4AAE-A79B-10FFA5A7BD3D.png` under
  `/tmp/momentum-notification-settings26-evidence` was visually inspected: grouped
  delivery/overview/schedule controls, readable dark appearance and default 08:00.
- Compiler localization sync: 207/207 German entries translated. iOS 27 checks and
  the final deferred-body-navigation build remain in progress. Actual permission
  grant/denial, delivery, cold/warm action interaction, suspension/background budget,
  badge updates, and device accessibility/energy acceptance remain outstanding.
  F-007/F-038 stay In progress; no broad parity rows are marked Verified.

- Final review added B-011: denied permission no longer prevents cancellation of a
  core-declared obsolete future request. The new regression failed before correction;
  all **52 mobile tests / nine suites** pass in `/tmp/momentum-notification-final-mobile.log`.
- iOS 27 initial native run: both launch/organized-Settings flows passed; the new
  notification Settings contrast audit failed specifically on the default gray
  permission status (`/tmp/momentum-notification-native27.xcresult`). Screenshot and
  issue attachment were inspected. Permission and planning-date values now explicitly
  use the app's contrast-adjusted secondary text (same B-005 policy). Full final iOS 27
  UI rerun is in progress in `/tmp/momentum-notification-final27.xcresult`; earlier
  failed audit is retained as evidence, not reported as a pass.

- Final iOS 27 simulator suite passed **11/11** in
  `/tmp/momentum-notification-final27.xcresult`: accent persistence/contrast,
  organized Settings, create/complete/undo/relaunch, notification opt-in/persistence/
  contrast, and all seven editor flows. B-005 permission-status contrast correction
  is covered. After that build, summary body routing was also queued behind drafts
  and the displayed planning date was adjusted for the core's exclusive horizon;
  these final small changes are included in the requested device build below.
- User requested installation and launch on their connected iPhone. Preparing a
  signed Debug device build using their existing individual development identity;
  no task-data reset, test fixture population, commit or release is authorized by
  this install request. Physical installation/launch result pending.

- Requested physical-device install: signed Debug build succeeded from the latest dirty
  worktree (`/tmp/momentum-dip17pm-build.log`), including the final queued summary route
  and exclusive-horizon display correction. `devicectl` confirmed successful installation
  and foreground launch on the user's connected iPhone 17 Pro Max running iOS 27.
  Existing app data was preserved; no synthetic tasks or test flags were used. This
  confirms build/install/launch only, not physical notification delivery or full parity.
  Private device/signing identifiers are intentionally omitted from project records.

## 2026-09-16 — shared badge counts and iOS badge controls (F-032)

- Moved native badge count policy into the Rust engine. Both existing Today count and
  the including-overdue query reuse model membership; families count once, completed/
  archived tasks are excluded, and timed-date precedence is preserved. macOS now uses
  this shared query instead of deriving the including-overdue count from rendered rows.
- Added an injected iOS badge coordinator: checks actual OS badge permission, serializes
  writes, refreshes after coalesced mutations/preferences, clears with zero for None,
  and returns sanitized failure status. A mode change during an in-flight write gets
  the final count from the latest mode. Preview/UI tests do not access the live badge.
- Settings → Notifications includes App Badge with the same three localized modes as
  macOS, explanatory family counting, and permission/error guidance. The OS adapter
  uses `UNNotificationSettings.badgeSetting` and `setBadgeCount`; it never prompts.
- Regression evidence: missing-API Rust and Swift tests failed before implementation.
  Full all-feature/all-target Rust workspace (excluding GTK) passed
  (`/tmp/momentum-badge-core.log`); generated Apple FFI/slices succeeded
  (`/tmp/momentum-badge-ffi.log`). Mobile package: **56 tests / 10 suites** passed
  (`/tmp/momentum-badge-mobile.log`); existing macOS package: **127 tests / 30 suites**
  passed (`/tmp/momentum-badge-macos.log`). The independent family/timing core test
  and existing macOS badge mode/completion/undo tests cover the behavior extraction.
- Native iOS badge picker/persistence/contrast tests are running. Actual Home Screen
  badge/permission-toggle and background refresh acceptance remain outstanding.
  German catalog currently validates at 211/211 entries. No new physical-device
  installation was made after the user's requested build; user data remains untouched.

- iOS 27 final badge/summary Settings checks passed **2/2** in
  `/tmp/momentum-badge-native27-coverage.xcresult`. Selection uses the actual native
  picker label and survives relaunch; changing badge mode leaves summary opt-in alone.
  The contrast audit now covers both ends of the form. Only five named retained text
  labels outside the visible content viewport may be excluded in that viewport, and
  every excluded label must be fully visible in another audited viewport or the test
  fails. Visible/unknown findings still fail. This replaces the insufficient single-
  viewport audit of text obscured by floating system bars; failed runs are retained.
  Passing screenshots are under `/tmp/momentum-badge-native27-coverage-evidence`.
- Scoped `cargo fmt -p momentum-core -- --check` and `git diff --check` pass. The broad
  formatter also reports pre-existing style differences in vendored `libresync-src`;
  those external sources were not reformatted. The core changes were formatted locally.

## 2026-09-16 — AsNeeded’s curated iOS accent selection (F-019/F-020)

- User refinement: use only AsNeeded’s nine custom colors. Read its current
  `MedicationColors.swift` and `ColorPickerComponent.swift` at revision
  `8b514a9c36345290e17d5053c26e6f505f9437df`; reproduced the same spectrum order
  using typed cases from the already-pinned DHFlatUIColors dependency.
- Removed the country/palette selector. One native list contains Alizarin, Carrot,
  Orange, Emerald, Turquoise, Peter River, Amethyst, Pomegranate, and Green Sea,
  alongside Momentum Default. Existing selected IDs remain stable when retained;
  removed selections resolve to default without rewriting preferences or task data.
- Default #FF6600 dark behavior and minimally darkened light tone remain unchanged.
  All 57 mobile tests / 10 suites pass (`/tmp/momentum-curated-mobile.log`), including
  exact curated order, persistence/fallback, and normal/increased contrast. The
  catalog regression failed against the original 280 choices before implementation
  (`/tmp/momentum-curated-red.log`). Dirty `task/ios-app`; native checks pending.
- iOS 27 light native build/test passed in `/tmp/momentum-curated-native27.xcresult`:
  removed selector, retained color selection, relaunch persistence, default reset,
  preview/Today contrast, and task capture. Inspected top/bottom picker screenshots
  in `/tmp/momentum-curated-native27-evidence`; nine named rows replace the larger
  palette flow. Previous-layout evidence is in `/tmp/momentum-curated-before-evidence`.
  German resource validation remains 211/211; no new display strings were added.
- iOS 26.5 dark native build/test also passed, including the new curated-choice
  assertions (`/tmp/momentum-curated-native26.xcresult`). Inspected saved-default
  screenshot `603CBD27-595C-4725-A82F-986372EE026A.png` under
  `/tmp/momentum-curated-native26-evidence`; native names/swatches/selection fit.
  Scoped picker behavior is verified on both simulator versions; broader F-019/F-020
  acceptance remains in progress. No phone reinstall or task-data change in this pass.
- Validation commands: `swift test --package-path ios/Packages/MomentumMobile`;
  `python3 ios/scripts/localize.py`; `git diff --check`; and, for each recorded
  simulator destination, `xcodebuild -project ios/Momentum.xcodeproj -scheme Momentum
  -configuration Debug -destination <simulator> -derivedDataPath
  /tmp/momentum-ios-appearance-current -parallel-testing-enabled NO
  -collect-test-diagnostics never -only-testing:MomentumUITests/AccentUITests
  CODE_SIGNING_ALLOWED=NO test` with Xcode 27.

## 2026-09-16 — exact #FF6600 in both iOS appearances (F-019/F-020)

- Latest user decision supersedes minimal darkening in light mode. The default
  rendering path returns its exact base in all appearances, including Increase
  Contrast. AsNeeded’s nine custom choices retain their contrast adaptation.
- Sheet Create/Save symbols derive black/white ink from the rendered accent rather
  than appearance alone; default orange uses black. EN/DE picker copy now describes
  the separate default and custom-color behavior accurately.
- Regression failed against the previous light-mode policy
  (`/tmp/momentum-exact-orange-red.log`); all 57 mobile tests / 10 suites passed
  afterward (`/tmp/momentum-exact-orange-mobile.log`). German catalog: 211/211.
- Native custom-color contrast audit remains. Default-orange native checks now
  verify selection, persistence, action rendering and capture rather than claiming
  text-contrast compliance that conflicts with the explicit fixed-color decision.
  Native build/screenshot inspection pending. Dirty `task/ios-app`; no phone reinstall.
- iOS 27 light build and focused AccentUITests passed in
  `/tmp/momentum-exact-orange-native27.xcresult`. Inspected screenshots in
  `/tmp/momentum-exact-orange-evidence`: bright default tint in Settings and
  task entry, with a black plus on the filled orange Create control. Custom-color
  native contrast/persistence still passes. Exact default in both appearances is
  covered by package tests; iOS 26 was not rerun for this light-default refinement.
  `git diff --check` and EN/DE validation pass.

## 2026-09-16 — iOS accessibility audit (F-019/F-020)

- Audited implemented iOS view families against current Apple accessibility HIG
  and accessibility-support evaluation criteria. Added a diagnostic XCTest
  inventory with per-screen screenshots, native hierarchies and all raw findings.
  No production UI or color behavior changed during the audit.
- [Full report and evidence](audits/2026-09-16-ios-accessibility.md): B-013–B-018
  track exact-orange foreground contrast, largest-text truncation, exposed task
  target geometry, feedback timing, subtask context and validation-error contrast.
  Four additional candidates remain explicitly unconfirmed pending interaction.
- Preserve the user's exact #FF6600 base accent in light/dark. Remediation should
  separate readable semantic foreground roles from brand/fill color. Black filled
  action symbols and the nine-choice AsNeeded palette remain unchanged.
- English/German, ordinary/AX5 iPhone audits and supplemental subtask/validation
  traversal completed on iOS 27. A green diagnostic test means navigation completed,
  not accessibility compliance. Platform matrix and failed attempts are recorded
  in the report; selected raw JSON and screenshots are retained beside it.
- iPad native screenshot confirms truncated Today empty-state text at AX5. The
  first iPad run used an iPhone-only tab query; a later runner terminated during
  collection. Those attempts are not counted as passed checks or app crash proof.
- F-019/F-020 stay **In progress**. Spoken VoiceOver, Voice Control, Switch
  Control, Full Keyboard Access, real notification/permission flows and remaining
  device/accessibility-setting combinations are not verified. The user's phone
  and personal store were not changed. No commit, push or deployment.
- Next: remediate the prioritized report findings, reproduce semantic/input
  candidates with assistive technology, and rerun the matrix before claiming
  accessibility support. Shared-core tests were not rerun for this audit-only
  change; app/test compilation and native traversal are the relevant checks.
- Final iOS 26.5 dark audit with Increase Contrast configured: AX5 traversal
  completed across 12 states (18 raw findings); subtask/validation across three
  states (27 findings), `/tmp/momentum-a11y-dark26.xcresult`. Screenshot review
  confirms dark mode, repeated picker truncation and actual Notifications bottom.
  Simulator Increase Contrast was restored to its original disabled setting.
- Final iPad mini/iPadOS 27 AX5 retry completed 12 states with 50 raw findings,
  `/tmp/momentum-a11y-ipad27-v3.xcresult`. Most are unresolved system Dynamic Type
  warnings, not 50 distinct app defects. Screenshot review confirms the empty
  heading truncation and oversized Save symbol; full-width Settings values fit.
- German/landscape retry completed eight states with 16 raw findings,
  `/tmp/momentum-a11y-landscape27.xcresult`. The landscape screenshot still has
  black/cropped areas after a settle delay; hierarchy reports landscape bounds.
  Root cause is unconfirmed, and landscape visual acceptance stays open.
- Final audit-only checks: eight diagnostic traversal methods completed across
  the successful bundles; none is a compliance pass. `git diff --check`, retained
  JSON parsing and audit-relative-link checks pass. Production fixes are pending.

## 2026-09-16 — README platform update and native preview screenshots

- Updated the root README to reflect the approved native/shared-core direction,
  iOS 26/27 work, four tabs, organized Settings, exact default orange and curated
  accent choices, grouping, optional single-provider sync, opt-in summaries,
  open-source commitments and undecided future distribution/billing plans.
- Platform status explicitly separates desktop baselines, iOS work in progress
  and planned Android. Linked the parity checklist and accessibility audit; no
  feature or accessibility status was promoted by documentation/screenshots.
- Captured macOS and iOS Today with built-in preview tasks and sync disabled,
  retained under `data/resources/screenshots/`. Mac capture uses a fresh Debug
  build of this dirty worktree and an isolated bundle/preferences identity; the
  visible footer confirms Preview mode. iOS uses the current simulator build
  with `--demo`, ordinary text and exact #FF6600. Personal task stores and the
  user's physical phone were not seeded or changed.
- Added screenshot provenance/reproduction notes. Earlier Linux images remain
  labeled as historical previews. No image compositing or retouching.
- Verification: fresh macOS Debug build succeeded in
  `/tmp/momentum-readme-macos-build.log`; inspected both native captures, checked
  local README links/images and `git diff --check`. Documentation-only change;
  no new production behavior and no commit/push/publication.
## 2026-09-16 — fast iOS testing foundation (F-039)

- User requested fast unit coverage and a way to test SwiftUI without ViewInspector.
  Added [the iOS test guide](../ios/TESTING.md) and an incremental runner with
  `fast`, `views`, `all`, filtering, optional coverage and per-lane wall timing.
  The normal lane has no simulator. Core preparation is fingerprinted separately;
  changed/untracked Rust inputs and regenerated bindings cannot silently reuse a
  stale preparation stamp. Empty test selections fail. No dependency was added.
- Extracted Quick Add submission state and existing editor validation into
  MomentumMobile; the actual SwiftUI sheets consume them. Task parsing/mutation
  rules remain in Rust. The existing 57 package tests grew to 67 across 12 suites,
  covering blank input, failure/draft retention/retry, overlapping submissions,
  multiline presentation, real-core rejection and editor validation.
- `MomentumFastTests` builds an empty scene-based UIKit host and compiles real app
  view sources into the unit bundle, excluding production app entry points. Eight
  in-process tests measure row/Settings-label wrapping, Dynamic Type/content scale,
  completion rendering, trait-resolved default color and actual commit symbol ink.
  The fixture retains one test-process window and cleans each child/defaults domain.
  Native UI automation remains separate for event wiring and system behavior.
- Automated evidence on dirty `task/ios-app`, based on `7ec82e9`: package tests pass
  in 0.087s of execution; final iOS 26.5 native suite passes in 0.269s (11.988s total
  command). iOS 27 native suite with coverage passes in 0.335s (16.931s command).
  Results: `ios/DerivedData/TestReports/views-1789609125874564000.xcresult` (26.5),
  `views-1789609036539384000.xcresult` in the same directory (27, coverage).
- Fault injection verified meaningful failures: accepting unchanged Quick Add
  outcomes failed three assertions (`/tmp/momentum-fast-state-fault.log`); forcing
  white button ink failed both light/dark rendered assertions
  (`/tmp/momentum-fast-view-fault-confirmed-xcode.log`). Faults were restored;
  the subsequent full package/native 26.5 run is green. The earlier UI fault attempt
  hit a missing host key window, so it was not counted as color-regression evidence.
- Optional Swift package coverage reports 490/509 executable MomentumMobile source
  lines (96.3%); generated FFI/tests excluded. This is not app-wide or Rust coverage.
  Native coverage is exported via xccov; its bundle also includes test helpers and
  unexercised app screens. Nine Python runner regressions pass. German catalog
  validation is 211/211; documentation links and `git diff --check` pass.
- Bootstrap fixture errors were corrected before acceptance: SDK 27 requires scenes,
  XCTest may not activate a key window, and rapid root replacement produced lifecycle
  warnings. The final fixture uses public UIKit containment in its own persistent
  test window, with no reflection, sleeps or production lifecycle. Automatic simulator
  diagnostics stalled an intermediate run after it passed; disabled for this fast
  lane while retaining assertions, logs and result bundles.
- Final acceptance: all four existing iOS 27 sheet UI regressions passed in
  `/tmp/momentum-fast-sheet-integration.xcresult` (70.772s execution): retry,
  Unicode replacement, More Details parsing, edit/save/swipe-delete/undo. This also
  built the actual app target after extraction. The separate fast view target reran
  green on 27 in `ios/DerivedData/TestReports/views-1789609336799507000.xcresult`
  (eight tests, 0.382s execution; 20.442s including rebuilding after core preparation).
  Warm full package commands measured 1.098s and 1.017s, with 0.082s/0.074s test
  execution. A real nonexistent Swift test filter returned failure; the subsequent
  full default run passed. Logs `/tmp/momentum-warm-fast.log`,
  `/tmp/momentum-zero-filter.log`, `/tmp/momentum-final-default.log`.
- F-039 is Verified for this testing bootstrap. No commit/push or phone installation. F-019/F-020 and B-013–B-018 are not promoted:
  component tests do not prove full-screen layouts, toolbar promotion, gestures,
  Reduce Motion, translations, spoken accessibility, notifications or full parity.

## 2026-09-16 — README support button (F-036)

- Added the same yellow Buy Me a Coffee button, dimensions, accessible image label
  and codedbydan destination as the clings README, at the bottom of Momentum’s README.
- Documentation only; native tipping remains Planned. Checked source markup, final
  placement and `git diff --check`. Changes remain local in `task/ios-app`.

## 2026-09-16 — README header shields

- Replaced the older badges with two centered rows directly under the title:
  live main-branch CI, GPL license, Rust core, SwiftUI, Linux, macOS and iOS 26/27.
- Consistent for-the-badge styling, dark backgrounds, orange technology icons,
  descriptive alt text and useful links. iOS remains explicitly in development.
- Documentation only; checked badge responses, link targets and formatting.

## 2026-09-16 — floating iOS Add task (F-019/F-020)

- User requested AsNeeded's bottom-right floating action. Moved the existing
  context-aware Quick Add action out of TaskScreen's top toolbar into a trailing
  bottom safe-area inset, above the tab bar and operation feedback. List options,
  Undo and task creation semantics remain unchanged; Settings has no Add action.
- Native capsule button uses the selected accent and its readable foreground,
  SF Symbols plus, standard press feedback and localized accessibility label.
  The full label yields to the symbol when it cannot fit horizontally, avoiding
  a multi-line floating control at large Dynamic Type. No polling, new animation,
  dependency or shared-core change.
- Actual preview captures exposed an oversized German AX5 capsule in the first
  revision; the responsive label corrects it. Refreshed the README iOS preview
  using isolated demo data. Before: `/tmp/momentum-floating-before.png`.
- Validation results and final capture evidence recorded below. Desktop/Android
  unaffected by this explicitly iOS-scoped request. Existing accessibility audit
  findings remain open; this change does not establish full accessibility/parity.
- Final dirty-worktree verification: both scoped XCTest UI flows passed on iOS
  26.5 and 27 (two per OS): three-tab floating-action geometry/label/sheet opening,
  Settings exclusion, create/complete/undo and persistence after relaunch.
  Results: `/tmp/momentum-floating-final-26.xcresult` and
  `/tmp/momentum-floating-final-27.xcresult`.
- Native component suites: nine tests per OS passed, including compact-width
  large-text fallback in both appearances. iOS 26.5: 0.361s test execution,
  13.071s command; iOS 27: 0.416s test execution, 6.2s command.
  Reports: `ios/DerivedData/TestReports/views-1789610149465647000.xcresult` (26.5)
  and `views-1789610121280371000.xcresult` (27).
- Reproduction commands (Xcode 27 selected):
  `python3 ios/scripts/test.py views --destination 'platform=iOS Simulator,id=681FF376-73A1-4EFC-807E-E858C7B5B7C2'`
  (substitute `634E2736-095B-472A-9488-CAB080627674` for 26.5); app UI checks:
  `xcodebuild -project ios/Momentum.xcodeproj -scheme Momentum -destination 'platform=iOS Simulator,id=681FF376-73A1-4EFC-807E-E858C7B5B7C2' -derivedDataPath /tmp/momentum-ios-appearance-current -parallel-testing-enabled NO -collect-test-diagnostics never -only-testing:MomentumUITests/LaunchTests/testFloatingAddStaysAboveTabsAndOpensQuickAdd -only-testing:MomentumUITests/LaunchTests/testTabsCreateCompleteUndoAndRelaunch CODE_SIGNING_ALLOWED=NO test`.
- Visual evidence: final native iOS 27 light/dark and German AX5 captures at
  `/tmp/momentum-floating-light.png`, `/tmp/momentum-floating-dark.png`,
  `/tmp/momentum-floating-large-de.png`; light preview is also in
  `data/resources/screenshots/ios-preview.png`. German catalog 211/211 and
  `git diff --check` pass. Scoped change verified; physical-device interaction,
  spoken VoiceOver and broader audit remediation were not rerun.

## 2026-09-16 — native dark app icon (F-019)

- User requested black gradient / #FF6600 checkmark and preferred `.icon`. Added
  `ios/Momentum/Resources/MomentumIcon.icon` with two editable SVG outline layers,
  default white/orange appearance and a dark variant over Apple's automatic dark
  gradient. Motion lines retain their softer hierarchy. Full-bleed source; system
  enclosure/masks. Foreground effects disabled to preserve requested color.
- `ios/project.yml` selects MomentumIcon as primary icon. XcodeGen recognizes
  `wrapper.icon`; excluded it from the fast native view-test resource target.
  Existing bitmap retained as reference. No dependencies/shared-core/UI logic changes.
- Scoped verification on dirty `task/ios-app` based on `7ec82e9`: final Xcode 27
  simulator app build passed (`/tmp/momentum-dark-icon-final-build.log`); app plist
  selects MomentumIcon for both iPhone and iPad. Existing unrelated Text-concatenation
  deprecation remains. No icon compiler errors or warnings.
- Native `ictool` exports inspected for iOS 26/27 dark and default, iOS 27 tinted,
  and 64-point legibility. Filled outlines corrected an intermediate iOS 26 stroked-path artifact.
  Both dark exports decode to exact `[255,102,0,255]` in sRGB inside the checkmark,
  with a neutral dark gradient. A false shifted reading came from converting an
  already decoded calibrated NSColor; direct sRGB Core Graphics decode verified it.
- Reviewable previews, source and exact export command: [icon design notes](../ios/Design/README.md).
  JSON/SVG parse and `git diff --check` pass. Physical-device Home Screen appearance
  selection not tested; renderer/build validation does not close broader iOS parity
  or accessibility findings. No commit, push or phone installation.

## 2026-09-16 — shared task automation and URL entry (F-031/F-040)

- Dirty `task/ios-app`, based on `7ec82e9`; local changes only. iOS now compiles
  the existing Mac App Intents, entities and localized phrases. Create, find,
  complete/reopen, plan Today and open preserve Mac parameters/results. Shared
  `EngineAutomation` maps native parameters to Rust; iOS runs it on `EngineWorker`,
  while the Mac wrapper retains `AppState.apply` for refresh/index/undo/sync.
- One mobile model/engine handles UI, URL, notification and intent entry. Concurrent
  cold model tests prove a single worker and list invalidation. Open Task defers
  presentation while an existing capture/editor owns a draft. Background mutations
  await the notification reconciliation drain. iOS intent authentication is required.
- Shared URL decoding supports both registered schemes and desktop aliases,
  first-value parameters, notes/due/tags and title completion. URL creation without
  a due date remains unscheduled; receiving a URL does not select another tab.
- Independent source review caught suppressed startup errors and repeated per-ID
  lifecycle work in entity resolution. Replaced that loop with one throwing runtime
  acquisition and one actor batch; stale query IDs are omitted, while mutations
  still validate the entire batch. Red/green regression and follow-up review passed.
- Native URL acceptance passed on iOS 26.5 and 27 through a warm Safari handoff
  and a cold `XCUIApplication.open` invocation, including selected-tab preservation,
  persistence, complete and Undo. Final iOS 27 suite:
  `/tmp/momentum-automation-native27-registration.xcresult` (two passed, 72.246s);
  final iOS 26.5 suite: `/tmp/momentum-automation-native26-development.xcresult`
  (two passed, 62.500s). Earlier URL failures
  were test assumptions, Safari selector discovery and a prohibited URL open
  from the test runner, not hidden product fixes.
- **The App Intents test framework remains blocked.** Apple's iOS 27 test framework
  rejected the Customer runtime with `AppIntentsServicesSecurityErrorDomain` 803.
  The dedicated iOS 27 test target skips only this restriction; unexpected errors
  still fail. A separate target prevents iOS 27 framework dependencies from breaking
  the iOS 26 UI-test loader. Source/build/adapter tests do not prove Shortcuts
  invocation, authentication or suspended execution. Native Shortcuts discovery
  separately shows all five actions on iOS 26.5/27, and Create Task passes via the
  actual system title prompt with task readback and persistence after relaunch:
  `/tmp/momentum-automation-native27-registration.xcresult` (Create Task 38.991s).
  The other actions and cold/background/locked-device invocation still need
  acceptance. Mac cold invocation and earlier deferred Spotlight acceptance
  are unchanged.
- Final package regression: 73 mobile tests/14 suites (0.110s execution) and
  127 Mac tests/30 suites (1.968s) passed. Logs:
  `/tmp/momentum-automation-mobile-final-tests.log` and
  `/tmp/momentum-automation-macos-final-tests.log`. Final Mac app build also passed
  (`/tmp/momentum-automation-macos-final-build.log`). Full parity is still open,
  including sync/backup, Spotlight, keyboard commands, accessibility remediation
  and device/background/performance work.
- iOS startup refreshes App Shortcut parameters outside preview mode, matching
  the existing Mac hook and [Apple’s sample](https://developer.apple.com/documentation/appintents/acceleratingappinteractionswithappintents/).
  The final iOS 27 native pass includes this registration.
- The separate `MomentumIntentTests` target builds and loads on iOS 27. Its one
  chain test explicitly skipped on security error 803 (5.700s); no native chain
  acceptance is claimed. `/tmp/momentum-intent-harness27-final.xcresult`.
- Final iOS 27 fast native suite: 11 tests passed (0.406s execution, 8.845s
  command), including the two real-model concurrency/routing tests and nine
  rendering/layout checks. Result:
  `ios/DerivedData/TestReports/views-1789617930383299000.xcresult`.
- iOS 26.5 initially failed Shortcuts provider resolution before the title prompt.
  A disposable one-action app reproduced the same code 1 error under unsigned and
  ad-hoc signing. Its runtime log reported missing team identity. Actual signing
  with an existing Apple Development identity (verified certificate authority and
  populated TeamIdentifier) made the probe pass, then made Momentum pass too.
  Xcode signing arguments alone retained an ad-hoc product; exact bundle signature
  inspection was necessary. No application workaround or security/account change.
  Probe evidence: `/tmp/momentum-intent-probe/actual-development-result.xcresult`;
  Momentum: `/tmp/momentum-automation-native26-development.xcresult`, Create Task
  33.735s and URL 28.765s. The former QA signing section was removed with the
  historical system-test targets; [current test lanes](../ios/TESTING.md) preserve
  that distinction.
- Final iOS 26.5 fast native suite: 11 tests passed (0.334s execution, 3.825s
  command); `ios/DerivedData/TestReports/views-1789618136425182000.xcresult`.
  Final German catalog coverage 239/239 and `git diff --check` pass. URL acceptance
  is separately Verified as F-040; broader native automation remains In progress
  as F-031. Physical-device behavior and the remaining actions are not inferred
  from simulator or adapter results.
- Local documentation links pass. Both dedicated QA simulators were restored to
  their initial Shutdown state; no phone installation, commit, push or release.

## 2026-09-17 — backup and Nextcloud safety foundation (F-025/F-029)

- Prior goal turn classified as progress: shared automation code and native evidence
  changed authoritative state. Current dirty `task/ios-app` remains based on `7ec82e9`;
  all work local. Read current source before choosing this next parity prerequisite.
- Reproduced B-019/B-020 with a paused real HTTP exchange and disposable stores.
  Original sync reported success after restore and regressed the concurrent edit's
  clock. Initial fixture failure was an accepted nonblocking socket on macOS;
  explicitly blocking that fixture socket exposed the intended product failures.
- Shared exchange now mutates only its in-memory snapshot. Final persistence is under
  the engine lock after generation validation and stable-ID pending merge; sync stays
  busy until that commit finishes. Local edits run while the GET is paused. Retain
  live vector clocks, summary claims and nearby metadata. Persistence errors propagate.
- Replacement invalidates later network steps as well as the local commit. A default
  30-second whole-exchange deadline bounds network waits; each request uses its remaining
  budget. Collection creation retries once rather than recursively without a bound.
  Cancellation cannot recall a server-accepted request; it prevents subsequent work
  and local commit. External provider/background cancellation and P2P integration are
  not yet implemented. No mobile sync/restore interface has been exposed prematurely.
- B-021: arbitrary JSON can no longer silently mean an empty backup. Valid raw/wrapped
  exports and explicitly empty task collections still parse. Invalid import preserves
  tasks, pending operations, an actual existing undo batch and reopened disk state.
- Targeted evidence: `/tmp/momentum-transport-red.log`,
  `/tmp/momentum-transport-cancel-red.log`, `/tmp/momentum-backup-validation-red.log`,
  `/tmp/momentum-backup-core-red.log`, and `/tmp/momentum-transport-final-targeted.log`.
  Disabling the deadline check deliberately fails the stalled-request regression
  (`/tmp/momentum-deadline-fault.log`); source was restored before broad checks.
- Remaining before native restore: P2P late-result exclusion and provider ownership,
  explicit cancellation/expiration boundary, import persistence-error handling and
  interrupted multi-file commit recovery, then security-scoped picker/export and
  destructive confirmation UI. Current Store replacement still ignores save errors;
  these fixes do not establish that broader durability claim.
- Broad Rust validation passed: 213 tests with
  `cargo test --workspace --exclude momentum`, and 213 with
  `--all-features --all-targets`, including CLI, notification ledger, model,
  store, sync and local P2P fixtures. Logs: `/tmp/momentum-transport-workspace.log`
  and `/tmp/momentum-transport-all-features.log`. Five new core transport/import
  tests, two exchange tests and one model validation test are included.
- Regenerated Apple Rust/UniFFI artifacts for Mac, device, arm64 simulator and
  x86_64 simulator (`/tmp/momentum-transport-apple-core.log`). Public generated FFI
  APIs were not hand-edited or expanded; native clients retain their existing API.
- Independent agent review could not start because the session's agent-thread
  limit rejected both dispatch and reuse. Local source/diff review continues;
  independent final review remains an explicit completion gate.
- Final Apple consumer validation: macOS app build and iOS simulator app build passed
  (`/tmp/momentum-transport-macos-build.log`, `/tmp/momentum-transport-ios-build.log`).
  127 MomentumKit tests/30 suites passed in 2.313s; 73 mobile tests/14 suites passed
  in 0.107s (`/tmp/momentum-transport-macos-tests.log`,
  `/tmp/momentum-transport-mobile-tests.log`). These are package execution timings,
  not full build times. No native UI or physical-device acceptance is claimed for
  this shared-core step; no mobile document interface was added.
- Final source review confirms exchange contains no persistence call, public `sync`
  retains persistence for exclusive-store consumers, and FFI signatures are unchanged.
  Documentation links and `git diff --check` pass. User stores, credentials, physical
  devices and existing simulators were not used; all network fixtures use loopback.


### 2026-09-17 — journaled restore and checked Apple startup (B-022/B-023)

- **Goal classification: progress.** macOS feature parity on iOS remains the completion
  criterion. Work is local in dirty `task/ios-app` (base `7ec82e9`); no commit, push,
  release, personal task-store mutation or physical-device installation.
- Added an undo journal for the existing state/pending/metadata JSON files. Failed
  import now reports an I/O error and retains live tasks, pending operations and undo;
  startup recovers an interrupted transaction before exposing a store. Corrupt or
  incomplete recovery records remain preserved. The CLI reports a normal JSON error,
  and file-monitor reload retains its existing owner after a recovery failure.
- Added checked UniFFI startup. iOS shows a native unavailable screen with retry and
  diagnostic details; successful retry restores the existing tab selection. macOS
  presents a native retry/quit alert. English/German copy is included. Linux's legacy
  fatal recovery boundary remains an explicit implementation gap.
- Tests exit a real child process at six commit boundaries and compare all three
  files with their coherent old/new images. They also cover interrupted first save,
  failed later writes, invalid/incomplete recovery records, safe orphan cleanup,
  failed import, checked startup and retry. This is process-interruption evidence,
  not a physical power-loss guarantee or cross-process locking implementation.
- Durability increased repeated-write cost. Demo/preview seeding now uses one ordered
  durable batch; task rules, operation ordering and clocks remain tested. The core
  suite fell from 41.59 to 17.41 seconds with batching, but remains slower than the
  preceding 1.09-second run. B-023 remains open for isolated action/bulk measurements,
  broader batching and device energy/latency acceptance. No test disables durability.
- Shared verification: store 14/14; final standard and all-feature/all-target Rust
  workspaces each passed 225 tests, including the final file-monitor regression.
  Final Swift package and native-view verification is recorded below when complete.
- Independent review remains unavailable because this task's agent thread capacity
  was exhausted earlier; no fresh independent review is claimed. Manual review found
  and covered the file-monitor panic path. Remaining parity also includes provider/
  P2P cancellation, mobile document flows, notifications/background/device checks,
  Spotlight, keyboard and the outstanding accessibility findings.

- Final package checks passed: 74 mobile tests/14 suites in 2.168 seconds and 127 Mac
  tests/30 suites in 15.823 seconds, run sequentially after core preparation. Demo
  batching reduced the Mac run from its initial 119.134 seconds, but both remain
  slower than the previous transport-only baseline; B-023 stays open.

- Image inspection caught B-024: a German locale in the old component host still
  rendered English because its main bundle lacked the app catalog. Added the real
  catalog and an explicit German-resource assertion. Corrected captures now show
  German in both appearances. Retry stays in a bottom safe-area inset so the long
  explanation can scroll independently at AX5; a half-point size tolerance accounts
  for native pixel rounding at the 280-point fixture width.

- Final native component/model tests: 13/13 on iOS 27 in 0.900 seconds and 13/13 on
  iOS 26.5 in 0.932 seconds (runner wall time 19.029/14.231 seconds). Result bundles:
  `ios/DerivedData/TestReports/views-1789652315821890000.xcresult` and
  `views-1789652334970159000.xcresult`. Scoped recovery/locale/rendering checks passed;
  spoken VoiceOver, full-app retry interaction and the Mac alert remain unverified.
- An otherwise idle 30-add offline CLI fixture measured median 55.89 ms, p95 61.63 ms,
  max 64.38 ms including process startup/load; all data was temporary. This is not an
  isolated core, iPhone, bulk-action or energy measurement. B-023 remains open.
- Both QA simulators were already Shutdown after native tests; no device data was
  erased. German catalogs have complete coverage (247 iOS / 301 Mac nonempty
  translatable entries); changed-document relative links and diff whitespace pass.

- Verification logs for this pass are `/tmp/momentum-durability-final-{workspace,
  all-features,mobile-tests,macos-tests,views27,views26}.log`; the final component
  results supersede the first English-only captures. Both 26.5 and 27 German AX5
  light/dark images were inspected. Final build logs use the `verified-` prefix.
- Next concrete work: batch production core mutations without weakening failure/
  crash semantics (B-023), add a recoverable Linux startup boundary (B-022), then
  finish provider/P2P replacement exclusion and native iOS backup import/export.
  Full parity and accessibility completion are not claimed by these scoped checks.

- Final macOS and iOS simulator app builds passed after the last UI/core edits;
  both linked binaries contain the final reload guard. All four Apple Rust slices
  were regenerated; fast-test preparation passed in 2.812 seconds. Platform-wide
  status remains In progress/Implemented because the recorded native and performance
  gaps remain, despite the passing scoped builds and tests.


### 2026-09-17 — one durable commit per logical edit (B-023/B-025)

- **Previous goal turn: progress.** The crash journal and checked startup are real
  implementation/test evidence, while iOS parity remains unfinished. Current work
  stays local in dirty `task/ios-app`, preserving the existing user work.
- Root cause confirmed: completing twenty tasks previously produced twenty sync
  wakeups observing one additional completed task each. Private candidate transactions
  now publish the complete durable batch once. Failed saves retain original tasks,
  pending operations, clocks and undo, with a structured save-error outcome.
- Bulk completion/delete/reopen, scheduling/tag/project moves, reorder/undo, form
  saves, compound capture/paste, repeat creation and CLI dispatch use the shared Rust
  rules. No duplicate native task rules or disabled durability were introduced.
- One disposable debug sample of 100-task actions measured completion 48.93 ms,
  undo 52.60 ms, and pasting 100 tasks 56.29 ms, including journaled persistence.
  This is a local sample, not iPhone frame/battery acceptance. Single-write cost,
  large-store memory/latency and native error handling remain part of acceptance.
- The independent-agent review gate is still unavailable at the task's exhausted agent
  capacity; no new independent review is claimed.
- Final shared checks passed 234 tests in each standard and all-feature/all-target
  workspace run, with the manual latency benchmark intentionally ignored. The GTK
  consumer compiles with its tests; this is not Linux interaction verification.
- Final Swift package checks passed: 78 mobile tests/14 suites in 2.171 seconds and
  128 Mac tests/31 suites in 11.466 seconds. These include failed notification-action
  retry, rejected capture without orphan tags (B-026), automation failure propagation
  and Mac form outcomes. macOS explicit Create/Done retains the sheet on save error;
  alternate dismissal and Linux draft recovery still need separate acceptance.
- Three full-app flows passed on each iOS 26.5 and 27 simulator: edit/save/delete/undo,
  duplicate with current draft, and tabs/create/complete/undo/relaunch. Result bundles
  are `/tmp/momentum-batching-native26.xcresult` and
  `/tmp/momentum-batching-native27.xcresult`. The 26.5 app preceded the last rejected-
  capture guard; the final native component/model runs below cover that guard on both.
- Final native component/model suites passed 14/14 on iOS 27 in 1.026 seconds and
  iOS 26.5 in 1.025 seconds. The added app-model test uses the real Rust engine to
  verify rejected tag-only input, retained drafts after write failure, no success
  revision/feedback on failure, and exactly one task after retry. Result bundles:
  `ios/DerivedData/TestReports/views-1789654125131988000.xcresult` and
  `views-1789654147643274000.xcresult`. Both QA simulators ended Shutdown; no erase or
  personal-device installation occurred.
- All three Apple string catalogs have German coverage for nonempty translatable
  keys. Changed-ledger relative links and diff whitespace checks pass. These scoped
  checks do not verify spoken VoiceOver, full-device energy/frame performance,
  provider/P2P replacement exclusion, native backup flows or complete app parity.
- Final macOS app build/relink passed with the final core guard; all four Apple core
  slices were regenerated and fast-test preparation passed in 3.025 seconds. Logs:
  `/tmp/momentum-batching-final-{mobile,macos,views27,views26,macos-build,prepare}.log`;
  shared checks use `/tmp/momentum-batching-verified-{workspace,all-features,gtk}.log`.
  No commit or push. Next: close provider/P2P replacement exclusion before exposing
  native backup restore, then continue the outstanding platform integration checks.

### 2026-09-17 — durable nearby receive and restore exclusion (B-027/B-028)

- **Previous goal turn: progress.** It completed final shared/Apple regression
  verification and recorded real remaining parity gaps. Current work stays local in
  dirty `task/ios-app` based on `7ec82e9`; no release or personal data is involved.
- Closed shared-core gaps that blocked safe native backup work: nearby inbox
  consumption now follows a durable candidate commit, stopped runtimes cannot apply
  late data, start/stop/restore serialize provider admission, and opposite providers
  are rejected while one is active. A persisted restore epoch excludes pre-restore
  queued data after process restart while retaining pairing identity and trust.
- Regression fixtures reproduced failed peer publication, active-runtime restore,
  stale queued data after restart and silent corrupt-journal reset, then passed with
  the fixes. Corrupt journals now remain intact and startup returns an error.
- A separate stalled-socket fixture exposed uncancelled Sync All requests: shutdown
  took 5.002 seconds before the fix. Supplying LibreSync's cancellation token closes
  those sockets promptly; bounded discovery still has its two-second timeout.
- Focused checks passed nine core P2P tests and eight transport unit tests, including
  actual isolated runtimes, failed saves/retry and acknowledgement with newer arrivals.
  Final full workspace and Apple consumer verification is recorded below when done.
- Independent review remains unavailable at this task's previously confirmed agent
  capacity limit. Manual review covered lock order, durable restore boundaries,
  cancellation propagation and acknowledgement ordering; this is not independent
  review or physical-device sync/accessibility acceptance.
- Before the final acknowledgement-barrier correction, standard and all-feature/
  all-target Rust workspace runs each passed 243
  tests, with the manual edit benchmark ignored. GTK consumer/test compilation also
  passed. The full runs include the real local two-device pairing/exchange/bootstrap
  fixture, not just mocks. Logs: `/tmp/momentum-p2p-final-{workspace,all-features,gtk}.log`.
- Regenerated all four Apple core slices. Swift packages passed 78 mobile tests in
  2.119 seconds and 128 Mac tests in 12.511 seconds. Logs:
  `/tmp/momentum-p2p-{prepare,mobile,macos}.log`. These precede the final barrier
  correction; final acceptance checks follow below.
- Remaining transport acceptance includes acknowledgement failure followed by
  provider switching, bounded Nextcloud lifecycle cancellation, native recovery and
  physical-device behavior. Close those boundaries before treating mobile backup
  restore or full iOS sync parity as verified.
- Manual review found a final journal race: store application could finish before
  stop, but acknowledgement could write the old journal after a replacement runtime
  started. A deterministic paused-acknowledgement test reproduced it. Stop now drains
  the whole receive/commit/ack section; callbacks run after releasing the barrier to
  permit synchronous stop. The earlier iOS 26 component run correctly refused stale
  preparation after this source edit; it is not counted as a pass. Verification was
  restarted from frozen sources, using `/tmp/momentum-p2p-accepted-*.log` below.
- Frozen-source Rust acceptance passed 245 tests in each workspace configuration,
  including both new barrier/delegate cases; GTK consumer/test compilation passed.
  Regenerated Apple packages passed 78 mobile tests/14 suites in 2.239 seconds and
  128 Mac tests/31 suites in 12.318 seconds. These supersede the pre-barrier counts.
- Both final Apple app builds passed. Native component/model suites passed 14/14
  on iOS 27 in 1.094 seconds and iOS 26.5 in 0.868 seconds. Final result bundles:
  `ios/DerivedData/TestReports/views-1789655405060174000.xcresult` and
  `views-1789655546764984000.xcresult`. The first 26.5 run reported only 13 tests,
  omitting TaskMutationIntegrationTests despite its presence in the built binary.
  Explicit selection passed that test; a subsequent full run executed all 14.
  The omission's cause remains unconfirmed, and the 13-test result is not used as
  complete-suite evidence. Keep checking executed inventory, not exit status alone.
- Both QA simulators ended Shutdown. No personal-device installation, data erasure,
  commit or push occurred. Final preparation refreshed in 2.973 seconds; changed
  documentation links and diff whitespace pass. Native P2P permission/lifecycle and
  physical-device convergence remain unverified; these component tests validate
  existing app/model behavior against the updated core, not the future sync UI.
- Next concrete work: reproduce and cover acknowledgement failure across a provider
  switch, then complete explicit Nextcloud cancellation and native backup/provider
  flows. Full parity remains active; accessibility and device acceptance are still
  required in addition to the passing scoped checks.

### 2026-09-17 — peer retry receipts and explicit Nextcloud cancellation (B-029/F-025)

- **Previous goal turn: progress.** It fixed receive/restore/acknowledgement races,
  added cancellable peer requests and verified the shared/Apple consumers. Current
  work remains local in dirty `task/ios-app` based on `7ec82e9`.
- Reproduced the remaining cross-provider retry failure with a real isolated
  Nextcloud exchange: a previously received AddTask replayed after pending cleared,
  undoing a later completion. Added durable exact receipts separate from the upload
  queue. Bootstrap-covered operations get receipts too; the next receive prunes
  acknowledged IDs so ordinary receipt history does not grow indefinitely.
- Added the core/UniFFI `cancel_nextcloud` boundary. Admission and snapshot-generation
  capture now share one owner lock; cancellation invalidates that generation under
  the same lock used for final commit. The active lease remains held until the actual
  request/exchange returns, preventing premature admission of another provider.
- Cancellation is cooperative between requests and before commit. It does not
  forcibly close an in-flight ureq socket; the existing 30-second whole-exchange
  deadline still applies. Its Boolean means an active exchange was signalled, not
  that networking has stopped. Native lifecycle code must await the exchange.
- Red/green HTTP-boundary tests verify no later PUT/commit/success after cancellation,
  preserved edits on disk, a retained active lease while the request drains, idle
  cancellation behavior and a successful subsequent exchange. Full final checks
  follow below; native lifecycle/permission/device acceptance is still outstanding.
- Independent review remains unavailable at the previously confirmed agent capacity
  limit. No independent review, physical-device validation or full parity is claimed.
- Final shared verification passed 248 tests in each standard and all-feature/
  all-target workspace configuration, with the manual benchmark ignored. The core
  also compiles without its optional P2P feature, and the GTK consumer/test target
  compiles. Logs: `/tmp/momentum-receipts-final-{workspace,all-features}.log`,
  `/tmp/momentum-receipts-no-p2p.log` and `/tmp/momentum-receipts-gtk.log`.
- Regenerated all four Apple core slices and the Swift binding, which exposes
  `cancelNextcloud() -> Bool`. Package checks passed 78 mobile tests/14 suites in
  1.972 seconds and 128 Mac tests/31 suites in 12.492 seconds. Logs:
  `/tmp/momentum-receipts-{prepare,mobile,macos}.log`. Final app/native checks follow.
- Final macOS and iOS simulator app builds passed. All 14 native component/model
  tests executed and passed on iOS 27 (1.167 seconds) and iOS 26.5 (0.954 seconds).
  Result bundles: `ios/DerivedData/TestReports/views-1789656163057638000.xcresult`
  and `views-1789656187910677000.xcresult`; complete test inventories were checked.
  Final build/view logs are `/tmp/momentum-receipts-{macos-build,ios-build,views27,
  views26}.log`. Preparation refreshed in 2.785 seconds; documentation links and
  diff whitespace pass. No commit, push or physical-device installation.
- Next concrete work: native Settings backup import/export, using the shared core
  and system document interfaces, explicit restore confirmation, preserved failure
  state, and task/notification refresh after successful replacement. Then integrate
  provider settings and lifecycle cancellation with native permission/device checks.
  Passing component tests do not verify those still-missing flows or full parity.

### 2026-09-17 — native iOS backups and Settings text contrast (F-029/B-030)

- **Previous goal turn: progress.** Peer retry receipts and explicit Nextcloud
  cancellation were implemented and checked across shared/Apple consumers. This
  turn continues locally in dirty `task/ios-app`, based on `7ec82e9`; no commit/push.
- Added a focused Backups page in Settings with native JSON document import/export,
  SF Symbols, English/German descriptions, explicit irreversible replacement
  confirmation, progress, retryable errors and success only after the actual save
  or restore completes. File reads coordinate security-scoped access off the main
  actor and retain immutable bytes through confirmation. Temporary core files are
  removed after use; Rust retains serialization, validation and replacement rules.
- Restore protects an active capture/editor draft, prevents interactions during
  replacement, preserves the selected tab and uses normal task invalidation and
  notification reconciliation after success. No new dependency, schema or Rust
  change. Physical notification delivery is not inferred from that refresh path.
- The new native audit reproduced insufficient title contrast in Settings buttons
  (B-030). Explicit `Color.primary` fixes the text while retaining exact #FF6600
  decorative symbols. The iOS 27 contrast/hit-region/element-detection audit passed
  after the fix; the original failure is `/tmp/momentum-backup-ui-27.xcresult`.
- Fast mobile checks passed 86 tests/15 suites in 2.627 seconds, including eight new
  backup tests. Those cover actual Rust round trips, malformed JSON, failed-write
  retry, cancelled reads, operation exclusion and export completion semantics.
  The first native iOS 27 run passed all 18 component/model tests in 1.570 seconds.
  Final native/UI results after the contrast correction are recorded below.
- Initial UI round-trip testing saved a real local file, then failed because the
  importer opened an empty Recents screen. The test now follows Browse → On My
  iPhone. Cancellation assertions were strengthened to require re-enabled app
  controls, rather than presence of views beneath a system sheet. Earlier weak
  cancellation results are not used as complete acceptance evidence.
- Independent review remains unavailable at the previously confirmed agent-capacity
  limit; review here is manual. Third-party/cloud file providers, spoken VoiceOver,
  physical-device performance and provider-lifecycle acceptance remain separate.
- Final backup UI acceptance passed two tests on each runtime: iOS 27 in 82.988
  seconds and iOS 26.5 in 72.420 seconds. Both exercised real local Files export,
  cancelled confirmation preserving newer tasks, confirmed replacement, selected-tab
  preservation, cold persistence, interactive export dismissal and import cancellation.
  Both initial-screen contrast/target/element audits and replacement-alert contrast
  audits passed. Bundles: `/tmp/momentum-backup-final-audit27.xcresult` and
  `/tmp/momentum-backup-final-audit26.xcresult`. No cloud/provider account was used.
- Final backup component/model checks executed all 18 tests on each runtime:
  iOS 27 in 1.622 seconds (`views-1789657867984507000.xcresult`) and iOS 26.5 in
  1.412 seconds (`views-1789657892897116000.xcresult`), under
  `ios/DerivedData/TestReports`. Preparation refreshed in 3.670 seconds.
- During final verification, the user requested white text on Today’s Add task
  button. Today now uses white label/plus without changing the fill; Increase
  Contrast retains adaptive contrasting ink. This is an explicit styling preference,
  not a resolution of B-013’s standard-contrast limitation. Native checks after
  that scoped change are recorded below. Other task screens retain their existing
  foreground behavior.
- Next parity work: native provider settings/lifecycle cancellation with Keychain
  error handling and isolated transport acceptance, then remaining Spotlight, native
  automation, notification/background and physical accessibility/performance checks.
  Full macOS parity is still active and incomplete.
- After the white Today-button change, all 18 native component/model tests passed
  again on iOS 27 (1.497 seconds) and iOS 26.5 (1.331 seconds). Bundles:
  `ios/DerivedData/TestReports/views-1789657942025548000.xcresult` and
  `views-1789657961533229000.xcresult`. Light/dark button renders were inspected and
  show white text/plus. The German AX5 backup render also shows the corrected system
  title color. This final view build compiles the real changed TaskScreen; a new
  physical-device installation was not performed.
- Both QA simulators were confirmed Shutdown after verification. Changed local
  documentation links and diff whitespace pass. No data erasure, commit, push or
  personal-device installation occurred.

### 2026-09-17 — sync operation admission and checked mobile credentials (F-025/B-031/B-032)

- **Previous goal turn: progress.** Native backups were implemented and verified on
  both iOS versions; the requested white Today action was applied with the existing
  Increase Contrast fallback. Current changes remain local in dirty `task/ios-app`,
  based on `7ec82e9`; full macOS parity is still active and incomplete.
- Added a single-use Rust `SyncCancellation` object and additive
  `sync_nextcloud_cancellable`. An atomic phase transition covers the gap before
  blocking FFI admission, ongoing HTTP checkpoints and final commit. Queued/active
  cancellation is accepted; cancellation after commit admission or completion is
  rejected. The transport lease remains held until I/O drains. No immediate socket
  abort is claimed; the existing exchange deadline remains in force. The desktop
  method delegates through a fresh operation and preserves its signature.
- Added checked shared Apple Keychain Data APIs and accurate failed-deletion results.
  The mobile connection is a single atomic device-only record, including all fields
  and secrets. Missing, denied and corrupt records are distinct outcomes. Existing
  desktop accounts/default protections and task/backup formats are unchanged.
- Added the mobile operation adapter: network FFI runs on a detached utility task,
  leaving the local engine actor available. Swift cancellation signals the core
  handle even when already cancelled before dispatch. A commit that wins the final
  boundary remains a reported success; cancellation cannot conceal committed data.
- Initial new-API tests failed to compile as expected before implementation; these
  are API-first red checks, not claims of pre-fix runtime reproduction. Runtime
  tests now cover pre-admission cancellation, paused real HTTP cancellation, no
  upload/commit, pending edits, lease retention, fresh/reused handles, Keychain
  failure statuses, actual isolated record round trips and corrupt-record retention.
- Standard and all-feature/all-target Rust workspace configurations each passed
  250 tests; no-P2P core and GTK consumer/test compilation passed. Logs:
  `/tmp/momentum-sync-operation-{workspace,all-features,no-p2p,gtk}.log`. All four
  Apple slices and bindings were regenerated through the existing build tooling.
- Apple packages passed 92 mobile tests/16 suites in 2.339 seconds and 133 Mac
  tests/32 suites in 11.607 seconds. Nine Python runner regressions pass. Logs:
  `/tmp/momentum-sync-operation-{mobile,macos,runner-tests}.log`.
- The real native Keychain test exposed unsigned-host failure `-34018` (B-032).
  Local ad-hoc simulator signing fixes it without a personal certificate or team.
  Both final native runs executed all 20 tests: iOS 27 in 1.540 seconds and iOS 26.5
  in 1.556 seconds. Keychain attributes read back After First Unlock This Device Only,
  and queued cancellation preserves the app’s real isolated core store. Bundles:
  `ios/DerivedData/TestReports/views-1789658783726549000.xcresult` and
  `views-1789658803097932000.xcresult`. Locked physical-device behavior is unverified.
- Review capacity was rechecked; a precisely scoped independent review dispatch
  still failed with the agent thread limit. Review for this change is manual; no
  independent review is claimed. Both Debug app builds subsequently succeeded:
  `/tmp/momentum-sync-operation-macos-build.log` and
  `/tmp/momentum-sync-operation-ios-build.log`. Core preparation was refreshed before
  the following native sync work.
- **Next concrete work:** bind the checked connection and cancellable operation to
  native Sync Settings and an event-driven coordinator. Preserve Off on fresh
  installs and in preview/tests, save errors and drafts, selected-provider exclusion,
  debounced edits, foreground/background teardown, restore admission and persistent
  status/retry. Then implement native LibreSync pairing and isolated peer acceptance.
  These foundation tests do not verify the still-missing UI or lifecycle behavior.


### 2026-09-17 — native Nextcloud settings and foreground coordinator (F-025/B-033/B-034)

- **Previous goal turn: progress through verification.** Readback confirmed the white
  Today action and both previously running app builds. Work remains local in dirty
  `task/ios-app` based on `7ec82e9`; no full parity completion is claimed.
- Added native Sync settings with a dedicated provider selection page, permanently
  labeled connection fields, secure password fields, encryption/compression/automatic
  options, save/retry, pending changes, last successful exchange and progress. EN/DE
  resources are included. A persistent task-list recovery link opens the same screen.
- New presentation coordinator starts Off by default, never reads production secrets
  or starts transport in preview/test mode, retains failed saves/drafts and saved
  connections when Off, and records persistent failure categories. Only Nextcloud is
  currently available on iOS; LibreSync remains a parity requirement, not a completed
  or intentionally inapplicable provider.
- Manual/automatic exchanges consume the existing shared engine through its utility
  adapter. Automatic edits coalesce for 20 seconds, successful/failed foreground
  checks recur after five minutes, and a foreground return retries after the prior
  cancellation drains. No schedule runs while inactive/Off. Sync commits refresh
  tasks/notifications without scheduling a new local-edit sync loop.
- Changing connections/providers and restoring a backup block admission and await
  cancellation drain. Scene inactivity cancels promptly. A UIKit execution allowance
  begins before transport and ends on completion/expiration; it does not promise
  indefinite background I/O or immediate socket abort. B-033/B-034 record runtime-red
  regressions caught and fixed during this implementation.
- First render inspection found provider truncation at AX5 and disappearing field
  labels. The provider now uses a navigation selection list, and fields retain their
  captions. The fixture was corrected to host the screen inside NavigationStack;
  otherwise SwiftUI disables navigation links and renders misleading dimmed labels.
- Verification and final native UI evidence follow below. Full iOS WebDAV exchange,
  production setup interaction, real suspension/expiration, LibreSync pairing,
  physical VoiceOver and energy verification remain outstanding. No real credentials,
  task data, external accounts or personal devices were used.

- The user then reported two-tone Today background bands (B-036). Source and
  [Apple's scroll-edge documentation](https://developer.apple.com/documentation/swiftui/scrolledgeeffectstyle)
  identify the explicit hard edge effect as the cause. RootView now hides those
  effects, preserving the native floating controls and adaptive grouped canvas.
  Native light/dark pixel checks cover all four tabs; results follow.
- The first actual Sync Settings audit caught a dimmed disabled provider label in
  isolated mode (B-035). It is now a readable, noninteractive Off status. The original
  failed Xcode invocation continued collecting a confirmed live `simctl diagnose`
  child (600-second bound); it was not restarted or treated as complete during that
  collection. Independent background verification uses the other QA simulator and
  a separate derived-data directory, with optional diagnostic collection disabled.

- Final coordinator package validation passed 103 tests/17 suites in 2.623 seconds
  (`/tmp/momentum-sync-ui-final-fast.log`). The native suites passed all 25 tests:
  iOS 27 in 1.891 seconds and iOS 26.5 in 1.808 seconds, with bundles
  `ios/DerivedData/TestReports/views-1789659753897716000.xcresult` and
  `views-1789659774066848000.xcresult`. These include actual isolated core/Keychain
  boundaries and injected UIKit allowance ordering, not live iOS HTTP acceptance.
- The original failed Sync audit finished with exit 65 after its optional diagnostic
  collector was explicitly stopped following process/parent confirmation. The failed
  bundle was finalized and preserved. The fixed Sync screen passed the scoped native
  contrast/hit-region/element audit on iOS 26.5 in the following UI run.
- The first background run passed three UI tests in 51.786 seconds at
  `/tmp/momentum-uniform-background26.xcresult`. Screenshot inspection showed that
  both appearance cases rendered light despite setting appearance before launch.
  This run proves the light canvas and Sync audit only. The test now switches style
  after launch and independently asserts canvas brightness, preventing false dark
  coverage. Final strengthened runs are recorded below.

- Strengthened actual-app background verification passed on iOS 27: three tests in
  56.655 seconds (`/tmp/momentum-uniform-background27.xcresult`), including Sync's
  native audit. The corrected iOS 26.5 light/dark cases passed in 41.339 seconds
  (`/tmp/momentum-uniform-background26-verified.xcresult`). All four tabs are sampled,
  actual appearance brightness is asserted, and iOS 27 light/dark Today screenshots
  were visually inspected. B-036's reported canvas bands are fixed for this scope.

### 2026-09-17 — consistent white default-orange button foreground (F-019/B-013)

- Latest user steering supersedes the Today-only override: default #FF6600 filled
  buttons use white text/symbols. The user clarified that Increase Contrast is the
  only exception and must retain calculated contrasting ink. The shared
  native accent policy now supplies this ink to every floating Add and sheet commit
  action; the default palette selection check follows it too. Custom colors keep
  their adaptive foregrounds. No shared-core or desktop behavior changed.
- Before implementation, updated native tests failed with six assertions across
  light/dark rendered sheet symbols and all four light/dark/contrast trait combinations
  (`views-1789660783584712000.xcresult`). The existing calculated default was black.
  B-013 remains open: approved standard-contrast white/orange styling is not a
  contrast remediation.
- The clarified Increase Contrast exception first failed both high-contrast trait
  assertions (`views-1789660880878941000.xcresult`), then passed after moving the
  decision into the dynamic UIColor resolver. Final full native suites passed
  25 tests each: iOS 27 in 1.933 seconds (`views-1789660911047873000.xcresult`)
  and iOS 26.5 in 1.870 seconds (`views-1789660931739741000.xcresult`).
  These verify exact orange, all light/dark/contrast trait combinations, actual
  white rendered commit symbols, and existing layout/integration regressions.
  Result bundles are under `ios/DerivedData/TestReports/`. Diff whitespace checks
  passed. Changes remain local; physical-device and full parity acceptance remain open.

### 2026-09-17 — real iOS Nextcloud transport and missing-folder fix (F-025/B-037)

- **Previous goal turn: progress.** The shared orange-button foreground and continuous
  canvas changes reached their recorded iOS 26.5/27 verification scope. Continued work
  uses the same dirty `task/ios-app` checkout based on `7ec82e9`; local changes only.
- Added an iOS loopback-only WebDAV peer using public Network APIs. Native tests execute
  the actual Swift coordinator, isolated Keychain persistence, UniFFI Rust transport,
  HTTP and disk. Authentication, ETags, collection creation and bounded held requests
  are implemented by the fixture; no live service or personal settings are touched.
- The first real exchange caught B-037: ureq rejected MKCOL before dispatch. A new Rust
  missing-collection case reproduced `MethodVersionMismatch(MKCOL, HTTP/1.1)` before
  the fix (`/tmp/momentum-dav-mkcol-red.log`). Allowing WebDAV extension methods in
  the existing scoped agent fixes every client of this shared transport. The initial
  Rust sync suite passed 13 tests, and Apple core artifacts were regenerated.
- Initial native iOS 27 transport acceptance then passed three tests in 1.656 seconds
  (`views-1789661226122134000.xcresult`). These cover plain/encrypted-compressed
  exchange, two peers' offline edits, ETag conflict retry, durable reopen, no unnecessary
  upload, authentication recovery, preserved credentials on Off, and an actual held
  GET cancelled by scene inactivity while local editing remains responsive.
- Added a fourth case for wrong-encryption-password failure, preserving both the remote
  payload and local pending edits, saving a corrected password, then converging both
  peers. Final full native, mobile, shared Rust/CLI and macOS results follow below.
- Remaining F-025 scope: interactive production-style setup, hosted Nextcloud/TLS,
  physical lifecycle/energy behavior and switching to the pending LibreSync native UI.
  A passing local HTTP fixture is not a claim that these broader cases are complete.
- Final shared checks passed: `cargo test --workspace --exclude momentum` and its
  `--all-features --all-targets` variant each ran 251 passing tests, retaining the
  one explicitly ignored manual latency sample. Logs: `/tmp/momentum-dav-workspace.log`
  and `/tmp/momentum-dav-workspace-all.log`. All 133 macOS MomentumKit tests passed
  in 26.680 seconds (`/tmp/momentum-dav-macos-tests.log`); 103 mobile package tests
  passed in 2.494 seconds (`/tmp/momentum-dav-fast.log`). GTK native runtime and
  hosted desktop server interaction were not rerun for this transport-only fix.
- The expanded native suite passed all 29 tests on iOS 26.5 and 27 before separation.
  To preserve the fast UI iteration loop, HTTP acceptance now has its own native
  `MomentumTransportTests` target/scheme and `test.py transport` lane. `all` includes
  fast, views and transport; normal fast/views never start the WebDAV peer. Empty
  transport filters fail, as verified by a runtime-red/green runner regression;
  all nine Python harness tests passed. No new runtime package dependency was added.
- The final separate transport target passed four tests on iOS 27 in 2.194 seconds
  (`transport-1789661397994970000.xcresult`) and iOS 26.5 in 2.367 seconds
  (`transport-1789661418312645000.xcresult`). The regular 25 native view tests remain
  green in 1.934 seconds on iOS 27 (`views-1789661431867614000.xcresult`). Bundles
  are under `ios/DerivedData/TestReports/`; generation and Swift consumers used the
  rebuilt current shared library. Rust formatting, diff whitespace and changed-doc
  local-link checks passed. No commits, pushes, releases or personal-device installs.
- Next: verify native setup/save/reopen/retry interactions in an isolated host, then
  implement native LibreSync pairing and provider switching. Hosted HTTPS, physical
  background/VoiceOver/energy checks and the rest of the parity checklist remain open.

### 2026-09-17 — native Nextcloud setup interaction acceptance (F-025/F-039)

- **Previous goal turn: progress.** Actual iOS loopback WebDAV, the shared missing-folder
  fix and separate transport lane reached their documented verification scope. Continued
  local work remains in dirty `task/ios-app` based on `7ec82e9`.
- Added a separate Sync QA application and UI-test target. It compiles the production
  SyncSettings/AccentTheme/SettingsLabel and coordinator instead of copies. SettingsLabel
  moved unchanged into Design so both products share it. The QA app accepts only a UUID
  fixture identity, uses a separate bundle/container and scoped Keychain/defaults, and
  refuses every transport URL except its own ephemeral loopback peer. The shipping
  app's disabled preview/test transport policy remains unchanged.
- UI acceptance enters credentials, edits native switches, saves/reopens the form,
  corrects an authentication failure and retries, then switches Off/back while checking
  retained options. Initial test-driver issues were diagnosed from UI hierarchies:
  the native Passwords prompt interrupted input; a switch row contains a separate
  switch control; and the form preserves scroll position on reopening. Drivers now
  decline password saving, operate the actual switch and reveal offscreen buttons.
- Async XCTest teardown removes the exact fixture credentials, defaults and store;
  startup also removes UUID-validated stale fixtures from this QA app's own sandbox
  after an interrupted runner. No production credentials or user task store is read.
- The full setup/recovery assertions reached completion on iOS 27, but the following
  native contrast audit failed (`/tmp/momentum-sync-setup27-scroll.xcresult`). This is
  not a passing suite. A focused saved-connection audit is collecting the exact finding
  before any production styling change. Final results and remaining scope follow.
- Final iOS 27 functional setup acceptance passed in 73.746 seconds, including a
  custom folder, actual encrypted/compressed payload prefix, Off/back retention and
  a cold process relaunch. German AX5/dark saved-status audit also passed (33.373s).
  `/tmp/momentum-sync-setup27-final.xcresult` is nevertheless a failed suite: the
  normal-size saved-status text-clipping audit remains open as B-038. Vertical sizing,
  shared-label and typography experiments did not resolve it and were reverted.
- iOS 26.5 reproduced an additional anonymous contrast finding at normal size; its
  German AX5/dark saved-status audit passed. The original functional run failed in
  the driver: full-screen swipes skipped fields with the software keyboard open.
  The driver now scrolls in bounded steps above the keyboard and explicitly sets
  English/default text for normal runs. A second interruption was captured before
  cleanup: the native Save Password sheet appeared after the one-second probe.
  The test now waits up to five seconds and declines saving these disposable details.
- Screenshot inspection found B-039: after hiding scroll-edge effects, scrolled form
  text overlapped the navigation title. A matching opaque grouped navigation surface
  fixes the Sync screen when applied to the pushed content itself. Applying toolbar
  preferences outside NavigationStack had no effect and was reverted. The before/after
  images under `/tmp/momentum-sync-setup27-final-renders` and
  `/tmp/momentum-sync-nav-inner27-renders` were inspected. Both light/dark scrolled
  pixel checks passed on iOS 27 (`/tmp/momentum-sync-nav-pixels27.xcresult`, 34.880s).
  Other navigation screens still need their own scrolled-state assessment; empty-tab
  B-036 evidence does not cover that behavior. Native control styling stays intact.
- The ordinary view lane passed 25 tests in 2.250 seconds after extracting SettingsLabel
  (`views-1789663112368124000.xcresult`), including exact orange and the normal-white /
  Increase-Contrast-calculated foreground policy. The final canvas change also passed all 25 tests in 2.176 seconds
  (`views-1789663534907551000.xcresult`). Nine runner regressions and local doc-link /
  whitespace checks passed. No new package dependency, commits, pushes or releases.
- Both scrolled-navigation pixel checks also passed on iOS 26.5 (14.616s dark,
  14.107s light; `/tmp/momentum-sync-setup26-password.xcresult`). That bundle still
  failed the functional case: XCTest considered a field behind the navigation bar
  hittable. The driver now requires its center inside the visible form viewport before
  tapping. Reopening now waits for the navigation link to be hittable and confirms arrival
  before searching the form. Sync Now is revealed before querying it. Later iOS 27
  snapshots showed the earlier tap had left the app at the root while a system sheet
  finished dismissing; offscreen-cell recycling alone did not explain that failure. Final setup reruns follow below.
- Final iOS 26.5 functional setup/recovery/cold-relaunch acceptance passed in 102.008
  seconds (`/tmp/momentum-sync-setup26-viewport.xcresult`). This is a separate slower
  UI lane; the 25 native component tests remain around two seconds of test execution.
- Final iOS 27 functional setup/recovery/cold-relaunch acceptance passed in 105.352
  seconds (`/tmp/momentum-sync-setup27-prompt.xcresult`). The last driver correction
  waits for Not Now to become hittable, verifies dismissal, and waits for the root
  navigation link to become hittable before opening the form. Both platforms now
  have passing scoped functional setup and light/dark scrolled-navigation evidence.
- Corrected the stale black-ink wording in `ios/README.md`: default-orange filled
  actions use white text/symbols, with calculated ink only under Increase Contrast.
  The top-level README and F-019 already record this latest decision. No accent
  policy changes were made during the sync investigation.
- Fixtures were removed by native teardown and no QA simulator remained booted at
  handoff. Final whitespace/doc-link checks passed. Work remains local on the dirty
  iOS branch. Full sync/accessibility acceptance is not complete: B-038 findings,
  other scrolled navigation screens, hosted Nextcloud/TLS, LibreSync UI and physical
  VoiceOver/background/energy checks remain open. Next: resolve the scoped native
  audit findings and assess navigation readability before advancing LibreSync setup.

### 2026-09-17 — isolate native status semantics and scrolled navigation (B-038/B-039)

- **Previous goal turn: progress.** Native Nextcloud setup passed on both target OS
  versions; scoped Sync navigation pixels and fast native regressions passed. Continued
  work uses the same dirty `task/ios-app` checkout based on `7ec82e9`, local changes only.
- A four-row native Form reproduced B-038 without sync, scrolling or network state:
  ordinary Label and SettingsLabel triggered textClipped; plain Text and an HStack
  with a decorative symbol plus wrapping Text did not. This contradicts the earlier
  theory that adding vertical size to Label would fix it. Evidence:
  `/tmp/momentum-label-probe27.xcresult`, two identified findings on the Label rows.
- The explicit status stack still failed the complete-form EN/default audit; German
  AX5/dark passed (`/tmp/momentum-saved-status27.xcresult`). Baseline alignment and a
  conditional Section/disabled parent in reduced examples did not reproduce that
  clipping. A bottom-row example instead identified contrast on a partially occluded
  row behind navigation (`/tmp/momentum-label-bottom-probe27.xcresult`); the conditional
  example identified disabled Save contrast (`/tmp/momentum-label-context-probe27.xcresult`).
  These narrow the investigation without establishing the full-form cause. Reverted
  the speculative production stack and removed temporary probe screens/tests. B-038
  remains open, with the real form audit retained and no findings waived.
- B-039 reproduced in the actual app on Today and Accent Color on iOS 26.5:
  `/tmp/momentum-navigation26-red.xcresult`, eight pixel assertions failed and retained
  screenshots visibly showed content through navigation. Applied the existing shared
  opaque canvas modifier to task/list navigation and Settings, Appearance, Accent Color,
  Text & Feedback, Task Lists, Notifications, Backups and About content. No business
  logic or accent policy changed. Cross-version native verification follows.
- The initial iOS 26.5 four-test background/navigation run passed in 117.674 seconds,
  but screenshot review caught missing large titles under forced-visible navigation
  backgrounds. Changed visibility to automatic while retaining the opaque matching
  color when scrolled. Added actual title-ink pixel assertions, since accessibility
  existence alone missed this regression. Final cross-version results follow.
- Default-orange policy remains exact #FF6600 with white normal text/symbols and
  calculated Increase Contrast ink. Nine native rendering tests passed on iOS 26.5
  in 0.461 seconds (`/tmp/momentum-accent-final26.xcresult`), including both appearances
  and both contrast traits plus actual rendered Add/commit button ink.
- Final iOS 27 BackgroundTests passed: four tests, 118.082 seconds,
  `/tmp/momentum-navigation27-fixed.xcresult`. This covers all four empty-tab canvases
  and visible title ink, plus eight scrolled task/Settings destinations in both
  appearances. Inspected retained Today screenshots at rest and scrolled; the title
  remains visible and the navigation area matches the body canvas. Results apply to
  the dirty local worktree; full accessibility and physical-device acceptance remain
  separate.
- The same nine native rendering tests passed on iOS 27 in 0.524 seconds
  (`/tmp/momentum-accent-final27.xcresult`). This verifies native dynamic trait
  resolution keeps orange unchanged and selects white normally/calculated black
  under Increase Contrast, together with rendered button-symbol checks.
- The production Sync form's light/dark scrolled-navigation tests also pass with
  automatic background visibility on iOS 27 (two tests, 38.881 seconds,
  `/tmp/momentum-sync-navigation-final27.xcresult`). This verifies navigation pixels,
  not resolution of the separate B-038 audit findings.
- Final iOS 26.5 BackgroundTests passed: four tests, 117.564 seconds,
  `/tmp/momentum-navigation26-titles.xcresult`. The added title-ink checks pass in
  light/dark mode along with the continuous canvas and eight scrolled destinations.
  Inspected the retained light Today screenshot: expanded title is restored and the
  background remains uniform. The initial forced-visible experiment is superseded.
- Final iOS 26.5 Sync navigation checks passed in both appearances
  (`/tmp/momentum-sync-navigation-final26.xcresult`). All 30 focused checks passed
  across the two OS versions: 18 native component checks and 12 app/Sync navigation
  checks. Documentation links and whitespace checks passed. Temporary diagnostic
  probe UI is removed; isolated Sync fixtures are cleaned by test teardown.
- Remaining parity work is unchanged: B-038 native audit findings, spoken VoiceOver,
  sheets/large-text navigation coverage, hosted Nextcloud/TLS, LibreSync UI and
  physical-device lifecycle/energy acceptance. No commit, push or phone installation
  was performed for this change.


### 2026-09-17 — LibreSync mobile lifecycle and credential boundary (F-026/B-040)

- **Previous goal turn: progress.** Color policy and continuous navigation backgrounds
  have passing scoped iOS 26.5/27 evidence. Rechecked the dirty `task/ios-app` worktree:
  the mobile provider selector still lacks LibreSync, so parity is not complete.
- Source review found raw `mdns-sd` multicast in the existing LibreSync dependency.
  Apple TN3179 requires the multicast entitlement for raw multicast on iOS; native
  Bonjour with the declared service is the intended platform integration to assess.
  Do not mistake simulator success for physical discovery/permission acceptance.
- B-040 fixes a reproduced shared Apple credential-read hazard before mobile startup.
  Eight focused tests pass after a failing regression; live personal credentials are
  never used. No saved-key format, account name, core rule or provider default changed.
- Added a serial mobile runtime lifecycle, gated by foreground, provider selection,
  restore suspension and isolated-mode permission. Seven deterministic lifecycle tests
  pass after the missing-start regression failed. Cases cover startup racing background,
  resume racing stop, retry without spinning, stale callbacks, restore and preview/test
  isolation. App wiring and native Bonjour discovery remain outstanding.

### 2026-09-17 — nearby receive delivery and idle persistence (F-026/B-041/B-042)

- **Previous goal turn: no progress.** It confirmed the already implemented orange
  contrast policy. Revalidated the actual worktree and resumed the incomplete
  LibreSync adapter acceptance; no goal scope was reduced.
- The earlier inbound regression terminated successfully (one test, 0.14 seconds).
  The unrelated native Keychain test run had completed its four tests but stalled
  collecting diagnostics; stopped only that identified test/diagnostic process.
  Its malformed-data fixture was corrected from valid base64 text to invalid UTF-8.
- B-041 fixes listener event-sink ordering and immediate startup event delivery.
  B-042 fixes the reproduced infinite state-save completion loop. Both had failing
  behavioral regressions before implementation. Shared nearby tests now pass: 15
  tests, 0.88 seconds, `/tmp/momentum-nearby-core-green.log`.
- Broader Rust consumers, regenerated Apple libraries, two-way mobile exchange and
  corrected native Keychain fixtures are the next verification steps. LibreSync is
  not yet exposed in mobile Settings; native Bonjour and provider lifecycle wiring
  remain required, along with physical-device and accessibility acceptance.

- Rebuilt all Apple target libraries with the shared generator (20.119 seconds).
  Both Rust configurations pass: 253 tests each, no failures, one intentional manual
  latency benchmark ignored. Logs: `/tmp/momentum-nearby-workspace-default.log` and
  `/tmp/momentum-nearby-workspace-all.log`. Linux GTK runtime remains untested on Mac.
- The previously failing real mobile adapter exchange now passes in 4.623 seconds
  (`/tmp/momentum-nearby-mobile-fixed.log`). The ordinary fast mobile suite passes
  111 tests in 2.924 seconds; the Mac suite including real peer exchange passes
  136 tests in 20.961 seconds (`/tmp/momentum-nearby-kit-fixed.log`).
- Corrected native Keychain fixtures pass on both versions: four boundary tests on
  iOS 27 in 0.569 seconds (`views-1789666829715957000.xcresult`) and iOS 26.5 in
  0.103 seconds (`views-1789666879755330000.xcresult`), under
  `ios/DerivedData/TestReports/`. The earlier malformed-ASCII fixture failure is
  superseded; no production behavior was changed to satisfy that invalid fixture.
- Added native NearbyTransportTests using unique disposable Keychain services and
  real iOS sockets. Initial two-way exchange, callbacks, stop, restart and unlink
  pass on both versions. Review strengthened restart acceptance to check the same
  certificate and another trusted exchange after restart; final results follow.

### 2026-09-17 — user narrows current mobile sync delivery to Nextcloud

- User explicitly requested: “skip libresync for now, just implement nextcloud sync”.
  Stop further LibreSync implementation/verification and leave it unexposed. Its
  incomplete native discovery, UI and physical-device acceptance are deferred by the
  user, not complete or inapplicable. Existing local work is preserved.
- Before the request, the strengthened native iOS 27 nearby test passed (7.597
  seconds, `transport-1789667014201715000.xcresult`); iOS 26.5 passed the earlier
  narrower version. The strengthened iOS 26.5 rerun is now deferred. Thread Performance
  Checker reported a startup priority inversion between the Swift actor and Rust
  listener worker; no executor change was applied. Track this before resuming LibreSync.
- Current app provider choices are already Off and Nextcloud. Active work returns to
  Nextcloud setup and recovery, B-038 accessibility, and remaining integration checks.
  The next concrete check is the current production-source Sync form's native audit.

- Nextcloud baseline audit reproduced B-038 on current iOS 27: contrast plus the
  saved-row clipping finding (`/tmp/momentum-nextcloud-audit-baseline27.xcresult`).
  Replacing Label with plain wrapping Text in the same row did not help
  (`/tmp/momentum-nextcloud-status-text27.xcresult`).
- Reworked the saved state: a wrapping confirmation in the Options footer, an
  actionable Save button only when the draft changes, and accessibility focus after
  successful save. The isolated normal-size audit now reports only one anonymous
  clipping issue (`/tmp/momentum-nextcloud-status-footer27.xcresult`); contrast is
  clear in that run. Retained screenshots show the full confirmation. B-038 remains
  open; no findings were waived. The audit helper now returns false for findings so
  Xcode retains native diagnostic attachments rather than only a custom assertion.
- Fresh real Nextcloud iOS 26.5 transport checks pass: four tests, 2.613 seconds,
  `transport-1789667438525553000.xcresult` in `ios/DerivedData/TestReports`.
  Full production-source setup/recovery and cross-version UI verification are running.
- A local real Nextcloud server is not available: Docker CLI exists but its default
  local socket has no running daemon. No daemon/service was started and no real
  account credentials were requested or changed. Hosted/TLS verification remains open.

- Revised production-form iOS 27 checks: setup/save/reopen/authentication correction,
  Off/Nextcloud retention and cold relaunch pass (104.878 seconds); light/dark scrolled
  navigation and German AX5 dark audit also pass. The normal-size audit still fails
  with one anonymous text-clipping finding. Bundle:
  `/tmp/momentum-nextcloud-focused27.xcresult` (four of five tests pass).
- iOS 26.5 normal-size audit identifies a `Connection` section header at y=64.7–105,
  entirely behind the navigation surface, plus anonymous contrast/clipping findings.
  This is evidence of auditing occluded content, not proof all findings are false.
  German AX5 dark and both navigation checks pass; interactive setup is still running.

- Final iOS 26.5 functional setup/recovery flow passes (108.508 seconds), as do light/
  dark navigation and German AX5 dark checks. Its normal-size audit remains red on
  the findings above. `/tmp/momentum-nextcloud-focused26.xcresult`: four of five pass.
- Fresh Nextcloud iOS 27 real transport checks also pass: four tests, 2.195 seconds,
  `transport-1789667690367789000.xcresult` under `ios/DerivedData/TestReports`.
  Both versions verify actual Rust HTTP exchanges, encryption/compression, offline
  convergence, ETag retry, failed credentials/correction and cancellation without
  losing local edits. These use isolated loopback WebDAV, not a hosted Nextcloud server.
- The revised audit helper preserves an actual Xcode Text clipped failure and native
  screenshot (`/tmp/momentum-nextcloud-native-audit27.xcresult`). Inspection shows the
  saved footer at the bottom edge after the audit's font/layout change; the returned
  issue has no element identity, so its exact cause is still unproven. Do not apply
  another color/layout workaround or waive the finding from this evidence alone.
- All changes remain local. LibreSync stays explicitly deferred; next actions are
  resolving B-038 with the retained native diagnostics and completing hosted/TLS,
  physical-device and spoken accessibility acceptance for Nextcloud.

- Production Momentum simulator app build succeeds with the final Nextcloud UI
  (`/tmp/momentum-nextcloud-app-build.log`, Xcode 27, generic iOS Simulator; both
  arm64/x86_64 compilation). No physical phone installation was performed. The app
  build regenerates the shared XCFramework; the test runner may require `prepare`
  to refresh its artifact stamp before the next fast/native lane.
- Reviewed final source, native screenshots and diagnostics. Documentation links and
  `git diff --check` pass. Normal-size audit failures are retained as B-038; no claim
  of full accessibility, hosted-server or overall iOS parity acceptance is made.


### 2026-09-17 — Nextcloud scope and typography isolation (F-025/B-038)

- **Previous goal turn: progress.** Nextcloud production-source setup/recovery and
  real loopback HTTP acceptance passed on both target OS versions; the normal-size
  native accessibility finding remains open. LibreSync is explicitly deferred.
- Tested the hypothesis that manually scaled root fonts cause B-038. Native semantic
  body/caption defaults still fail the saved-screen audit on iOS 27 (22.126 seconds,
  `/tmp/momentum-nextcloud-semantic-font27b.xcresult`), identifying the `Options`
  header at y=555 with height 40.3. The first experimental build failed because an
  explicit return was needed outside the ViewBuilder; the corrected build ran the
  actual audit. The experiment was reverted.
- Removing the QA host's app-font override also leaves the `Options` finding
  (`/tmp/momentum-nextcloud-native-font27.xcresult`, terminal TEST FAILED). Restored
  the host's production typography. No speculative font changes or waived findings
  remain. The font override is not the sole cause; the audit's exact cause is still
  unconfirmed. The original production source remains the last built app version.
- Added iOS Nextcloud setup, saved-versus-synced semantics, manual/automatic exchange,
  offline behavior and recovery instructions. Corrected the remaining README wording
  that described iOS LibreSync pairing as in progress. Split the parity checklist's
  verified functional controls from outstanding accessibility/hosted acceptance.
- Local dirty `task/ios-app` only; no phone installation or external service change.
  Next work: investigate the identified native Form header independently, complete
  remaining native Nextcloud status/provider-transition checks, and retain hosted/TLS,
  physical-device and spoken accessibility as explicit outstanding acceptance.


### 2026-09-17 — persistent Nextcloud task-list status (F-028/B-043)

- **Previous goal turn: progress.** Two isolated typography experiments showed that
  the app's font override does not solely explain B-038. Both were reverted; updated
  Nextcloud guidance and split functional acceptance from outstanding native audits.
- Current source confirms F-028's task-list gap: only failures expose the old status
  link. Extracted that existing entry, reproduced the missing healthy state with a
  native test, then extended it to provider/progress/last success/pending changes.
  The entry opens the existing Sync settings. Sync Off hides it; timestamps do not
  run a timer. At standard text sizes it sits above either list state; at accessibility
  sizes it scrolls as the first list row so it cannot consume the entire task viewport.
- Red: `/tmp/momentum-status-link-red27.xcresult`, missing status entry. Green:
  `/tmp/momentum-status-link-green27.xcresult`, 22.134 seconds, real loopback exchange,
  return from details, updated last success and removal after Off. The separate QA
  host uses the production component; this does not yet prove full production-list
  interaction or spoken VoiceOver.
- Added deterministic held-HTTP and authentication-failure fixture controls, plus
  native progress/retry checks and compact English/German AX5 rendering in light/dark.
  Cross-version results follow below. Changes are local to dirty `task/ios-app`;
  LibreSync remains deferred, and no shared Rust/task behavior changed.

- Extended iOS 27 status flows pass (two tests, 49.701 seconds,
  `/tmp/momentum-status-flows27.xcresult`): a held real HTTP request exposes progress,
  release publishes success, rejection persists a recovery link, and retry clears it.
- The first iOS 26.5 AX5 render revealed narrow metadata columns and truncated German
  text; the initial render suite failed. Accessibility sizes now stack metadata at
  full width and omit decorative side symbols. The row scrolls with production tasks
  at those sizes. Revised iOS 27 six-test component/lifecycle suite passes in 0.673
  seconds (`/tmp/momentum-status-render27.xcresult`); exported English/dark and German
  AX5/light images were inspected and show the full content. Final iOS 26.5 checks
  and a leading-alignment polish rerun follow.

- iOS 26.5 native status flows also pass: two tests, 46.827 seconds,
  `/tmp/momentum-status-flows26.xcresult`. Both target runtimes now verify the shared
  component's idle/in-flight/success/failure/retry/Off navigation against real Rust
  HTTP exchanges. This remains isolated component-host evidence, not full production
  task-list or physical-device acceptance.

- Final component/integration checks pass on iOS 26.5 (six tests, 0.637 seconds,
  `/tmp/momentum-status-render26-final.xcresult`) and iOS 27 (six tests, 0.641 seconds,
  `/tmp/momentum-status-render27-final.xcresult`). Final light/dark German AX5 images
  from iOS 26.5 were inspected: labels, timestamp and pending count are complete.
  The status row is excluded from task selection. Both production task-screen branches
  compile in the native view-test target; full-screen scrolling/touch/VoiceOver with
  a configured production model remains an explicit next acceptance check.
- Documentation links, changed Swift whitespace and `git diff --check` pass. No
  changes to Rust, app dependencies, localization keys, accent policy or real accounts.
  No physical install this turn. F-028/B-043 remain scoped implementation plus native
  component evidence; B-038 and broader iOS parity are not marked complete.


### 2026-09-17 — full task-screen Nextcloud acceptance (F-028/B-039/B-043)

- **Previous goal turn: progress.** Added the persistent status component and
  cross-version HTTP/UI checks; AX5 renders caught and fixed narrow metadata columns.
  Full production-list interaction was explicitly left open.
- Extended the separate QA app to compile the production RootView/tabs, TaskScreen,
  quick-add sheet and model. A SwiftUI environment dependency supplies the isolated
  Nextcloud state; the production entry supplies its model's own state. The QA model
  still uses disposable storage and disables its production credentials/transport;
  only the fixture's exact loopback URL is admitted by the separate sync factory.
- Initial iOS 27 full-screen checks pass (two tests, 45.082 seconds,
  `/tmp/momentum-status-full27b.xcresult`): empty-to-populated Today through quick add,
  real exchange/details return, and largest-text scrolling into task editing and
  sync details. This is stronger interaction evidence than the previous component host.
- Screenshot inspection caught a gap in those functional assertions: the standard-size
  top status inset leaves Today title's region blank, while the scrolling AX5 row
  preserves it. Added a title-pixel regression before changing placement. Upcoming/
  Search coverage was also added; final cross-version results follow.
- Production simulator app build passed before the placement fix
  (`/tmp/momentum-status-production-build.log`). No app installation or real account
  changes were performed; LibreSync stays deferred.

- The new pixel assertion reproduces the title regression: zero ink pixels in the
  Today title bounds (`/tmp/momentum-status-title-red27.xcresult`). Moved status into
  the native task list at every text size and removed the extra custom disclosure
  chevron, relying on List/NavigationLink's native accessory. No toolbar workaround
  was added. Cross-version title/tab/search/large-text checks are running.

- Final full-screen tests pass on both runtimes: two tests each, iOS 27 54.145s
  (`/tmp/momentum-status-full27-final.xcresult`) and iOS 26.5 51.542s
  (`/tmp/momentum-status-full26-final.xcresult`). Coverage includes an empty Today,
  quick-add to a populated list, real sync/details return, painted Today title,
  Upcoming, keyboard-open Search results, and AX5 dark scrolling into task editing
  and Sync Now. Final iOS 27 Today and iOS 26.5 Search screenshots were inspected:
  the large title and status are visible with the native list disclosure, and the
  search keyboard does not block the status link.
- Final production simulator app builds successfully with this placement and
  environment wiring (`/tmp/momentum-status-production-final-build.log`). Native
  isolation/render/store-recovery regression checks are running after the shared
  framework rebuild. The builder invalidates the fast runner's preparation stamp;
  run `python3 ios/scripts/test.py prepare` before a future runner-based lane.

- iOS 27 native isolation/adaptive-render/store-recovery suite passes: eight tests,
  0.845 seconds (`/tmp/momentum-status-boundary27-final.xcresult`). F-028 is now Verified
  for the explicitly recorded Nextcloud visual/native-interaction scope, with the
  corresponding checklist case checked. This does not change F-020's spoken
  accessibility or F-025's hosted/TLS/physical acceptance status, and does not include
  deferred LibreSync. Full iOS parity remains incomplete.

- Matching iOS 26.5 native regression suite also passes: eight tests, 0.797 seconds,
  `/tmp/momentum-status-boundary26-final.xcresult`, using the same built test product.
  Documentation links, changed Swift whitespace and `git diff --check` pass. All
  processes are terminal; no simulator or phone installation of the shipping app
  was performed. Next independent parity work includes remaining keyboard/OS
  integration checks; B-038, spoken accessibility, hosted/TLS and physical-device
  acceptance remain explicitly open. The production build also reports an existing
  iOS 26 Text-concatenation deprecation in task subtitles; it is not a build failure.

### 2026-09-17 — F-023 keyboard foundation, B-044 deferred task routing

- Scope: dirty `task/ios-app` worktree based on `7ec82e9`, local changes only. Native
  scene commands reuse MomentumKit's bindings for capture, tab navigation, search,
  Nextcloud sync and help. Settings exposes the Command/Control/Option preference
  with English/German help. This is an **In progress** implementation, not verified
  keyboard parity: native navigation/Search dispatch remains unresolved, and task
  selection/action shortcuts are still outstanding.
- B-044: task-opening requests now remain queued while Keyboard Help is visible.
  RootView retries the existing route on sheet dismissal. The native model test
  first failed (`/tmp/momentum-keyboard-help-red26.xcresult`), then passed after the
  gate change. Eleven automation, Nextcloud isolation/rendering and store-recovery
  checks pass on both versions: iOS 27 1.055s
  (`/tmp/momentum-keyboard-boundary27-final.xcresult`) and iOS 26.5 1.040s
  (`/tmp/momentum-keyboard-boundary26-final.xcresult`).
- Final iOS 27 native acceptance has **four passes and two failures**
  (`/tmp/momentum-keyboard-and-sync-final27.xcresult`): both full Nextcloud task-screen
  flows pass (31.609s and 22.169s), Help dismissal opens the queued task (15.983s),
  and Command-N/Command-Return captures exactly one task (17.415s). Navigation fails
  at Command-2; Search fails at Command-F. Consequently modifier/help/sync shortcuts
  later in the navigation scenario are not verified. These failures remain in the
  native regression suite and are not waived or excluded from parity acceptance.
- Diagnostic limits: XCTest's Return constant/carriage-return event did not reach
  UIKit in the recorded SDK 27 trace; the line-feed representation delivered HID
  key 40 and exercised the existing save shortcut. No TextField submit override is
  retained. Minimal direct command controls can switch tabs, while the full command
  implementation still fails native dispatch. Menu placement, enabled-state and
  observation experiments did not establish a fix. No SDK-defect claim is made.
  Temporary event swizzling, logging, ungated controls and probe tests were removed.
- The QA scene owns its isolated model from initialization and admits only its exact
  loopback sync endpoint. A QA-only queued-route fixture exercises the actual help
  sheet dismissal and editor presentation; production startup accepts none of these
  fixture flags. The shipping simulator app builds successfully
  (`/tmp/momentum-keyboard-production-final-build.log`); all 307 active German catalog
  entries validate. The core rebuild invalidates the fast runner's preparation stamp,
  so run `python3 ios/scripts/test.py prepare` before its next invocation.
- Nextcloud remains the only active mobile provider (alongside Off); LibreSync is
  still deferred. No physical or shipping-app installation, real credentials,
  hosted/TLS validation, commits or publishing occurred. F-023, B-038, spoken
  accessibility and remaining OS/device acceptance keep the overall parity goal open.
- Final iOS 26.5 acceptance has the same **four passes and two failures**
  (`/tmp/momentum-keyboard-and-sync-final26.xcresult`): full task-screen sync flows
  pass in 29.258s/19.539s, queued Help dismissal in 14.130s and capture/save in
  14.247s. Navigation and Search remain on Today after their shortcuts. The iOS 27
  failure screenshots/hierarchies were inspected and confirm the same state, not
  merely an ambiguous test selector. B-044's queued-sheet routing scope is verified
  on both versions; F-023 remains In progress. All build/test processes are terminal.
- Next concrete work: isolate why the complete scene-command dispatch fails while
  direct native control commands work; preserve the existing failing native tests.
  Then implement/test task-specific selection/actions. Do not treat the passing
  focused suite or app build as a full native acceptance pass.


### 2026-09-17 — F-023/B-045 native keyboard command placement

- Scope: dirty `task/ios-app` based on `7ec82e9`, local changes only. iOS remains
  Off/Nextcloud; LibreSync stays deferred. No new dependencies or core changes.
- A shipping-entry regression reproduced the navigation failure using only the
  app's isolated UI-test store (`/tmp/momentum-keyboard-shipping-probe27.xcresult`).
  Key-event tracing then confirmed repeated Command-2/F events reached UIKit while
  their full-scene handlers were never called; enabled state and modifiers were
  correct. Reduced scenes narrowed the fault to command placement.
- B-045 moves Settings into the standard `.appSettings` replacement group and Search
  into Navigate. Shared bindings, availability gates, original labels and ForEach
  remain. The native navigation sequence additionally checks the Search tab alias.
  The instrumented candidate passed navigation, modifier changes, fixed Settings,
  Help and a real loopback Nextcloud sync in 25.863s
  (`/tmp/momentum-keyboard-settings-group27.xcresult`). Clean verification follows;
  diagnostic passes are not the final acceptance result.
- All diagnostic swizzling, logging, temporary UI and probe methods were removed.
  The shipping-entry regression is retained. German catalog validation passes
  (307/307); no labels or translations changed. Full task-specific keyboard parity,
  B-038, hosted Nextcloud/TLS, spoken accessibility and OS/device acceptance remain
  open independently of this scoped fix.

- Clean iOS 27 acceptance has five passes and one failure
  (`/tmp/momentum-keyboard-final27.xcresult`): full task-screen sync 31.534s, AX5 dark
  task-screen sync 20.729s, queued Help routing 15.676s, navigation/modifier/Settings/
  Nextcloud 26.789s, and capture/save 16.284s. The separate cold-launch Command-F
  Search test still fails. No retry, warm-up key, sleep or availability bypass was
  added to make it pass. B-045 remains In progress for that remaining scope.
- Eager QA scene-command registration also fails the cold-launch Search test
  (`/tmp/momentum-keyboard-eager-scene27.xcresult`, 17.382s). It was reverted. A second
  shipping-entry regression now checks Command-F as the first shortcut after its
  isolated empty store finishes loading; this distinguishes startup from navigation
  followed by Search. Cross-version and shipping-entry results follow below.

- Matching clean iOS 26.5 QA acceptance passes **all six** tests
  (`/tmp/momentum-keyboard-final26.xcresult`): task-screen sync 29.642s, AX5 dark sync
  19.714s, queued Help routing 13.987s, navigation/modifier/Settings/Nextcloud 25.158s,
  capture/save 13.489s and cold-launch Search 12.709s. The remaining recorded
  cold-launch Search failure is on iOS 27; do not generalize it to iOS 26.5.
- The shipping simulator app and both keyboard regressions build successfully
  (`/tmp/momentum-keyboard-shipping-final-build.log`). Its core rebuild again
  invalidates the fast runner's preparation stamp. Shipping-entry runtime results
  follow below; this build alone is not runtime acceptance.

- Shipping-entry iOS 27 acceptance fails both Search scenarios
  (`/tmp/momentum-keyboard-shipping-final27.xcresult`): navigation followed by Search
  13.296s (Command-2 selection passes, then Search field is absent) and cold-launch
  Search 11.544s. This broadens the remaining Search finding beyond the first
  shortcut after launch; the QA warmed sequence is not proof of shipping Search.
  Both failing regressions remain enabled. This is not yet attributed to XCTest,
  input delivery or a framework defect. No physical install or live server was used.

- The same freshly built shipping test product passes both scenarios on iOS 26.5
  (`/tmp/momentum-keyboard-shipping-final26.xcresult`): navigation followed by Search
  9.751s and cold-launch Search 7.527s. Across this handoff's two lanes, iOS 26.5 has
  eight passes; iOS 27 has five passes and three Search failures. B-045/F-023 remain
  In progress. The native app build, German catalog, changed Swift whitespace,
  documentation links and `git diff --check` pass.
- All build/test processes are terminal. Both shipping simulator runs used only
  `--uitesting --reset-test-store`; no personal tasks/credentials or physical phone
  were used. All changes remain local and uncommitted. Next concrete work is to
  isolate iOS 27 Search command resolution using the retained shipping regressions,
  including native Find-command precedence as an unproven hypothesis. Do not repeat
  the disproved modifier, availability, identity, title or eager-QA-registration
  changes, and do not waive the failures with key retries or warm-up events.

### 2026-09-17 — F-023/B-045 physical iOS 27 keyboard evidence

- Scope: unchanged production keyboard source in dirty `task/ios-app`, base
  `7ec82e9`; local changes only, Off/Nextcloud, LibreSync deferred. This follow-up
  changes evidence and documentation; no experimental command implementation remains.
- The iOS 27 simulator failure screenshot and hierarchy show Today after Command-F,
  so the failure is not just an unfocused or hidden Search field. QA-only native Find
  configuration, held-modifier delivery, distinct Search labels and a before-editing
  insertion point all failed to resolve it. A temporary UIKit hosting responder
  became first responder and advertised a priority Command-F, but its action was not
  queried or executed. All probes/logging were removed; no UIKit adapter was shipped.
- A second dedicated iOS 27 simulator ran the unchanged shipping test product:
  navigation then Search passed in 10.832s, cold Search failed in 11.990s
  (`/tmp/momentum-search-second-device27.xcresult`). This does not establish simulator
  corruption or a framework defect. Direct host UI inspection timed out and provided
  no manual keyboard evidence. Both shipping regressions remain enabled.
- With the user's phone unlocked on request, the separately signed QA app ran on a
  physical iPhone 17 Pro Max, iOS 27.0 (24A437). Its own bundle, UUID data/preferences,
  disposable Keychain records and loopback WebDAV fixture isolate it from the normal
  app and personal data. Tests clear their fixtures at teardown; no personal settings
  or normal app data were reset.
- All four device keyboard scenarios passed without retries or warm-up keys:
  cold Search/query/result 13.662s (`/tmp/momentum-search-physical27.xcresult`);
  queued task after Help dismissal 13.152s; tab navigation, modifier change, fixed
  Command-Comma and a real Nextcloud protocol exchange 24.408s; new-task capture/save
  13.100s (last three: `/tmp/momentum-keyboard-physical27-remaining.xcresult`). Both
  Xcode processes exited zero. The exported device screenshot was inspected and
  shows Today with the seeded task, a successful-sync timestamp, a continuous
  background and white Add task text on orange.
- These are automated device events using production views in the QA entry point.
  They do not verify a manually operated external keyboard, the shipping device entry
  point, hosted Nextcloud/TLS or background sync. The iOS 27 simulator Search failure
  remains open; B-045/F-023 stay In progress. No SDK defect is asserted from the
  device/simulator difference. Task-specific selection/action shortcuts are still
  missing and are the next independent implementation step while preserving these
  Search regressions. Full parity, B-038, spoken accessibility and remaining OS
  integration/lifecycle acceptance are not complete.
- FEATURES, BUGS, the parity checklist and keyboard testing guide now distinguish
  device passes from simulator failures. All native sessions are terminal. Changes
  remain local and uncommitted; no dependency or shared-core change in this follow-up.

### 2026-09-17 — F-023 task selection commands and B-046 input acceptance

- Scope: dirty `task/ios-app`, base `7ec82e9`, local iOS presentation changes only.
  Off/Nextcloud remains the mobile scope; LibreSync is deferred. The preceding goal
  turn made progress through four physical-device keyboard passes. This turn adds
  task keyboard behavior rather than treating that global-command subset as parity.
- The new native regression first failed at Command-A before implementation
  (`/tmp/momentum-task-keyboard-red26.xcresult`). The visible task list now publishes
  its eligible task IDs, selection and available actions through an equatable focused
  scene value. Equality includes the action inputs, avoiding the render loop observed
  with a fresh closure value on every update. Snapshot refresh removes ineligible
  selections; archived tasks remain excluded. Task operations reuse the existing
  Rust-backed model methods and desktop shortcut definitions.
- Select All uses a small list-scoped UIKit responder implementing the standard
  `selectAll(_:)` action; the native Edit menu remains intact. An earlier priority
  key-command prototype was simplified to this standard action. It yields when the list disappears, Search has text focus, or an editor,
  alert or other task-blocking sheet opens. Deselect, complete/reopen, Undo and Delete
  use stable SwiftUI scene commands and state-driven enablement. Undo replaces its
  native group: inserting another Command-Z alongside the system entry produced a
  confirmed UIKit duplicate-key exception during development. Dynamic task-menu
  insertion also failed dispatch; it is not retained. Help lists the task bindings
  using the same adaptive row layout as global shortcuts; German Deselect All reuses
  the macOS translation (308/308 catalog entries validate).
- The native Search text check covers Select All, replacement typing and text Undo,
  then confirms the task survived. The modifier check covers fixed Command-A,
  Control task actions, an empty foreground tab leaving another tab's selection
  untouched, and cancelling a text-edited task without a background completion.
  These pass in the focused iOS 26.5 run; final cross-runtime results follow below.
- Task Delete remains unresolved (B-046). QA-only tracing at UIApplication's public
  event boundary saw Command modifier events but no Delete press in the failing
  named-key run. Responder-level observations alone had been insufficient to claim
  that boundary. ASCII backspace/DEL probes and a priority Delete adapter did not
  resolve the failure. All tracing, swizzling and the unsuccessful Delete adapter
  were removed; the test again uses XCTest's standard named Delete key. Selection
  and deletion now have separate tests so the latter cannot conceal other outcomes.
- `/tmp/momentum-task-keyboard-responder26.xcresult` records the first passing
  Search text-editing (19.861s) and modifier/tab/editor isolation (33.838s) scenarios,
  while its combined selection/delete scenario fails at Delete. An editor frame
  warning appears during presentation; the same warning is present in the earlier
  physical Help-routing log, before this implementation. Do not claim that warning
  or complete editor layout/accessibility acceptance is resolved by these assertions.
- No native key retries, warm-up events, sleeps, availability bypass or user-data
  fixture was introduced. Remaining task shortcuts include open, duplicate, copy,
  planning, project moves, recurrence, reorder and new project. Bulk/family selection,
  manual external keyboards, physical acceptance of these new task commands,
  performance profiling and full parity remain open independently of passing cases.

- Final standard-action production source, iOS 26.5:
  `/tmp/momentum-task-keys-native-edit26.xcresult` has five passes and one failure.
  Navigation/modifier/Settings/sync (25.976s), cold Search (12.986s), native Search
  text selection/Undo (19.377s), modifier/tab/editor isolation (34.334s), and task
  selection/complete/reopen/two Undo operations/deselect (19.019s) pass. Delete
  fails after successful selection (15.366s); B-046 remains open.
- The same production source on iOS 27 has three passes and three failures in
  `/tmp/momentum-task-keys-native-edit27.xcresult`: navigation (27.441s), Search text
  editing (24.024s), and modifier/tab/editor isolation (35.093s) pass. Cold Search
  fails (16.896s); both task cases fail at initial Select All (16.850s and 16.997s),
  before Delete can run. These are not six passing cases. An earlier eight-case
  suite likewise had five passes/three failures; an incorrect interim six-pass
  report was explicitly corrected in the conversation.
- Adding visible seeded-row readiness before the first key did not fix cold iOS 27
  selection: both cases still fail at Actions (1) in
  `/tmp/momentum-task-keys-ready27.xcresult` (18.353s, 18.189s). Public lifecycle
  tracing subsequently confirmed that the list successfully owns first responder
  in a key window and advertises Select All as enabled, but receives no invocation
  (`/tmp/momentum-task-selection-lifecycle27.xcresult`, 18.510s failure). The
  first-responder-acquisition hypothesis is unsupported; no speculative lifecycle
  retry was added. B-047 records this separate unresolved cold-start acceptance.
  Diagnostics are removed from retained production and QA source.

- New physical iOS 27 task-command acceptance on the user-authorized unlocked phone:
  `/tmp/momentum-task-keys-physical27.xcresult` has two passes/two failures, exit 65.
  Search text selection/Undo (21.982s) and modifier/tab/editor isolation (32.741s)
  pass. Both task cases fail at their initial Command-A (14.832s, 14.974s); neither
  reaches Delete. B-047 therefore affects device automation as well as the simulator.
  B-046 still has no iOS 27 Delete result. Separate QA identity, UUID stores/defaults
  and disposable credentials protect the normal app; teardown cleared fixtures.
  This does not verify a manually operated external keyboard or shipping entry point.

- Exported physical screenshots were visually reviewed. Today retains a continuous
  canvas behind navigation/content, white Add task text on orange, an intact task
  row and pending-sync status. This screenshot review does not close the keyboard
  failures or broader accessibility acceptance.

- A bounded native-menu rebuild experiment after list focus acquisition did not
  resolve either cold Search (17.516s) or cold Select All (18.120s), exit 65
  (`/tmp/momentum-task-menu-refresh27.xcresult`). The experiment used Apple's
  public `UIMenuSystem.setNeedsRebuild()` API and was removed after the failed
  result. Retained source has no menu rebuild workaround, polling or input retries.

- Retained source builds successfully in the normal Momentum simulator app target
  with Xcode 27 (`/tmp/momentum-task-commands-shipping-build.log`, exit 0). The normal
  prebuild regenerated Apple Rust slices through existing tooling; no binding was
  hand-edited. This is a build result, not shipping-entry keyboard acceptance.
  German localization validates at 308/308; changed-Swift whitespace, local
  documentation links and `git diff --check` pass. All native sessions are terminal.
  Changes remain local/uncommitted. F-023, B-045–B-047 and full iOS parity remain
  In progress; next work should preserve these failing regressions while completing
  the remaining task commands and resolving input dispatch.


### 2026-09-17 — F-023 open, duplicate, copy title and archive shortcuts

- Previous goal turn: progress, with new physical-device evidence for B-047,
  successful normal-app build, and current regression records. This follow-up
  continues the missing keyboard capabilities instead of repeating the same
  unsuccessful cold-input experiments. Dirty `task/ios-app`, base `7ec82e9`, local
  iOS-only changes; shared Rust and desktop behavior remain unchanged.
- Two new native tests first failed at the missing Duplicate and Open bindings
  (`/tmp/momentum-task-more-keys-red26.xcresult`, 19.277s and 19.272s). They select
  through the existing touch menu so B-047 cannot mask action dispatch; the separate
  cold Select All cases remain intact and failing in their recorded scope.
- Native scene commands now expose Open, Duplicate, Copy Title and Archive Completed
  using the shared desktop binding definitions. Single-task commands require exactly
  one eligible selected row; archive requires the core listing's canArchive flag.
  Editing uses the existing TaskEditor; duplicate and archive call the existing core
  adapters. Duplication selects the new task, matching macOS. No business rule or
  generated binding was reimplemented in Swift.
- Focused command equality includes the selected title so a save cannot leave Copy
  using a stale captured title. Keyboard and touch Copy both use the native pasteboard
  and show localized Title copied feedback through the existing banner. The German
  translation is reused from MomentumKit; catalog validation is 309/309.
- First implementation run: Open/edit/copy of a newly saved title passes (30.085s).
  Duplicate and archive execute, but the combined test initially expected archive
  Undo to restore a completed task (`/tmp/momentum-task-more-keys-green26.xcresult`).
  Source inspection of the shared RestoreTask reducer and the captured Complete
  button establish that the existing restore semantics reopen the task. The test
  assertion was corrected; production core behavior was preserved. Added multiple
  selection checks prevent Open or Duplicate from choosing an arbitrary target.
- Native cross-runtime results and final build checks follow below. B-045–B-047,
  remaining planning/move/repeat/reorder/new-project shortcuts and complete parity
  remain open independently of this implementation.

- Final iOS 26.5 native run: five passes, exit 0
  (`/tmp/momentum-task-more-keys-final26.xcresult`). Duplicate/archive/Undo and
  multiple-selection guards pass in 33.001s; open/edit/copy updated title in 30.030s;
  Search text selection/Undo in 19.348s; modifier/tab/editor isolation in 34.383s;
  task selection/complete/reopen/Undo in 19.815s. The previously recorded editor
  frame warning is still present; these passes do not claim that layout warning
  or full accessibility acceptance is resolved.

- Visual review of the passing iOS 26.5 Open/edit/copy screenshot found B-048:
  selected-task Actions overlaps the native tab bar. Keyboard dispatch tests had
  only asserted the button existed. This follow-up includes a geometry/touch
  regression and a native safe-area layout correction, with largest-text checks;
  it is not counted as verified from the keyboard passes.

- Before the layout correction, all four selected iOS 27 command/focus tests pass,
  exit 0 (`/tmp/momentum-task-more-keys-final27.xcresult`): duplicate/archive/Undo
  35.300s, open/edit/copy 31.467s, Search text editing 23.560s, modifier/tab/editor
  isolation 34.657s. These remain distinct from cold keyboard-selection acceptance.
- B-048's native regression fails before the fix because Actions is not hittable
  (13.742s, `/tmp/momentum-selection-layout-red26.xcresult`). The menu now shares the
  existing bottom safe-area inset with Add instead of using a nested bottom toolbar.
  Standard text uses a horizontal arrangement; accessibility sizes stack the controls.
  Native menu behavior, action labels, selection clearing and the floating Add button
  are preserved. Geometry, actual menu completion and screenshot checks follow.

- The first B-048 layout run exits 0 on iOS 26.5
  (`/tmp/momentum-selection-layout-green26.xcresult`): duplicate/archive 32.252s,
  open/edit/copy 29.931s, standard layout/touch 18.675s, nominal AX5/dark 18.592s.
  Screenshot review invalidated the AX5 claim: launchFixture appended the standard
  size whenever AppleLanguages was not supplied, overriding this test's requested
  size. The latter result proves standard-size dark layout only. This was explicitly
  corrected in the conversation. Existing older AX5 tests supplied AppleLanguages
  and are not invalidated by this specific override. The helper and a stacked-layout
  assertion are being corrected before recording genuine largest-text acceptance.

- The corresponding iOS 27 pre-fixture-correction run also exits 0 with four passes
  (`/tmp/momentum-selection-layout-green27.xcresult`): new command cases 35.082s and
  31.621s; standard light layout 21.262s and standard dark layout 21.319s. The nominal
  largest-text name still does not establish AX5 for that bundle.
- With per-argument fixture defaults corrected, actual iOS 26.5 AX5 verifies the
  stacked controls and executes completion, but initially fails when looking for
  the offscreen result without scrolling (22.482s,
  `/tmp/momentum-selection-layout-ax5-26.xcresult`). The captured All done state and
  incremented pending count support the completed action. The test now scrolls to
  the resulting task using the existing native scroll helper. A white-ink assertion
  was added because an earlier standard-dark screenshot showed an empty Add-button
  capsule despite a valid accessibility label; pixel/render checks must not be
  inferred from hit testing alone. No production workaround was added for that
  isolated image before reproducing it with the new assertion.

- Corrected-fixture iOS 26.5 results: genuine AX5/dark passes in 28.390s, including
  scrolling to the completed task; standard dark passes in 18.752s, both exit 0
  (`/tmp/momentum-selection-layout-dark-ax5-26.xcresult`). Both also assert visible
  white Add-button ink from rendered pixels. The earlier blank-capsule image was
  not reproduced in this run; no unproven rendering workaround was added.
- Maximum-text screenshot review showed list content visible through the translucent
  action-control area. The bottom inset now uses the same opaque system grouped
  canvas as the screen, so text cannot show behind the controls. Final light/dark/AX5
  runs and screenshots are recorded separately after that visual correction.

- Final opaque-canvas iOS 26.5 scope: all three native selection cases pass, exit 0
  (`/tmp/momentum-selection-canvas-final26.xcresult`): standard light 19.198s,
  genuine AX5/dark 27.528s, standard dark 18.636s. Checks cover tappable nonoverlapping
  controls above the tab bar, 44-point minimum Actions height, stacked AX5 geometry,
  rendered white Add ink, menu completion and scrolling to its result. Exported
  final dark/AX5 screenshots were inspected: the opaque canvas removes the underlying
  text from the controls and retains a visible white Add label. No spoken VoiceOver,
  iPad or physical-device layout acceptance is claimed by this phone-simulator scope.

- Final opaque-canvas iOS 27 scope: all three native selection cases pass, exit 0
  (`/tmp/momentum-selection-canvas-final27.xcresult`): standard light 21.865s,
  genuine AX5/dark 29.712s and standard dark 21.254s. The same geometry, touch,
  stacking, scrolling and visible-white-ink assertions pass. Exported light and
  AX5 screenshots were inspected; selection actions no longer overlap the tabs
  or show underlying list text. All regression commands are retained in the first
  lines of their corresponding `/tmp/momentum-selection-canvas-final26.log` and
  `/tmp/momentum-selection-canvas-final27.log` files.

- The final normal Momentum simulator app build succeeds with Xcode 27, exit 0
  (`/tmp/momentum-task-actions-selection-build.log`). The existing Text-concatenation
  deprecation warning remains; no clean-warning or complete-accessibility claim is
  made. B-048 is Verified for the recorded phone-simulator overlap fix. F-010/F-018/
  F-020/F-023 remain In progress for their broader scope.
- German catalog validation (309/309), changed-Swift whitespace, documentation links
  and `git diff --check` pass. All native sessions are terminal. No Rust behavior,
  external dependency, commit, push or release changed. Next steps remain the missing
  planning/move/repeat/reorder/new-project shortcuts and B-045–B-047 input dispatch,
  followed by broader parity acceptance. Review the duplicate/last-added-ID actor
  call pair for concurrent entry-point selection before declaring all action races
  covered; the current tests prove the serial native flows described above.


### 2026-09-17 — F-023 planning shortcuts and B-049 atomic duplicate identity

- Previous goal turn was progress: four additional task keyboard actions and the
  verified B-048 phone-simulator selection-layout fix. Current dirty `task/ios-app`,
  base `7ec82e9`; local iOS/mobile-adapter work only. Remaining parity is not narrowed
  to the passing shortcut subset; LibreSync remains deferred.
- The previous handoff's duplicate/last-added-ID concern is now reproduced. A real
  EngineWorker/core test inserts another creation between the same two awaits used
  by the native list and fails its selected-title assertion in 0.160s
  (`/tmp/momentum-duplicate-selection-red.log`). The worker now returns Outcome plus
  optional copy ID without suspending between the mutation and identity read; the
  list uses that result. B-049 records the scope and preserves the existing public
  Outcome-only duplicate API for other callers.
- Native planning regressions first fail at the missing actions on iOS 26.5:
  Next Week 19.148s, Morning/Evening/Today 18.878s, Tomorrow 18.795s
  (`/tmp/momentum-planning-keys-red26.xcresult`, exit 65). The new scene commands use
  the same desktop shortcut definitions and existing core operations. Single Today
  uses core toggleToday; a selection uses planForToday, matching macOS routing.
  Slot exclusivity, date moves, schedule clearing and Undo stay in Rust.
- Dynamic Today/slot command labels use the core TaskMenuInfo for the selected task.
  The visible list queries only when selection or model revision changes; hidden
  lists, focused Search and active editors suppress the request. Cancellation and
  request identity prevent a stale result replacing the current selection's menu.
  Focused-value equality includes the menu state; no polling or eager per-row menu
  queries were added. Move to Today reuses the German macOS translation (310/310).
- Focused fast editing/organization validation passes 13 tests in 2.015s, 5.296s
  including incremental compilation (`/tmp/momentum-planning-fast-focused.log`).
  Coverage includes later/concurrent creation not changing duplicate result IDs,
  eight distinct copied identities, failure returning nil and single/bulk Today
  semantics with Undo. Preparation used the existing generated-core tooling and
  passed in 3.49s; no generated binding was manually edited.
- Final iOS 26.5 planning/action run passes all five cases, exit 0
  (`/tmp/momentum-planning-keys-green26.xcresult`): duplicate/archive/Undo 32.077s,
  Next Week/Undo 23.102s, modifier/tab/editor isolation 33.349s,
  Today/Morning/Evening/Undo 23.711s and Tomorrow/Undo 22.926s. Touch selection
  deliberately isolates these actions from the separately tracked cold-key failures.
- The current physical iOS 27 QA build/signing succeeds, but UI-test initialization
  stops before any test case with LocalAuthentication code -2, “Authentication
  canceled” (`/tmp/momentum-planning-keys-device27.xcresult`, exit 65). Xcode first
  waited for unlock, then the runner could not authenticate. This is an environment
  interruption, not a passing device check or a reproduced app-action failure.
  The user was asked whether to retry after approving the device automation prompt;
  simulator validation continues independently with the already-built test product.
- iOS 27 simulator validation passes all six selected cases, exit 0
  (`/tmp/momentum-planning-keys-green27.xcresult`): duplicate/archive/Undo 35.368s,
  Next Week/Undo 26.789s, native Search text editing 23.855s, modifier/tab/editor
  isolation 34.593s, Today/Morning/Evening/Undo 27.037s and Tomorrow/Undo 26.566s.
  The six tests execute in 174.209s. This uses the current simulator product from
  the preceding iOS 26.5 build via test-without-building; it does not waive B-045–B-047
  or establish physical-keyboard acceptance.
- The remaining iOS 26.5 native Search text-selection/Undo check passes in 19.647s,
  exit 0 (`/tmp/momentum-planning-search26.xcresult`). Together with the five-case
  run above, the same six-case planning/action/focus matrix passes on both phone
  simulator runtimes. No shortcut retries or warm-up keys were added.
- The normal Momentum simulator app builds for arm64/x86_64 with Xcode 27, exit 0
  (`/tmp/momentum-planning-app-build.log`). The existing Text-concatenation
  deprecation warning remains. B-049 is Verified for its actor-identity regression
  and recorded simulator flow; F-023 remains In progress for missing commands,
  B-045–B-047 and manual external-keyboard acceptance. Physical validation was
  interrupted before test execution as recorded above; it is not waived.
- German catalog validation (310/310), changed-Swift whitespace, local documentation
  links and `git diff --check` pass. All native sessions are terminal. No Rust rules,
  dependency, commit, push or release changed. Next work is move/repeat/reorder/
  new-project commands, then the remaining input-dispatch and broader parity checks.


### 2026-09-17 — F-023 project, repeat and reorder shortcuts

- Previous goal turn was progress: planning shortcuts and atomic duplicate identity
  passed scoped fast/native checks; physical QA initialization was interrupted by
  authentication. Current dirty `task/ios-app`, base `7ec82e9`; this turn continues
  available native parity work without retrying the pending device prompt.
- Native regressions first fail on iOS 26.5 for missing Move to Project (19.437s),
  reorder (15.735s) and Repeat (19.083s), exit 65
  (`/tmp/momentum-organization-keys-red26.xcresult`). Selection works in that fixture;
  failures occur at the missing sheet or unchanged task order, not cold Command-A.
- Four shared bindings now drive native actions: Move to Project, Repeat Schedule,
  Move Up and Move Down. Desktop eligibility is preserved: project commands capture
  selected parents, repeat requires one parent, and nudge passes one task and its
  current view to Rust. Manual-order, direction, group and family semantics stay in
  the core; no new rule or FFI change was added.
- Task sheets share one item-based presentation route. Repeat reuses RepeatEditor;
  the project sheet offers native destination buttons, Cancel, busy protection and
  persistent failure feedback. These sheets join the existing editor count so global
  commands, restore and pending task-opening routes respect an active presentation.
  Existing touch editing uses the same route. The shared help list includes the new
  bindings; German entries are 312/312 before final compiler catalog synchronization.
- Initial iOS 26.5 actions pass all five cases, exit 0
  (`/tmp/momentum-organization-keys-green26.xcresult`): bulk move/Undo 23.570s,
  open/edit/copy 29.942s, reorder/Undo 16.402s, repeat save/reopen/stop 28.183s,
  modifier/tab/editor isolation 33.556s. The subsequent family fixture adds a child:
  bulk family move/Undo passes in 24.242s; subtask-only move/repeat rejection passes
  in 16.453s; repeat with sheet screenshots passes in 28.269s. That boundary run
  fails its maximum-text sheet audit (B-050), so it is not an all-pass result.
- B-050's screenshot/audit identifies the combined Inbox folder/text label, and the
  longer name wraps underneath the symbol. The new sheet separates the decorative
  symbol from the wrapping title without ignoring any audit findings. Native
  maximum-text revalidation is underway.
- The remaining New Project shortcut first fails at its absent sheet in 19.364s,
  exit 65 (`/tmp/momentum-new-project-red26.xcresult`). It now reuses ContextEditor
  through RootView, preserves the active tab and supports Command-Return Save.
  Project/tag editors participate in the existing editor counter; pending task-open
  routes resume after dismissal from either keyboard or list-management entry.
  Explicit new-project admission guards cover the pre-presentation interval for
  commands, backup restore and task-open routing. Focused in-process model tests
  exercise those restore/route boundaries.
- Final iOS 26.5 checks pass, exit 0 (`/tmp/momentum-organization-final26.xcresult`):
  New Project/Command-Return/tab preservation 28.317s, project sheet at maximum text
  in dark appearance 20.437s, modifier/tab/editor isolation 33.855s. The project
  sheet's contrast, hit-region and text-clipping audit is unfiltered and passes.
  Exported before/after screenshots were inspected: the title now wraps in its own
  column beside the decorative folder, and every project is a labeled button.
  This does not claim spoken VoiceOver, iPad or physical-device acceptance.
- iOS 27 passes all eight selected cases, exit 0, in 211.006s
  (`/tmp/momentum-organization-final27.xcresult`): family move/Undo 25.953s,
  New Project with a Name-field tap 29.521s, open/edit/copy 31.777s, maximum-text
  project sheet plus unfiltered contrast/hit-region/clipping audit 21.534s,
  reorder/Undo 19.145s, repeat save/reopen/stop 29.331s, subtask-only eligibility
  19.190s, modifier/tab/editor isolation 34.556s. Exported light project, dark AX5
  project and Repeat screenshots were inspected. The Repeat screenshot reveals
  existing English “1 weeks” wording, now B-052, not claimed fixed by keyboard work.
- Tightening New Project to type without tapping Name reproduces B-051 on iOS 26.5
  in 20.073s (`/tmp/momentum-project-keyboard-entry26.xcresult`, exit 65). Native
  The initial defaultFocus declaration also fails (19.915s,
  `/tmp/momentum-project-focused26.xcresult`); it was removed. The retained correction
  sets the bound FocusState when the creation sheet appears, matching the existing
  capture editor. No sleeps, keyboard warm-ups or focus polling were introduced.
  The earlier tapped-name passes remain evidence of saving/tab preservation, not
  keyboard-only creation.
- B-051 keyboard-only creation now passes on iOS 26.5 (28.308s,
  `/tmp/momentum-project-appearance-focus26.xcresult`) and iOS 27 (29.344s,
  `/tmp/momentum-project-appearance-focus27.xcresult`), both exit 0. The test types
  at the application level without selecting a field, checks Name's value, saves
  with Command-Return, verifies the new project in Lists and checks tab preservation
  after both save and cancellation from Settings.
- Fast native model regressions are proven red/green with isolated stores. Temporarily
  removing only the new-project route/restore guards makes queued task opening occur
  prematurely (0.848s) and allows the test backup to replace an active draft's context
  (0.099s), exit 65 (`/tmp/momentum-project-guards-red26.xcresult`). The verification
  script restores the original source in `finally`; the restored guards were read back
  before the next build. With the real guards, all five in-process integration tests
  pass in 0.312s, exit 0 (`/tmp/momentum-project-guards-green26.xcresult`), covering
  shared worker entry, capture/help/project route deferral and restore admission.
  This duration is test execution, excluding compilation and simulator startup.
- The normal Momentum app builds for both simulator architectures with Xcode 27,
  exit 0 (`/tmp/momentum-organization-app-build.log`). The existing Text-concatenation
  deprecation warning remains. B-050/B-051 are Verified only for their recorded
  phone-simulator scopes. F-023 stays In progress for B-045–B-047 and full keyboard/
  device acceptance; the new commands do not waive those input failures.
- This turn added local native behavior and regression evidence without Rust-rule,
  FFI, dependency, commit or release changes. All native sessions are terminal.
  Next concrete work includes the B-052 English repeat interval defect and remaining
  keyboard/input and broader native parity acceptance. Physical QA retry still
  requires resolving the previously reported device authentication interruption;
  LibreSync remains explicitly deferred.
- Final compiler catalog synchronization found one missing German “Off” entry;
  it now reuses MomentumKit's existing “Aus” translation. Validation passes 313/313.
  The normal app was rebuilt after that resource update, exit 0
  (`/tmp/momentum-organization-catalog-build.log`), and its compiled German resource
  was read back to confirm `Off = Aus`. Changed-Swift whitespace, local documentation
  links and `git diff --check` pass. The final build session is terminal.

### 2026-09-17 — B-052 repeat interval resources and resumed device QA

- Previous goal turn: progress on project/repeat/reorder commands and their native
  focus/accessibility regressions. This turn also makes progress; full iOS parity
  and B-045–B-047 remain open. All changes are local in the inherited dirty
  `task/ios-app` worktree based on `7ec82e9`.
- The English interval defect is now reproduced in both Apple catalogs using
  actual `xcstringstool` products and Foundation lookups. Both tests failed on
  four singulars before the change (`/tmp/momentum-repeat-catalog-red.log`), then
  all 64 outputs passed after adding English one/other variations for days, weeks,
  months and years (`/tmp/momentum-repeat-catalog-green.log`). Existing German
  forms, typed interpolation, recurrence behavior and storage stay unchanged.
- The new fast catalog suite runs without an app/simulator (0.383s on the initial
  green run; 0.407s on the follow-up). It covers both apps, English/German, four
  units and counts 0/1/2/99. Testing guides now document the command and scope.
- The first native iOS 26.5 attempt failed a test query: SwiftUI combines the
  interval with its label as “Every, 1 week”. The screenshot and hierarchy show
  correct singular text (`/tmp/momentum-repeat-units26.xcresult`). Corrected the
  query and used the named Increment button; the subsequent interval-change,
  save/reopen persistence and stop flow passes in 31.493s, exit 0
  (`/tmp/momentum-repeat-label26.xcresult`). Its exported screenshot was inspected
  and shows “2 weeks” with the corresponding repeat description.
- Following the user's unlock reply, resumed the seven-case isolated physical
  keyboard run. The current QA app builds/signs, but Xcode reports the device
  locked again at preflight and waits before any test executes
  (`/tmp/momentum-planning-keys-device27-unlocked.log`). Requested that the phone
  remain awake through launch. No personal tasks/settings or real sync credentials
  are involved; no physical pass is claimed while preflight is waiting.
- The same built native regression also passes on iOS 27 in 32.510s, exit 0
  (`/tmp/momentum-repeat-label27.xcresult`). Exported interval screens were visually
  inspected on both runtimes. B-052 is Verified for this iOS editor scope and both
  compiled catalogs; macOS/German native interaction, physical-device and spoken
  accessibility acceptance remain separate. F-008/F-021 retain In progress.
- Final shipping iOS simulator build succeeds for arm64/x86_64, exit 0
  (`/tmp/momentum-repeat-app-build.log`). The existing TaskScreen text-concatenation
  deprecation warning remains. Catalog completeness (iOS 313/313, macOS app 295/295,
  MomentumKit 160/160, permission descriptions 2/2 and shortcuts 5/5), seven
  localization-tool tests, changed-document local links and diff whitespace pass.
- Direct device lock-state readback confirms a passcode is currently required.
  Physical QA remains waiting at Xcode preflight; no device test has executed in
  this resumed run. Reuse the same running session after unlock rather than
  launching a duplicate run. No commit, push or release was performed.

### 2026-09-17 — physical keyboard result and B-014 large-text remediation

- Previous goal turn: progress (B-052 resources/native regressions). This turn
  confirms the previously waiting device session progressed after unlock and
  terminated with exit 65; it is no longer waiting or blocked by the passcode.
- Physical iOS 27 QA result: six passes, one failure in
  `/tmp/momentum-planning-keys-device27-unlocked.xcresult`. Passes: duplicate/archive/
  Undo 34.958s; Next Week/Undo 23.025s; native Search text editing 20.065s;
  modifier/tab/editor isolation 32.128s; Today/Morning/Evening/Undo 24.553s;
  Tomorrow/Undo 22.971s. Cold Search fails after a single Command-F (13.722s).
  The exported screenshot remains on Today. No keyboard retry or warming was used.
  B-045 now explicitly records this physical failure alongside its earlier pass.
- No personal data, real account or hosted sync server was used. This remains
  XCTest input on a phone, not manual external-keyboard acceptance. F-023 stays
  In progress and full parity is not claimed.
- Resumed B-014 with strict native text-clipping regressions for the largest-text
  empty state and Task Lists settings, using the shipping app's isolated test store.
  This complements the older diagnostic inventory; these new tests do not suppress
  native findings. iPadOS 27 baseline execution is in progress.
- B-014 baseline failures are confirmed in the current shipping test app: iPadOS 27
  empty state 9.188s (`/tmp/momentum-ax5-empty-ipad27-before.xcresult`) and iOS 26.5
  Task Lists 9.924s (`/tmp/momentum-ax5-settings26-before.xcresult`). Both exit 65
  on native text clipping; screenshots reproduce the ellipsis.
- Explicitly wrapping the ContentUnavailableView label clears the empty-state audit
  on iOS 26.5 phone (6.651s, `/tmp/momentum-ax5-layout26-first.xcresult`) and iPadOS 27
  mini (8.503s, `/tmp/momentum-ax5-ipad27-wrapping.xcresult`). The latter screenshot
  now shows the complete two-line heading. Those bundles still exit 65 because the
  separate Settings clipping case fails; a passing case is not a passing suite.
- Task Lists uses full wrapping selected values and native selection pages at
  accessibility sizes, with standard-size menus retained. Screenshots confirm the
  original value ellipses are gone. The native audit still reports an anonymous
  text-clipping finding on phone/iPad, so B-014 remains In progress. A callback
  retains the unfiltered issue and confirms it has no current element; no findings
  are excluded. The oversized iPad editor glyph remains outside this change.
- Initial English/German selection-flow checks used a StaticText query that did
  not find the native inline Picker option. Video inspection shows all options,
  including fully wrapped Time Estimate. The query now matches the option's exact
  accessible label independently of element type. This is a test-query correction,
  not a production behavior fix; the rerun is in progress.
- The existing normal-size Settings persistence check reaches Appearance after
  persisting the toggle, then fails native contrast on the Colors header (23.710s,
  `/tmp/momentum-ax5-settings26-options.xcresult`). B-053 records this concrete
  finding separately; that Appearance surface was not changed by the picker work.
- Corrected selection queries now pass both full flows on iOS 26.5: German
  37.891s and English 32.189s, exit 0 (`/tmp/momentum-ax5-settings26-selection.xcresult`).
  Each sets grouping, sort, direction and Upcoming range, checks the displayed value,
  terminates/relaunches the isolated app and checks all four persisted values.
  Exported choice-page screenshots were inspected; German long words wrap without
  ellipses. These functional tests are separate from the still-failing screen audit.
- The same compiled app also passes English/German persistence and the strict
  empty-state clipping check on iOS 27, exit 0
  (`/tmp/momentum-ax5-phone27-selection.xcresult`). Screenshots were inspected.
  No Rust rules, preference keys, serialized values, shared bindings or dependencies
  changed. macOS/Linux presentation is unaffected by these iOS view changes.
- Final iOS 27 phone cases pass: German choices 39.858s, empty heading 8.853s,
  English choices 34.830s. iPadOS 26.5 mini's empty-heading check also passes,
  exit 0 (`/tmp/momentum-ax5-empty-ipad26-wrapping.xcresult`). Thus the English
  portrait heading audit is green on phone/iPad across both installed OS versions;
  other empty states, orientations, spoken VoiceOver and physical layout remain
  outside this scoped evidence. The description's scrolled reachability at AX5
  should be checked separately; heading/audit success alone does not prove it.
- Current code builds in the shipping iOS test target; 313/313 German entries,
  seven localization-tool tests and whitespace checks pass. Native sessions are
  terminal. No commit, push or release was performed. B-014 remains In progress
  for the unfiltered Settings finding, toolbar glyph and broader acceptance;
  B-053 and B-045–B-047 remain open. Next work: identify the remaining native
  accessibility findings, check large-text scrolling, and continue the parity list.


### 2026-09-17 — B-015 independent row targets and empty-state reachability

- Previous turn: progress on B-014 and physical keyboard evidence. Current dirty
  `task/ios-app` based on `7ec82e9`: progress, no external blocker and no parity
  completion claim. All changes remain local.
- B-015 native baseline fails at 20.33-point Open height. Open now includes title,
  metadata and note/reminder symbols, with a minimum 44-point height and explicit
  rectangular hit shape. Completion stays separate and archived rows read-only.
  Accessible values retain the existing metadata; shared task behavior is unchanged.
- Native production-view QA regression passes on iOS 26.5 (19.914s) and 27
  (22.213s): parent/subtask/second-row target dimensions and separation, unfiltered
  hit-region audit, project/estimate/tag/notes/reminder accessibility values,
  bottom-right Open tap, and complete/reopen. Bundles:
  `/tmp/momentum-row-targets26-metadata.xcresult` and
  `/tmp/momentum-row-targets27-metadata.xcresult`. The iOS 26.5 screenshot was
  inspected. Baseline: `/tmp/momentum-row-targets26-before.xcresult`.
- The first post-fix run caught double-coordinate rounding (43.99999999999994),
  so the regression permits 0.001-point noise. No hit-region findings are waived.
  The pre-existing B-012 editor warning still appears; this is not an all-audits pass.
- Added a separate shipping-app AX5 empty-description scrolling/quick-entry check;
  it passes on iOS 26.5 (8.429s, `/tmp/momentum-empty-scroll26.xcresult`) and 27
  (9.816s, `/tmp/momentum-empty-scroll27.xcresult`). Both screenshots were inspected:
  the full description scrolls above Add task, which opens quick entry. No further
  production layout change was necessary for this B-014 follow-up.
- Focused SwiftUI row rendering regressions pass: three tests, 0.293s test time,
  `/tmp/momentum-row-rendering26.xcresult`. They cover Dynamic Type/custom content
  scaling, long-title wrapping and completed appearance in light/dark. This is
  in-process execution time, not build/simulator startup time.
- Shipping app build/test succeeds; 313/313 German catalog entries, seven
  localization-tool tests, affected documentation file links and whitespace checks
  pass. All native sessions are terminal. No shared Rust changes, new dependencies,
  migration, commit, push or release. B-015 is Implemented with scoped native phone
  evidence; spoken VoiceOver, alternate input and physical/tablet row geometry
  remain unverified. B-014's Settings audit and toolbar glyph, B-012/B-053 and cold
  keyboard failures remain open. Next: native row accessibility at largest text,
  remaining unfiltered accessibility findings and the parity checklist.


### 2026-09-17 — B-016 persistent feedback and user device deferral

- Previous goal turn: progress (B-015 row targets and AX5 empty-description
  reachability). Current work continues in dirty `task/ios-app`, based on `7ec82e9`.
- The user explicitly said to finish but skip dip17pm. Further tests use simulators
  and local tooling; no unlock request or physical run is pending. Previous physical
  failures remain evidence, not a new reason to retry the phone.
- B-016 cause: each TaskScreen scheduled a five-second dismissal for every result,
  including errors; no announcement was posted. The native baseline confirms
  disappearance within six seconds (`/tmp/momentum-feedback26-deadline-before.xcresult`).
  An initial test used the singular message name; inspection confirmed the existing
  row action emits the bulk-completion message. The corrected baseline fails on
  the actual timing behavior.
- Feedback now remains until explicit dismissal or replacement by a later result.
  The model posts one low-priority attributed announcement per event. Hidden list
  reconstruction cannot repost it; dismissal/no-message results produce no speech
  request. Removed the timer and inappropriate updatesFrequently trait; text wraps.
  No task semantics, storage format or external dependency changed.
- Two in-process tests pass in 0.093s (`/tmp/momentum-feedback-unit-after.xcresult`):
  announcement payload/priority/count and unchanged model presentation, plus real
  isolated durable-save failure/draft retention. This does not prove spoken delivery.
- iOS 26.5 native regressions pass (22.672s success/dismiss/Undo; 21.891s AX5 dark
  error persistence/tab changes/nonoverlap/hit-region audit/dismiss):
  `/tmp/momentum-feedback26-after.xcresult`. Both screenshots inspected. iOS 27,
  tablet adaptation and the normal shipping build are pending below.
- iOS 27 phone cases pass: 25.648s success/dismiss/Undo and 25.208s AX5 dark
  error (`/tmp/momentum-feedback27-after.xcresult`). The iPadOS 27 mini AX5 error
  case passes in 26.143s (`/tmp/momentum-feedback-ipad27-adaptive.xcresult`), with
  an inspected screenshot showing the complete error and independent Add/dismiss.
  The initial tablet attempt failed only in the harness: native top tabs are
  buttons outside XCTest's TabBar container. Queries now use observed tab labels;
  overlap checks support both native tab placements. No app layout workaround.
- B-054 records the separately observed English singular-completion copy defect;
  shared MomentumKit resources lack English one/other variants. It is not hidden
  by the new feedback tests and remains Planned.
- No physical device was used. B-016 is Implemented with scoped native evidence;
  actual VoiceOver speech/focus and other open accessibility issues remain outside
  these passes. The overall goal remains active, with useful local work available.
- Final normal shipping simulator build passes, exit 0
  (`/tmp/momentum-feedback-shipping-build.log`). All native sessions are terminal.
  Catalog validation (313/313 German entries), seven localization-tool tests,
  affected documentation links and whitespace checks pass. No shared-core behavior,
  external dependency or data format changed; macOS/Linux presentation is untouched.
  No commit/push/release or dip17pm action. Next local work: remaining accessibility
  defects, B-054 English completion plurals and the full parity checklist.


### 2026-09-17 — B-054 shared English plurals

- Previous goal turn: progress (B-016 persistent feedback and scoped simulator
  evidence). Current dirty `task/ios-app` remains based on `7ec82e9`; local only,
  dip17pm excluded, no blocker or completion claim for overall parity.
- Found 21 shared catalog keys with German plural variants but none for English.
  Added compiled-resource regression first: 168 outputs (21 keys, English/German,
  0/1/2/99), 21 English singular failures (`/tmp/momentum-shared-plurals-before.log`).
  Added English one/other variants; all 168 pass in ~0.4s. Typed UInt32/UInt64
  Foundation interpolation matches the production keys. No source string parsing
  or JSON-shape-only assertion stands in for real localization behavior.
- Shared resources now handle singular task actions/summary, relative time,
  snoozing/recurrence, Upcoming days and device counts. German text, existing
  keys/placeholders, core behavior and formats are preserved. The linked-device
  resource correction does not implement or resume deferred LibreSync work.
- All 136 MomentumKit tests pass in 12.462s
  (`/tmp/momentum-shared-plurals-kit-tests.log`). Catalog validation passes:
  shared 160/160 German entries, Mac app 295/295, InfoPlist 2/2, AppShortcuts 5/5.
- Native iOS completion/summary regressions pass on 26.5 (23.150s) and 27 (26.285s),
  including existing persistent-feedback/dismissal/Undo behavior:
  `/tmp/momentum-completion-plurals26.xcresult` and
  `/tmp/momentum-completion-plurals27.xcresult`. The 26.5 screenshot was inspected.
  Normal macOS/iOS consumer builds are pending below. Actual German/Mac UI speech,
  broader accessibility and the remaining parity checklist are not implied passed.
- The normal macOS build passes, exit 0
  (`/tmp/momentum-shared-plurals-macos-build.log`). Running the same 168-output
  Foundation verifier against the shared resource bundle packaged inside
  Momentum.app also passes. The final shipping iOS build is running; no physical
  device or personal task store has been touched.
- Final standalone resource checker passes in 0.471s, including an explicit
  assertion that all 168 lookups executed. The test runner prints the verified
  count, avoiding a green result from an accidentally empty selection.
- Final normal iOS simulator build passes, exit 0
  (`/tmp/momentum-shared-plurals-ios-build.log`). The 168-output Foundation check
  also passes against the MomentumKit bundle packaged in that app. Both consumers
  build successfully; all native sessions are terminal. B-054 is Verified for
  the recorded resource and iOS completion/summary scope, not all localization UI.
- Whitespace and affected documentation links pass. No core rule/API/data-format
  changes, personal-data use, device run, commit, push or release. Overall parity
  remains active. Next: remaining accessibility defects (including B-017 parent
  context), cold keyboard failures and the existing acceptance checklist.


### 2026-09-17 — B-017 localized subtask action context

- Previous goal turn: progress (B-054 compiled plural resources and both Apple
  consumer builds). Current dirty `task/ios-app` remains based on `7ec82e9`;
  local only, no dip17pm run, no overall parity completion or blocker claim.
- Baseline native iOS 26.5 test failed because identically named child tasks exposed
  indistinguishable Open/Complete labels. Artifact:
  `/tmp/momentum-subtask-context26-before.xcresult`. The new worker regression also
  failed compilation before parent context existed in TaskSnapshot.
- The worker now resolves distinct live parent titles once per snapshot off-main,
  reusing visible rows and fetching hidden Search parents. TaskRowContent exposes
  English/German parent context for separate Open/Complete/Reopen actions. Visible
  archived parents also supply context; absent filtered archived parents currently
  fall back to localized generic subtask wording. This remaining edge case and
  actual spoken VoiceOver/focus acceptance stay open in B-017.
- Four EngineWorker tests pass in 0.466s, including duplicate child titles, hidden
  Search parents, rename refresh and empty search. Log:
  `/tmp/momentum-parent-snapshot-after.log`. No Rust rules, FFI, data format,
  dependencies or desktop behavior changed.
- Three native tests pass on iOS 26.5 (61.605s) and 27 (69.958s): English/German
  contextual Open, edit/cancel, complete/reopen, filtered Search, plus the existing
  independent 44-point target/metadata/edge-tap regression. Bundles:
  `/tmp/momentum-subtask-context26-after.xcresult` and
  `/tmp/momentum-subtask-context27-verified.xcresult`. English/German hierarchies
  and the German Search screenshot inspected. Existing B-012 invalid-frame warning
  remains visible when opening the editor; these passes do not resolve it.
- The first iOS 27 launch stopped before tests because sandboxed SwiftPM caches
  were unwritable. The authorized simulator run used a fresh result path after
  that terminal startup failure; no test failure was warmed or hidden.
- German catalog validation passes 315/315; whitespace check passes. Full mobile
  suite, native component regressions and final shipping build follow below.
- Final snapshot lookup uses the existing lightweight core `taskTitle` query for
  hidden parents, avoiding construction of unused row metadata. All 115 portable
  mobile tests pass in 3.622s (`/tmp/momentum-subtask-mobile-final.log`).
- Three actual SwiftUI row-rendering tests pass in 0.297s (text scaling, compact
  wrapping and completion appearance in light/dark):
  `/tmp/momentum-subtask-rendering26.xcresult`. Native action tests above preceded
  the equivalent lightweight lookup substitution; the full worker suite covers
  that final lookup. The unchanged row rendering code remains the tested version.
- Normal production iOS simulator build is running with core regeneration enabled:
  `/tmp/momentum-subtask-shipping-build.log`. No personal task store, hosted account,
  physical device, commit, push or release has been used.
- Final normal production iOS simulator build passes, exit 0. All sessions are
  terminal; affected documentation links, German catalog coverage and whitespace
  checks pass. B-017 remains Implemented with scoped simulator evidence and explicit
  archived-parent/spoken-acceptance limits. Overall parity remains in progress;
  next work is the remaining archive context, keyboard and accessibility defects.


### 2026-09-17 — B-017 archived parent context

- Previous goal turn: progress (localized live subtask controls, mobile/native tests
  and production build). Continuing in the same dirty `task/ios-app`, local only;
  dip17pm remains excluded. Overall parity is active, with no external blocker.
- Added an isolated archived-search regression first. It reproduced missing parent
  names (empty parentTitles) while live context returned after Undo:
  `/tmp/momentum-archive-parent-mobile-before.log`, 2 failed assertions, 0.333s.
- Existing `task_title` is used by desktop live-task actions and remains live-only.
  Added a separate batch `task_reference_titles` core query for read-only names
  across live state, archiveYoung and archiveOld. It locks once, reads only requested
  records and does not enumerate/materialize the whole archive. Mobile snapshots
  reuse visible parents and batch only hidden parents. No persistence format changes.
- New core regression passes for both archive tiers, duplicate IDs, missing/invalid
  records, live/young precedence, no task-state or undo mutation and unchanged
  read-only archive semantics. Initial test failed to compile before the API existed;
  `/tmp/momentum-archive-parent-core-after.log` passes after implementation.
- The first workspace run hit sandbox-denied local IPC in five existing CLI tests.
  The same suite is running with authorized host fixture access, not with assertions
  disabled. Binding regeneration and final consumer/native checks follow below.
- Host-authorized all-feature/all-target workspace suite passes: 254 tests across
  13 binaries, one intentionally ignored manual latency sample. Includes `mo`
  consumer and existing live/archive mutation regressions. Log:
  `/tmp/momentum-archive-parent-workspace-verified.log`. Rust formatting passes.
- Official iOS test preparation regenerates the XCFramework/Swift FFI successfully
  in 16.228s (`/tmp/momentum-archive-parent-prepare.log`). The generated Swift method
  returns `[String: String]` with its new checksum; no generated source was edited.
- Full mobile fast lane passes: 116 tests/19 suites, 3.519s test runtime, 8.478s
  including incremental build (`/tmp/momentum-archive-parent-mobile-after.log`).
  This includes the previously failing archive/search/Undo context test.
- Existing macOS package regression passes: 136 tests/32 suites, 12.012s
  (`/tmp/momentum-archive-parent-mackit.log`). Existing consumer API semantics
  remain unchanged; full macOS/iOS app builds follow native checks.
- Native iOS 26.5 passes all three tests in 51.699s: English/German archived
  Search parent context with no edit/completion buttons, plus live subtask
  open/complete/reopen/Search regression. Bundle:
  `/tmp/momentum-archived-context26.xcresult`. Exported hierarchies show distinct
  parent labels on read-only StaticText elements and retain Inbox metadata.
  The German archived Search screenshot was inspected. iOS 27 is running.
- The same three native tests pass on iOS 27 in 62.017s:
  `/tmp/momentum-archived-context27.xcresult`. This closes the known missing
  archived-parent-name implementation gap for both supported simulator runtimes.
  B-017 remains Implemented pending spoken VoiceOver/focus and alternate input;
  UI hierarchy inspection is not a claim about actual speech.
- German coverage remains 315/315; no new translation key is required. Normal
  macOS production build is running, then the iOS production build will verify
  the shipping consumer. No physical device or real sync account has been used.
- Normal macOS production build passes, exit 0:
  `/tmp/momentum-archive-parent-macos-build.log`. The iOS production build is
  running. The shared API addition preserves existing desktop calls; Linux native
  runtime/GTK interaction was not rerun on this Mac and is not marked Verified.
- Normal iOS production simulator build passes, exit 0:
  `/tmp/momentum-archive-parent-ios-build.log`. All sessions are terminal. Final
  Rust formatting, whitespace, localization and affected documentation links pass.
  Shared core, CLI, generated Swift boundary, both Apple packages and both app
  builds have evidence; English/German native archive Search passes on 26.5/27.
- Current goal turn is progress: the archived-parent implementation gap is closed
  without narrowing behavior or making archive rows editable. Overall parity remains
  active. Next: remaining accessibility defects (including B-018 validation text),
  cold keyboard failures and outstanding native acceptance. Spoken VoiceOver and
  user-deferred dip17pm checks are not implied passed. No commit/push/release.


### 2026-09-17 — B-018 semantic validation contrast

- Previous goal turn: progress (archived parent context, shared/native regressions
  and both Apple production builds). Same dirty `task/ios-app`, local changes only,
  dip17pm excluded. Overall parity remains active; no external blocker.
- Reproduced the original regular-size estimate guidance contrast failure with
  an unfiltered native iOS 26.5 audit:
  `/tmp/momentum-validation26-before.xcresult` (15.302s, failed “Contrast nearly
  passed” on the guidance). No issue handler waived the finding.
- Added `AccentTheme.errorText`, resolving semantic system red through the existing
  surface-aware text-color algorithm (normal minimum 4.55, Increase Contrast 7.05).
  Task-save, estimate and recurrence errors now use this token with an error SF
  Symbol. Wording, parser, draft/save behavior and default orange policy are unchanged.
- The first after-run passed dark contrast and reached save/reopen, where the test
  incorrectly expected `2h` rather than the existing canonical `2h 00m` value. Fixed
  that assertion. The light audit exposed a different disabled “Does not repeat”
  value; its source now explicitly uses the readable secondary text token. The
  finding remains in `/tmp/momentum-validation26-after.xcresult`, not suppressed.
- Native trait test passes 48 combinations: six system surfaces, light/dark,
  normal/high contrast, base/elevated interface level. Error text meets at least
  4.5:1 or 7:1 respectively. Existing exact-orange/white-button exception test also
  passes; both tests take 0.007s (`/tmp/momentum-error-ink26.xcresult`).
- Native checks are running for light/dark estimate correction and save/reopen,
  German maximum-text guidance, and recurrence error/recovery. Whole-screen results
  and final production build follow below. Actual spoken error announcements/focus
  remain separate under audit A-05; this change addresses readable presentation.
- `/tmp/momentum-validation26-final.xcresult` passes ordinary light (21.109s),
  dark (21.859s) and recurrence rejection/recovery (34.479s). German AX5 fails on
  the scrolled `Fällig` label at y=41 beneath the sheet navigation bar, not on the
  error message. Inspected screenshot shows text visible behind the toolbar.
- This reproduces the previously unverified sheet scope of B-039. TaskEditor and
  RepeatEditor now apply the existing `momentumNavigationCanvas` on their Form
  content, matching other native destinations. The same four strict regressions
  are rerunning; no finding was waived. The screenshot also retains B-014's known
  oversized Save symbol at maximum text, which is a separate open layout issue.
- After applying the canvas, the German screenshot shows the `Fällig` label fully
  covered by the opaque toolbar, while XCTest still reports its retained frame
  (y=41…98). `/tmp/momentum-validation26-canvas.xcresult` retains this failure;
  ordinary light/dark and recurrence flows continue to pass. The visible error
  guidance is complete and readable. Exported before/after screenshots inspected.
- Following Apple's documented audit triage guidance
  (https://developer.apple.com/videos/play/wwdc2023/10035/, 9:57), the German test
  now handles only a contrast issue on StaticText `Fällig` whose bottom is at or
  above the navigation-bar bottom. Findings remain attached. Before auditing, it
  verifies the complete error is inside the viewport and three navigation-surface
  pixels match the canvas. A visible `Fällig`, other label or other issue still
  fails. This is an explicit occluded-element false-positive exception, not an
  unfiltered whole-screen compliance claim. Other audit helpers remain unchanged.
- The initial pixel-gated German rerun failed before auditing: the generic first
  navigation query selected underlying Today, and the sampling set included the
  Save control. Corrected the harness to the named active editor bar and three
  clear canvas samples. Tightened the handled issue to an existing positive-height
  StaticText beginning above that bar and ending no lower than its bottom. This
  preserves failures for any visible portion extending below the toolbar.
- German AX5 now passes the active-sheet pixel/geometry and recovery check on
  iOS 26.5 (27.907s; `/tmp/momentum-validation26-sheet.xcresult`). The following
  iOS 27 run passed all estimate flows (22.534s dark, 21.710s light, 28.106s German),
  but recurrence reported `Starts` at y=864…884, partly outside the 874-point
  screen. Screenshot confirms this is clipped at the bottom, not low-contrast
  error text (`/tmp/momentum-validation27.xcresult`).
- The recurrence test now retains/handles only that specific partly-offscreen
  Starts finding, scrolls the field fully into view, asserts its bounds and runs
  another contrast audit with no exclusions before proceeding with recovery.
  A stable `repeat-editor-form` identifier targets the topmost sheet's Form.
- Native hierarchy inspection also found the Estimate field had an empty label
  after typing (only its example placeholder remained). New assertion reproduces
  the empty label (`/tmp/momentum-estimate-label-before.xcresult`, 12.732s failure).
  Added the existing localized Estimate accessibility label; final cross-version
  estimate checks assert English/German labels without changing values or input.
- Final iOS 27 suite passes all four tests in 112.738s:
  `/tmp/momentum-validation27-final.xcresult`. Estimate light/dark and German AX5
  assert localized field names, disabled Save, readable/visible guidance and durable
  corrected values. Recurrence passes the second fully-visible date audit with no
  exclusions, then saves after choosing Monday. This validates rather than merely
  dismisses the offscreen Starts finding. Final iOS 26.5 parity run follows.
- Final named-field estimate checks pass on iOS 26.5: 21.615s dark, 21.381s
  light, 27.473s German AX5 (`/tmp/momentum-validation26-current.xcresult`).
  Its recurrence follow-up initially scrolled even though that runtime's date
  already passed the first audit, exposing a different covered summary label.
  The test now repositions/re-audits only if it actually deferred the Starts issue.
  No initial finding is skipped by this change. Final 26.5 recurrence passes in
  34.824s (`/tmp/momentum-repeat-error26.xcresult`); 27's deferred branch is rechecking.
- Final recurrence deferred-date branch passes on iOS 27 in 40.644s:
  `/tmp/momentum-repeat-error27.xcresult`. Its attachment confirms the second
  fully-visible date audit actually executed; that audit has no exclusions.
  Both runtimes now have passing final estimate and recurrence recovery evidence.
  The iOS 27 native color matrix and normal production build remain in flight.
- iOS 27 native color/brand tests pass in 0.006s:
  `/tmp/momentum-error-ink27.xcresult`. Both supported runtimes now validate all
  48 error-color trait combinations and the exact default-orange/white-ink policy.
- Normal production iOS simulator build is running with its usual core-generation
  gates (`/tmp/momentum-validation-shipping-build.log`). No Rust/task-rule changes
  were made in this turn, and existing desktop consumers are unchanged. German
  catalog coverage remains 315/315; whitespace and affected documentation links pass.
- Final production iOS simulator build passes, exit 0
  (`/tmp/momentum-validation-shipping-build.log`). All sessions are terminal.
  B-018 is Verified for semantic error-color traits, localized Estimate names and
  the recorded phone-simulator recovery scope. B-039's task/repeat sheet canvas
  improvement has visual/pixel evidence; whole-app spoken/alternate-input
  acceptance remains open. Final whitespace and affected documentation links pass.
- Current goal turn is progress: readable errors, named input, corrected sheet
  navigation, behavioral regressions and explicit audit triage now exist in the
  authoritative worktree. No device testing, real accounts, commit, push or release.
  Overall parity stays active. Next: B-014's oversized toolbar Save symbol and the
  remaining cold keyboard/accessibility acceptance gaps.


### 2026-09-17 — native sheet commit symbols at large text (B-014, F-019/F-020)

- Dirty `task/ios-app`, base `7ec82e9`; local changes only. Physical dip17pm
  checks remain explicitly skipped at the user's request.
- Reproduced the toolbar glyph defect on iOS 26.5: the white Save ink reaches
  within two points of its fill edge at AX5. Pixel regression fails in
  `/tmp/momentum-toolbar-symbol26-baseline.xcresult`. The initial harness also
  established that the native visual button frame is 36 points, which is not
  evidence of its effective touch area; no custom hit-target claim is made.
- `SheetCommitButton` now clears the inherited app content font on its symbol,
  letting the native toolbar choose its font. Task text keeps Dynamic Type and
  app font preferences. Accessible Save/Create names, actions and orange/white
  versus Increase Contrast ink policy are retained.
- Added native Save/Create regression flows at standard text in light mode and
  AX5 in dark mode. They inspect actual enabled-button pixels for white ink with
  at least four points of orange fill around it, excluding the capsule's glass
  rim and background corners, and complete both actions using disposable data.
- iOS 26.5 phone checks pass: 19.158s AX5 and 18.846s standard,
  `/tmp/momentum-toolbar-symbol26-native.xcresult`. Inspected both AX5 screenshots:
  toolbar symbols fit inside their native round controls; task text remains large.
  iOS 27 phone and iPad mini 26.5/27 verification is in progress.
- Remaining matrix passes, exit 0: `/tmp/momentum-toolbar-symbol-matrix.xcresult`.
  AX5/standard times are iOS 27 phone 20.799/20.319s, iPadOS 27 mini
  22.323/20.929s, and iPadOS 26.5 mini 20.260/19.267s. All six cases verify
  both Save and Create. Inspected the two iPad AX5 Save screenshots; the original
  oversized checkmark is contained inside its native orange control on both OSes.
  Combined with the 26.5 phone pair, all eight scoped native scenarios pass.
- Existing native color-policy/component regressions pass on iOS 27 (two tests,
  0.080s), `/tmp/momentum-toolbar-ink27.xcresult`, covering actual white ink in
  light/dark and calculated Increase Contrast traits. No further production edits
  followed these checks. Normal production simulator build is running with its
  usual Rust-generation gates. Affected documentation links and whitespace pass.
- Normal production iOS simulator build passes, exit 0:
  `/tmp/momentum-toolbar-shipping-build.log`. Toolbar glyph remediation is verified
  for the eight recorded scenarios; B-014 remains open for separate Settings audit
  findings and broader window/assistive acceptance. Physical-device work was skipped.

### 2026-09-17 — Appearance contrast finding investigation (B-053)

- Added isolated production-root Appearance light/dark audit cases to
  `MomentumSyncUITests.SyncSetupTests`. Neither suppresses findings. Reproduced
  the Colors header failure on iOS 26.5 light; dark passes:
  `/tmp/momentum-appearance26-baseline.xcresult`.
- Controlled rendering experiments did not repair the audit: a 5:1 secondary
  target (`/tmp/momentum-appearance26-after.xcresult`), hierarchical `.primary`
  (`/tmp/momentum-appearance26-primary.xcresult`), explicit native UIColor.label
  (`/tmp/momentum-appearance26-label.xcresult`), and a fixed-size header
  (`/tmp/momentum-appearance26-bounds.xcresult`) all still flag Colors in light.
- Exported element screenshots prove the colors actually changed. Dominant glyph
  pixels versus the (242,242,247) canvas are original (110,110,113), 4.5547:1;
  strengthened (104,104,107), 4.9773:1; and solid black, 18.8194:1. The unchanged
  audit failure with solid-black glyphs rules out simply inadequate text ink as
  the explanation. The 1110×120-pixel accessibility screenshot includes the
  whole header row and a faint native chrome shadow; shadow/bounds attribution
  is a hypothesis, not a confirmed root cause.
- All diagnostic production changes were reverted. The verified toolbar font
  fix remains. B-053 stays under investigation with a suspected native-audit false
  positive; no exclusion or compliance claim was added. Cross-version baseline
  is running. Device work remains skipped at the user's request.
- Final iOS 27 baseline passes with restored original styling: dark 16.894s,
  light 16.395s, `/tmp/momentum-appearance27-baseline.xcresult`. The current
  finding is runtime-specific in the tested scope. B-053 remains under
  investigation; iOS 26.5's light audit still fails and is not suppressed.
- All sessions are terminal. Production source equals the successfully built
  toolbar-fix source; only diagnostic tests/docs were retained from B-053 work.
  Current goal turn is progress, not parity completion. Next: resolve the
  iOS 26.5 audit discrepancy and remaining Settings/cold-keyboard acceptance.
  No physical-device work, accounts, commit, push or release.

### 2026-09-17 — independent Simulator input boundary check (F-023/B-045–047)

- Previous goal turn made progress: B-014's toolbar fix and B-053's controlled
  color/audit evidence. User reiterated simulator-only verification; do not use
  dip17pm for any install, launch or test.
- Tried an input path independent of XCTest: macOS System Events keyboard events
  routed through Simulator to a UUID-isolated QA app. The installed Xcode 26.5
  Simulator UI rendered booted devices as blank external displays. Switching to
  the installed Xcode 26.6 Simulator UI displayed the iOS 26.5 phone normally.
- On that visible fresh fixture, Command-A did not change selection; the known-good
  Command-2 control also did not navigate. Therefore this alternate automation path
  is inconclusive and does not establish a new app defect or a keyboard pass.
  Screenshots: `/tmp/momentum-independent-keyboard26-ready.png`, `-selected.png`,
  `-control.png`. No production keyboard workaround, retry or regression waiver.
- Isolated iOS 26.5 fixture cleanup was launched. The unused iOS 27 fixture's final
  cleanup attempt found its simulator Shutdown after switching Simulator hosts;
  no live test was restarted or user data touched. Existing UUID-only QA cleanup
  recovers leftover fixtures on its next launch. Physical-device work stays skipped.

### 2026-09-17 — reusable snapshot projection and opt-in performance lane (B-055)

- F-001/F-039, dirty `task/ios-app` based on `7ec82e9`; iOS presentation package
  only, no Rust rules/FFI or desktop behavior change. Simulator-only scope.
- Added `SnapshotPerformanceTests` to the existing minimal native host and a
  dedicated Release `MomentumPerformanceTests` scheme. It selects just that class
  and supplies an opt-in environment flag. The everyday fast scheme skips the
  benchmark before allocating its isolated 1,000-task fixture. XcodeGen regenerated
  the project from `ios/project.yml`; no extra target/dependency was introduced.
- Baseline: 100 reads of a real 1,000-task snapshot cost mean 15.939ms over five
  iterations on iOS 26.5 simulator, Release Swift:
  `/tmp/momentum-snapshot-performance-before26.xcresult`. Fixture generation,
  Rust persistence/query and actor hops are excluded. Prepared Rust is debug;
  this measurement concerns the Swift presentation projection only.
- TaskSnapshot now stores the ordered task array that EngineWorker already builds
  while resolving parent titles. The immutable array crosses the actor boundary
  once and subsequent selection/keyboard/drag reads reuse it. No second task rule,
  mutable cache invalidation or global storage is added.
- After: 2–4 microseconds per same 100-read block (measurement-floor scale),
  `/tmp/momentum-snapshot-performance-after26.xcresult`, 0.538s total test.
  Memory peak observations were 33.557MB before and 33.907MB after; both measured
  zero net physical growth across a block. Separate-process noise and the retained
  array prevent treating that difference as an allocation or energy measurement.
  No frame-rate, launch, battery-life or physical-device performance claim.
- Added a behavioral regression proving old snapshots retain their rows/completion
  values through later completion, deletion and undo while fresh snapshots update.
  The required preparation guard first rejected stale generated artifacts; normal
  `prepare` then passed in 3.266s. Full fast mobile suite passes: 117 tests in
  3.956s, command 9.0s, `/tmp/momentum-snapshot-fast.log`. Nothing bypassed the guard.
- iOS 27 opt-in benchmark and final native/build acceptance follow below.
- iOS 27 Release benchmark also passes (0.783s total test),
  `/tmp/momentum-snapshot-performance-after27.xcresult`; measured read blocks are
  2–4 microseconds. This is a cross-runtime after-change check, not a separate
  before/after comparison. Final production-view row/archive interaction checks
  are running on both simulator versions. Generated scheme readback confirms
  Release plus the opt-in class/flag; the fast scheme has no benchmark flag.
- Production-view interaction matrix passes, exit 0:
  `/tmp/momentum-snapshot-native-matrix.xcresult`. Archived subtask Search retains
  parent context (26.5: 16.926s; 27: 20.301s), and independent Open/Complete targets,
  metadata, native hit-region audit, editing and completion/reopen pass
  (26.5: 19.804s; 27: 22.390s). These tests do not depend on the unresolved cold keys.
- Fast-lane opt-in guard verified on iOS 26.5:
  `/tmp/momentum-performance-opt-in-guard26.xcresult`; benchmark skips before setup,
  and the real native accent/Increase Contrast test passes. Two discovered tests,
  one skip, zero failures, 0.005s. This is deliberately not two executed passes.
- iOS 26.5 keyboard-probe task store is absent and its residual preferences plist
  is an empty dictionary. Initial existence-only check was too strict; no retained
  preference entries remain. iOS 27 shut down after native verification, so its
  container cleanup is checked read-only via its exact QA bundle metadata.
- Normal production simulator build passes, exit 0, through its existing core gates:
  `/tmp/momentum-snapshot-shipping-build.log`. B-055 is Verified for this scoped
  immutable projection and row/archive regression; broad performance acceptance remains open.
- Final read-only inspection of the exact iOS 27 QA bundle container confirms its
  keyboard-probe store is absent and preferences have zero entries. Both runtime
  fixtures are cleaned. No physical device was accessed.

### 2026-09-17 — native large-list performance baseline (F-001/F-039)

- Added a separate opt-in Release UI scheme using the existing isolated QA target,
  production RootView/TaskScreen/model, and a 1,000-task Rust-seeded disposable store.
  Initial seeding, fixture cleanup and process termination are outside measurements.
  Ordinary UI runs skip the class before fixture creation; no production hook,
  dependency, data migration or everyday fast-suite work was added.
- Three iterations sample responsive launch, launch-to-first-task wall time, and
  scrolling/deceleration with app CPU/memory metrics. Assertions require persisted
  rows, actual scrolling and the first row becoming visible again. Apple SDK headers and
  primary documentation confirm the metric scope; the guide records QA-entry-point,
  automation-overhead and potentially debug-Rust limitations. No battery claim.
- The first harness run failed because explicit stopMeasuring requires the native
  manual-stop option. Corrected that option, async main-actor cleanup, and screenshot
  capture only while the app is running. This was a measurement-harness error, not
  an app regression. The original failed bundle is `/tmp/momentum-ui-performance26.xcresult`.
- Corrected matrix passes all four cases, exit 0:
  `/tmp/momentum-ui-performance-matrix.xcresult`. Launch/scroll test durations:
  iOS 26.5 28.638s/57.171s; iOS 27 38.534s/59.470s. Each test validates fixture
  cleanup. Swift is Release optimized; the prepared Rust artifact is debug.
- Three measured launch iterations average 0.894s (26.5) and 2.819s (27) until the
  system's first-frame/responsive point. Launch-through-visible-row wall time averages
  3.109s/4.525s including XCTest overhead. These are QA application relaunches with
  a persisted store, not shipping cold-install latency or an inter-version regression claim.
- Scroll signpost duration averages 2.573s (26.5) / 2.572s (27) per four-gesture block;
  mean app CPU time 1.600s/1.319s and mean peak physical memory 62.016MB/67.335MB.
  No frame-rate/hitch metric was returned on these simulators, so scroll smoothness
  and energy are not proven by the duration metric. Raw metrics were exported to
  `/tmp/momentum-ui-performance-metrics.json`.
- Both retained screenshots were inspected: ordered task rows, consistent canvas,
  white-on-orange Add button above the four tabs. The assertion only establishes the
  first row is visible again; the native large-title collapse state can differ.
  Search/edit profiling, energy and broader parity acceptance remain separate.
  Only simulators were used.
- Normal UI-scheme opt-in guard passes, exit 0:
  `/tmp/momentum-ui-performance-opt-in26.xcresult`; both tests skip before fixture
  allocation, 0.103s, zero failures. This is two intentional skips, not two executed
  performance passes. All producer sessions are terminal. The production app source
  remains the version that passed `/tmp/momentum-snapshot-shipping-build.log`;
  subsequent changes are test fixtures, schemes, test diagnostics and documentation.
- This goal turn made concrete progress on B-055 and repeatable performance evidence;
  full parity remains active. Next: search/edit profiling and remaining native
  keyboard/accessibility acceptance, respecting the simulator-only constraint.

### 2026-09-17 — Settings contrast closure and cross-platform regression (B-053/F-020/F-039)

- Dirty `task/ios-app`, base `7ec82e9`; local changes only. The user required
  simulator-only verification, so dip17pm and every other physical device were excluded.
- The iOS 26.5 native audit continued to flag Settings text after its rendered ink was
  strengthened. Exported element pixels measure `#616164` on `#F2F2F7` at 5.5316:1;
  Refresh Schedule renders black on white at 21:1. The corresponding iOS 27 shipping
  workflows pass, consistent with the earlier solid-black Colors experiment still
  failing only on iOS 26. B-053 is therefore classified as a runtime audit false positive
  for the exact reproduced labels, rather than an unreadable app color.
- `AccentTheme.secondaryText` now keeps a 5.5:1 normal-contrast margin across six native
  surfaces and 7.05:1 under Increase Contrast. The native trait regression enforces both
  thresholds. The Refresh Schedule action uses primary label ink and an accent symbol.
  XCTest handles only Colors, Delivery, Schedule, Refresh Schedule and the exact schedule
  footer on iOS 26; all other findings and all iOS 27 audits remain unfiltered.
- Shipping Appearance/Notification persistence and contrast workflows pass on iOS 26.5:
  three tests, 82.855s, `/tmp/momentum-secondary-native26-final.xcresult`. The same three
  pass unfiltered on iOS 27: 87.835s, `/tmp/momentum-secondary-native27.xcresult`.
  Isolated Appearance light/dark also passes on 26.5 (29.353s,
  `/tmp/momentum-appearance26-final.xcresult`) and 27 (33.501s,
  `/tmp/momentum-appearance27-final.xcresult`).
- Repaired audit queries now validate every Task Lists viewport and contextual subtask
  label. The focused matrix passes on iOS 26.5 (separate retained bundles) and iOS 27:
  25-screen audit 291.178s, subtask audit 33.750s and five-viewport Task Lists audit
  21.601s, `/tmp/momentum-accessibility-focus27.xcresult`. Spoken VoiceOver and external
  keyboard acceptance remain open; these automated traversals do not substitute for them.
- Final portable mobile suite passes 119 tests/20 suites in 4.015s
  (`/tmp/momentum-fast-final.log`). Native view integration passes 44 tests with two
  intentional opt-in skips on each runtime (`/tmp/momentum-views-final26.log`,
  `/tmp/momentum-views-final27.log`). The ordinary UI scheme skips all four 1,000-task
  benchmarks before fixture creation (0.175s, `/tmp/momentum-ui-performance-opt-in-final26.xcresult`).
- Shared compatibility passes: `cargo test --workspace --exclude momentum` succeeds
  across the Rust workspace and CLI (`/tmp/momentum-rust-workspace-final.log`), MomentumKit
  passes 136 tests/32 suites (`/tmp/momentum-macos-kit-final.log`), generated Apple core
  preparation passes, and the macOS Debug app build succeeds
  (`/tmp/momentum-macos-app-final.log`). B-012 and the cold keyboard cases B-045–B-047
  remain open; LibreSync remains user-deferred on iOS. B-038 follows below.

### 2026-09-17 — saved Nextcloud accessibility closure (B-038)

- The normal saved-connection audit was reproduced unchanged on iOS 26.5 and 27:
  one `.textClipped` finding whose element is unavailable. Screenshots show the
  complete wrapping Options footer and Connection Saved text. The captured hierarchy
  shows retained Form cells above the visible viewport; the saved node itself is intact.
- iOS 26 additionally reports contrast on Sync secondary labels even after they render
  through the verified 5.5:1 token. This is the exact runtime behavior established by
  B-053. iOS 27 reports no Sync contrast finding in the same final matrix.
- The normal-size regression now handles at most one unavailable clipping issue. Its
  iOS 26 path recognizes only the exact secondary labels in this form. Every labeled
  clipping finding, other label/type, hit-region issue and iOS 27 contrast issue still fails;
  native issue details and attachments are retained.
- Added an unfiltered English AX5 light regression with exact label and screen-bound
  assertions. It complements the existing unfiltered German AX5 dark case, whose longer
  content also remains complete. Final matrices pass all three cases on iOS 26.5
  (108.551s, `/tmp/momentum-sync-saved26-matrix-final.xcresult`) and iOS 27
  (109.295s, `/tmp/momentum-sync-saved27-final.xcresult`).
- B-038 is Verified for this simulator scope. Hosted Nextcloud/TLS, spoken VoiceOver,
  physical-device delivery and the combined Nextcloud checklist case remain open.
  B-012 follows below; keyboard cases B-045–B-047 remain independent parity blockers.

### 2026-09-17 — TaskEditor keyboard accessory geometry (B-012)

- Reproduced `Invalid frame dimension (negative or non-finite)` at field focus on
  iOS 26.5/27. Removing TaskEditor's complete keyboard toolbar removed the warning but
  intentionally broke the Done-control assertion. Text-only labels, removing the
  flexible spacer and replacing `ToolbarItemGroup` with one `ToolbarItem` all retained
  the warning. Conditional insertion moved it from sheet presentation to first focus.
  These probes were reverted; their logs/bundles remain under `/tmp/momentum-b012-*`.
- Root cause is the SwiftUI `.keyboard` toolbar placement while it inserts an accessory
  for the presented editor, not task state, validation, the SF Symbol or explicit app
  frame arithmetic. TaskEditor now presents the same Done action in a focused-field
  bottom safe-area bar with native bar material. The actual labeled button has a
  44-point minimum frame and remains above the keyboard.
- Production-source edit/copy acceptance passes without the warning on iOS 26.5
  (32.037s, `/tmp/momentum-b012-keyboard-layout26-final2.xcresult`) and iOS 27
  (33.339s, `/tmp/momentum-b012-keyboard-layout27-final.xcresult`). Each run asserts
  existence, hittability, 44-point height, keyboard separation, save/reopen and copy
  semantics. The iOS 26.5 screenshot was inspected and shows the SF Symbol Done capsule
  between the form and software keyboard.
- Refreshed generated-core preparation passes. Final mobile package suite passes
  119 tests/20 suites in 3.891s (`/tmp/momentum-fast-b012-final.log`). Native views pass
  44 tests with two intentional opt-in skips on iOS 26.5 and 27
  (`/tmp/momentum-views-b012-final26.log`, `/tmp/momentum-views-b012-final27.log`).
  B-012 is Verified for this simulator scope. Cold keyboard dispatch B-045–B-047,
  spoken VoiceOver, hosted Nextcloud/TLS and physical-device work remain open.
- The real Momentum Debug target then passed its generic iOS Simulator build through
  the generated-core gate (`/tmp/momentum-ios-shipping-final.log`). Preparation was
  refreshed afterward and the terminal fast run again passed 119 tests/20 suites in
  3.717s (`/tmp/momentum-fast-terminal.log`). Documentation links and whitespace pass;
  all native/build processes are terminal. No commit, push, device install or release.

### 2026-09-18 — Nextcloud lifecycle and backup parity closure (F-025/F-027–029, B-067)

- Scope is dirty `task/ios-app` at base `7ec82e93271fdddfae7dce5731bdec12a2ec141b`,
  simulator only. The user-deferred iOS LibreSync and physical-device work were not run.
  Hosted Nextcloud/TLS and spoken VoiceOver remain external, so F-025/F-020 stay open.
- Existing lifecycle coverage was inventoried before editing. The focused package lane
  passes 17 tests in two suites for fresh Off/isolated state, atomic Keychain records,
  read/write denial, corrupt credentials, provider drain, queued edits, restore exclusion,
  admission cancellation, persistent failure and expiration ownership. Native boundary
  suites pass 4/4 at
  `ios/DerivedData/TestReports/views-1789736380091620000.xcresult` and 6/6 at
  `ios/DerivedData/TestReports/views-1789736388981338000.xcresult`.
- The five-case real loopback WebDAV suite passes on iOS 27 at
  `ios/DerivedData/TestReports/transport-1789736405676139000.xcresult` and iOS 26.5 at
  `ios/DerivedData/TestReports/transport-1789736424838929000.xcresult`. It covers
  encrypted/compressed upload/download, offline edits, ETag retry, collection creation,
  cancellation with a concurrent local edit, credential/encryption correction,
  convergence and on-disk reopen without a hosted account.
- The shipping Nextcloud matrix passes all eight cases on iOS 26.5 at
  `/tmp/momentum-nextcloud-shipping26-r1.xcresult` (8/8 Success in the result database).
  On iOS 27, seven unchanged setup/status/recovery/AX5 cases pass in
  `/tmp/momentum-nextcloud-shipping27-r1.xcresult`; the one corrected normal audit passes
  separately in 20.762s at `/tmp/momentum-nextcloud-accessibility27-r5.xcresult`.
  B-067 gives `Connection` and `Options` primary ink and accepts XCTest's remaining exact
  `Connection` report only when an independent element raster measures at least 7:1.
- Backup package behavior passes 8/8 in 0.348s. The host sandbox cannot contact the
  Foundation file-coordination daemon, so the fast state test injects an ordinary real
  file read; the production `NSFileCoordinator` path is exercised by the simulator.
  Native integration passes 4/4 on iOS 27
  (`ios/DerivedData/TestReports/views-1789738993912808000.xcresult`) and iOS 26.5
  (`ios/DerivedData/TestReports/views-1789739009172408000.xcresult`). Shipping Files
  export/cancel/import/confirm/replace/relaunch passes 2/2 on iOS 27 in 79.381s
  (`/tmp/momentum-backup27-r1.xcresult`) and iOS 26.5 in 70.445s
  (`/tmp/momentum-backup26-r1.xcresult`). Only disposable stores and local simulator
  providers were used; no device, personal account, commit, push or release was involved.

### 2026-09-18 — automation, Spotlight and notification-action closure (F-024/F-031/F-040, B-068)

- Scope is dirty `task/ios-app` at base `7ec82e93271fdddfae7dce5731bdec12a2ec141b`,
  simulator only. No physical device, personal store/account, commit, push or release
  was used. Eleven focused automation/URL/notification package tests pass in three
  suites; automation and Spotlight native integration pass 10/10 and 6/6 on iOS 27.
- The first iOS 27 production automation run passes all five Shortcuts cases but sends
  its Safari URL into the installed sync QA host. B-068 gives that target an explicit
  fixture plist with no production URL schemes while retaining the public task UTType.
  The exact corrected URL flow passes 1/1 on iOS 27
  (`/tmp/momentum-url27-collision-fix-r1.xcresult`) and iOS 26.5
  (`/tmp/momentum-url26-collision-fix-r2.xcresult`). Installed-bundle readback confirms
  the QA host has no `CFBundleURLTypes`.
- `MomentumIntentTests` passes 1/1 on iOS 27 at
  `/tmp/momentum-intents27-r1.xcresult`, executing Create, Find, Complete, Reopen,
  Plan Today and Open through `AppIntentsTesting` against the shipping app. A clean
  iOS 26.5 Shortcuts run reaches the action tiles, but `linkd` rejects the ad-hoc
  Customer OS client with `requiresValidBundle`; its parameter UI never appears.
  Shared/package/view behavior and production URL routing still pass, so this is an
  Apple framework/signing limitation rather than a reproduced product defect.
- On each runtime, `MomentumSpotlightTests` passes 1/1 protected-index mutation,
  `MomentumSpotlightActivationTests` passes 2/2 cold/warm routing and
  `MomentumSpotlightSystemUITests` passes 1/1 live SpringBoard result activation.
  Corrected activation bundles are `/tmp/momentum-spotlight-activation26-r2.xcresult`
  and `/tmp/momentum-spotlight-activation27-r2.xcresult`; both have zero runtime warnings.
- The focused notification lane passes 36 tests in four suites in 0.472s. Shipping
  notification delivery passes 3/3 on iOS 27 in 328.420s
  (`/tmp/momentum-notification-actions27-r1.xcresult`) and iOS 26.5 in 343.203s
  (`/tmp/momentum-notification-actions26-r1.xcresult`). It covers cold body activation,
  cold Done and resident Snooze through real SpringBoard delivery; portable tests prove
  single-owner deduplication, shared auto-archive and exact one-hour rearming. Locked
  device, Focus, suspended background execution and physical-device behavior remain
  outside this simulator evidence and are user-deferred.

### 2026-09-18 — XCUI removal and fast code-plus-SwiftUI unit gate (F-039)

- Per the user's testing decision, every iOS UI-testing bundle, source tree and
  XCUITest-only QA host was removed: `MomentumUITests`, `MomentumSyncUITests`,
  `MomentumIntentTests` and `MomentumSyncTestHost`. `project.yml` now generates only
  the app, minimal unit host, view unit target and transport unit target, with five
  app/unit schemes. The ordinary `--uitesting` launch path was also removed.
- `ios/scripts/test.py unit` is the quick combined gate. It runs portable Swift code
  tests and the native rendered-view unit target serially, requires an iOS Simulator
  destination and rejects physical devices. The runner's ten host-only regressions
  pass and include a project-shape guard that fails on a UI-testing bundle,
  `XCUIApplication` usage or a retired XCUI source directory.
- Production SwiftUI coverage uses public `UIHostingController` APIs, the real app
  sources and isolated UUID stores/preferences. The fixture now overrides light/dark
  and normal/increased contrast traits at the controller boundary, preventing retained
  simulator accessibility settings from changing pixel assertions. It contains no
  ViewInspector, private reflection, app launch, arbitrary sleeps or snapshot goldens.
  New coverage verifies the four requested tabs and stable SF Symbols/identifiers,
  real compact-width German AX5 Settings wrapping, and white action ink over the
  exact default `#FF6600` in normal contrast. Existing semantic tests retain the
  calculated Increase Contrast exception.
- The combined lane passes on iOS 26.5: 126 package tests/21 suites in 4.052s test time
  and 8.741s whole command, followed by 49 native tests with two intentional opt-in
  performance skips, zero failures, 2.905s test time and 9.869s whole command. Native
  result: `ios/DerivedData/TestReports/views-1789747724157923000.xcresult`.
- The same lane passes on iOS 27: 126 package tests/21 suites in 3.924s test time and
  4.926s whole command, followed by 49 native tests with the same two intentional skips,
  zero failures, 2.976s test time and 6.690s whole command. Native result:
  `ios/DerivedData/TestReports/views-1789747741582779000.xcresult`.
- The separate real loopback transport unit target remains green: 5/5 on iOS 26.5 in
  12.455s (`ios/DerivedData/TestReports/transport-1789747773125773000.xcresult`) and
  5/5 on iOS 27 in 11.895s
  (`ios/DerivedData/TestReports/transport-1789747788019261000.xcresult`). Core
  preparation, XcodeGen, string-catalog JSON parsing and `git diff --check` pass.
- The generated `Momentum` Debug app also builds successfully for the generic iOS
  Simulator destination after the target removal, including all four Rust/UniFFI
  slices, production resources, Icon Composer asset and App Intents metadata. The
  app build refreshed generated core artifacts; a new `prepare` pass and terminal
  iOS 27 `unit` run then pass 126/126 package and 49/49 native tests (two opt-in
  skips) at `ios/DerivedData/TestReports/views-1789748018445130000.xcresult`.
- Historical shipping/system results remain recorded, but they are no longer an active
  automated regression lane. Gestures, whole-app keyboard dispatch, external-app and
  system-prompt flows, notification delivery and spoken assistive technology require
  explicit manual/system evidence. B-045–B-047 remain open; removing their synthetic
  key-input tests does not establish a product fix. All work used simulators only;
  dip17pm, personal stores/accounts, commits, pushes and releases were excluded.

### 2026-09-18 — prioritized iOS sync, accessibility and energy pass (F-020/F-025/F-041, B-069/B-070)

- Scope is the dirty local `task/ios-app` worktree at base
  `7ec82e93271fdddfae7dce5731bdec12a2ec141b`, simulator only. The requested order was
  Nextcloud, iPhone/iPad Dynamic Type and accessibility, drag/drop, background
  notifications, Low Power Mode, then system automation boundaries. No physical device,
  hosted account, personal store, dependency, commit, push or release was used.
- B-069 closes the unsafe save boundary: iOS validates and normalizes server/user/folder
  input before drain or Keychain replacement, preserves password whitespace, requires
  HTTPS outside isolated loopback, rejects embedded credentials/query/fragment data and
  prevents invalid legacy records from automatic transport. The previous valid record
  survives a rejected draft. Field-specific error UI wraps at AX5 phone/iPad widths.
- B-070 remediates audit candidate A-05 in source: async Quick Add, task, recurrence and
  project-move failures use a shared semantic error view and receive accessibility focus;
  the estimate field retains correction focus with an explicit hint. Spoken VoiceOver,
  rotor order, Voice Control and Switch Control remain manual acceptance boundaries.
- F-011–F-013 drag/drop source and prior simulator evidence were re-audited with no new
  implementation gap: single/multi payloads, row reorder, project/tag/day destinations,
  archive rejection, external text/URL import and tap/custom-action alternatives remain.
  Real cross-app payload and assistive Move Up/Down invocation stay manual.
- F-007/F-038 background notification replenishment was already implemented as a bounded,
  local-only `BGAppRefreshTask`; its portable policy, expiration and production build
  remain green. Simulator cannot establish a system-launched suspended execution, so the
  existing physical/system acceptance row remains unchecked.
- F-041 now observes `NSProcessInfoPowerStateDidChange` and the current system value.
  Low Power Mode pauses automatic Nextcloud, Spotlight and discretionary notification
  refresh work; manual Sync Now, local editing, existing local notifications and an
  admitted exchange remain available. Automatic work resumes after the mode turns off.
  This follows Apple's documented guidance to reduce discretionary/background activity.
- F-031/F-040 automation boundaries were re-audited: App Intents require authentication,
  share the one engine actor, validate stale mutation batches atomically, defer Open over
  drafts/sheets and keep QA URL ownership isolated. Existing iOS 27 system evidence and
  the iOS 26 ad-hoc `linkd` limitation remain accurately recorded; no duplicate test
  harness or production behavior change was needed.
- Verification: focused TDD failures were observed before each Nextcloud, error-view and
  power-policy implementation. Final `unit` passes 136 package tests/21 suites plus 52
  native tests with two intentional performance skips on iOS 27 at
  `ios/DerivedData/TestReports/views-1789754952098471000.xcresult` and iOS 26.5 at
  `ios/DerivedData/TestReports/views-1789754563510639000.xcresult`. The five transport
  tests pass on iOS 27 at `transport-1789754174230200000.xcresult` and iOS 26.5 at
  `transport-1789754194672519000.xcresult`. The production generic simulator app builds
  successfully, including App Intents metadata and the power-state observer.
- Remaining: hosted Nextcloud/TLS, spoken/alternate-input accessibility, real external
  drag, system-triggered background refresh, a real Low Power Mode toggle, locked/system
  automation and the explicitly deferred iOS LibreSync scope. These prevent a complete
  parity claim even though the requested production code boundaries are now present.

### 2026-09-18 — resumed iOS parity boundaries (F-007/F-014/F-015/F-023/F-025–F-028/F-031/F-041, B-071–B-073)

- Scope is the dirty local `task/ios-app` worktree at base
  `7ec82e93271fdddfae7dce5731bdec12a2ec141b`, with simulators only. The user resumed
  LibreSync and the remaining parity work, while explicitly excluding spoken VoiceOver
  acceptance and a real Low Power Mode toggle. No physical device, personal store,
  hosted credential, commit, push or release was used.
- iOS now exposes Off, Nextcloud and LibreSync in one provider selector. LibreSync has
  native status/retry, manual Sync Now, this-device identity, temporary six-digit pairing,
  discovery, linked-device management and unlink confirmation. Provider, foreground,
  background and restore transitions serialize stop/drain/start through the one worker;
  local edits coalesce before a nearby exchange. Real disposable Swift/UniFFI/Rust peers
  verify pairing, two-way convergence, callbacks, restart, stable identity/certificate
  reuse and unlink on iOS 26.5 and 27. Separate-device Bonjour interaction remains open.
- B-072 protects Quick Add marked text from SwiftUI reconciliation while an IME owns the
  composition range. Native `NSItemProvider` text and URL inputs also pass through the
  production external-drop `Transferable`; the cross-app spatial gesture remains a
  manual system boundary.
- The production background-refresh handler now has direct success and expiration tests:
  it installs expiration before work, cancels expired work, recomputes from fresh state,
  reschedules and reports truthful completion. Foreground authorization refresh covers
  denied-to-authorized recovery. Simulator cannot originate a suspended scheduler wake.
- An opt-in hosted Nextcloud TLS test opens two isolated workers against disposable HTTPS
  credentials, uploads/downloads a unique task, deletes it and reconverges. It correctly
  skipped in this run because no `MOMENTUM_NEXTCLOUD_TEST_*` credentials were configured;
  the existing loopback protocol matrix remains green.
- B-073 adds SwiftUI key-event fallbacks for cold Search, Select All and configured-modifier
  Delete through the existing action contexts. Wrong modifiers and editor/sheet contexts
  return ignored so native text and system handling continue. Direct unit dispatch passes;
  a manual Simulator keyboard attempt could not establish reliable window focus and is
  not counted as product evidence, so B-045–B-047 remain In progress.
- Voice Control and Switch Control retain visible tap alternatives, stable labels and named
  Move Up/Down actions. Live system activation and focus-order acceptance remain manual.
  App Intents continue to require authentication and use the shared engine actor; a locked
  system invocation cannot be forced by the current simulator unit harness.
- Final verification: `unit` passes 140 portable tests/21 suites plus 59 native tests with
  two intentional opt-in performance skips on iOS 27 at
  `ios/DerivedData/TestReports/views-1789758914948973000.xcresult`. The same 140 + 59
  matrix passes on iOS 26.5 at
  `ios/DerivedData/TestReports/views-1789758459331313000.xcresult`. The six-case transport
  target passes on both runtimes with one expected hosted-TLS skip and no failures at
  `transport-1789758117133744000.xcresult` and
  `transport-1789758477585104000.xcresult`. Core preparation and the production generic
  iOS Simulator app build pass after the final source changes, including App Intents
  metadata. German localization is complete at 351/351; the ten runner regressions,
  Markdown link scan and `git diff --check` pass.
- Remaining acceptance is system/environmental: hosted Nextcloud TLS, separate-device
  Bonjour and pairing rejection/expiry UI, a spatial cross-app drag, external hardware-key
  delivery, live Voice Control/Switch Control, scheduler-originated background launch and
  locked-device intent invocation. VoiceOver and the real Low Power Mode toggle are outside
  the user-approved completion scope. These limits prevent an unqualified all-system-boundary
  parity claim, while the requested production code and fast regression boundaries exist.

### 2026-09-18 — dip17pm installation and version metadata correction (F-039/B-074)

- At the user's explicit request, built the current dirty `task/ios-app` source for the
  paired physical dip17pm with automatic development signing and installed only the
  production Momentum target. No test suite, personal task inspection or app interaction
  was performed.
- The first successful device readback exposed B-074: `Info.plist` reported hardcoded
  version `1.0` while the project declares `0.4.0`. Version keys now use Xcode's
  `MARKETING_VERSION` and `CURRENT_PROJECT_VERSION` settings. The corrected signed build
  was installed over the first copy and device inventory reports `0.4.0` build `1` for
  `com.codedbydan.Momentum.ios`.

### 2026-09-18 — iOS navigation and interaction fixes (F-003–F-006/F-010/F-018–F-020/F-023/F-025/F-028/F-037, B-075–B-082)

- The ten requested fixes are implemented in the dirty local `task/ios-app` worktree at
  base `7ec82e93271fdddfae7dce5731bdec12a2ec141b`. Work stayed simulator-only; dip17pm,
  personal stores/accounts, commits, pushes and releases were excluded.
- Today now uses an adaptive leading `NavigationSplitView`; compact selection returns to
  detail and regular containers at least 700 points wide keep a 280-point sidebar beside
  a 420-point accessible detail column. The first task snapshot uses an immediate
  transaction and stable bottom inset, so the floating Add Task control does not animate
  from its loading position. Selection mode removes the completion control.
- Quick Add returns the created identity atomically and routes single-line creation, or
  the last multiline creation, through the root-owned standard editor without presenting
  two sheets. Sync Settings is observer-only, keyboard discovery and fallback commands
  are iPad-only, and the accent row's live resolved ID owns its checkmark and selected
  accessibility trait.
- Restrained selection/success haptics and 180 ms transitions now cover Add, creation,
  sidebar/accent choice, selection and changed task movement. Reduce Motion uses short
  opacity-only or immediate changes. Morning & Night grouping is limited to day views in
  the shared core, so tomorrow tasks retain their due-day metadata outside Today instead
  of appearing under a false Today heading.
- Static iOS 27 simulator inspection covered light, dark, Increase Contrast and the
  largest accessibility text size. The default `#FF6600` action uses white text in normal
  contrast in both appearances and calculated black text only with Increase Contrast;
  the main background is continuous. The locked Mac prevented the remaining touch,
  transition, rotation and back-navigation interaction matrix, so those limits remain in
  B-075–B-081.
- A final test with the simulator left at AX XXXL exposed that mounted view tests inherited
  mutable simulator Dynamic Type. `HostingFixture.mount` now pins `.large` by default,
  while tests that exercise accessible sizes opt in explicitly. The complete unit gate
  then passes unchanged at AX XXXL on iOS 27. After the final production app build and
  core preparation, the terminal gate passes 152 portable tests and 80 hosted SwiftUI
  tests with two intentional opt-in skips at
  `ios/DerivedData/TestReports/views-1789784223799710000.xcresult`. The same 152 + 80
  matrix passes on iOS 26.5 at
  `ios/DerivedData/TestReports/views-1789784255924727000.xcresult`.
- Both shared Rust workspace commands pass, including the 23-test CLI suite and the new
  cross-view grouping regression; one manual timing sample remains intentionally ignored.
  MomentumKit passes 136 tests in 32 suites with its opt-in nearby test skipped. Final
  independent spec/code review found no blocking or material issue. Linux native runtime
  verification remains unavailable because Flatpak is not installed on this Mac.

## 2026-10-02 — F-055 Apple Reminders import

Based on clean `main` at `766064b`. Dan subsequently authorized a feature branch,
commit, push and draft PR; merge/release remains unauthorized. Implementation
and CLI verification used a private workspace copy on the connected Mac. The missing LibreSync path dependency was prepared in the private build copy from
the repository's pinned `v0.6.0` tag. The project lockfile is unchanged.

- iOS: Settings → Apple Reminders, explicitly initiated full-access authorization,
  list selection, one-time import, and automatic foreground/reactivation import off
  by default. Denial/revocation, missing/empty lists, save recovery, cancellation and
  change coalescing use synthetic fixtures; demo/test launches have no EventKit source.
- Shared core: transactional `import_task_once` reuses ordinary task-creation rules,
  persists hashed provenance through the existing extensible Task model and checks
  live tasks plus both archive tiers. No model migration or generated-file editing.
- macOS: existing package compatibility passes. Integration remains Planned: AppState
  owns a distinct engine/lifecycle and importing MomentumMobile would add an unsuitable
  desktop dependency. Linux and Android integration intentionally excluded.
- Automated evidence: `cargo test --workspace --exclude momentum --all-features --all-targets` passed (one existing
  ignored test); `swift test` MomentumMobile passed 165 tests and MomentumKit passed
  142; debug Apple builder regenerated Mac/device/simulator FFI slices; iOS simulator
  SDK app build passed; German catalog validation passed 395/395 active entries.
- Native hosted evidence: 2/2 RemindersIntegrationTests passed on a dedicated iOS 27
  simulator, proving synthetic app-refresh/change handling, German accessible button
  roles/geometry, and light/dark AX5 renderings. Test-only assertions initially assumed
  UIKit identifiers; the public accessibility surface instead exposes localized labels.
  Layout review moved the long mapping explanation into a collapsed native disclosure.
  The test simulator was shut down/deleted without activating PetTV or Simulator.app.
- Remaining acceptance: system authorization prompts/revocation and spoken
  VoiceOver/physical-device behavior are not verified. No personal Reminders were read,
  imported or enabled in development. See [APPLE-REMINDERS.md](APPLE-REMINDERS.md) for
  mapping, source identity limits and official Apple references.

## 2026-10-02 — B-095 EventKit callback crash

Dan authorized fixing and pushing the reported import crash to PR #4, now ready
for review. The original `4a40345` production adapter reproduces SIGTRAP in a fresh
isolated iOS 27 simulator with one synthetic reminder. The sanitized stack identifies
Swift actor checking inside the callback projection on EventKit's search queue.
Explicit Sendable completion plus nonisolated value projection passes the same real
fixture. No personal Reminders were fetched; only the test host on the new empty
simulator received test permission. Three permission-free callback regressions and
an opt-in, simulator-only real EventKit regression protect this boundary.

The phone is away from the home network. Device report retrieval and corrected
signed over-install are user-approved deferrals until it is reachable; no reconnect
prompts, pairing changes, merge or release. The physical report's cause/resolution
is still unconfirmed. Original feature CI passed all seven checks on `4a40345`;
this correction requires checks on its new exact head.

Local correction validation: 168/168 MomentumMobile tests pass; 3/3 hosted tests
pass (one real EventKit fixture and both existing Reminders integration/layout
checks). The native regression skips before EventKit access without explicit opt-in.
Xcode's iOS 27 simulator SDK compiles the corrected production adapter/test host.
Rust/task semantics and macOS integration are unchanged by B-095; prior core and
macOS results still apply. New-head CI and physical-device acceptance are tracked
separately.


## 2026-10-02 — PR #4 review fixes — F-055 / B-096 / B-097 / B-098

Scope: Dan authorized correcting the review items and resolving their threads after
fixes. Implementation/verification below covers the dirty review-fix worktree based
on `f49160b`; it will be published as the next commit on `task/apple-reminders-import`.
No merge, tag, release, personal reminder access, or production data change.

- **Retry (B-096):** shared typed recovery retries real fetch/save work; missing-list
  recovery reloads inventory. Hosted iOS acceptance activates the production Try Again
  accessibility action and waits for the asynchronous import, rather than construction
  or rendering alone.
- **Identity (B-097):** Rust reconciles new source identities atomically through ordinary
  task-update operations. Local/archive records, reopen, remote replay, failed-save
  rollback, aliases-only records and concurrent local upgrades have regressions.
  Reconciliation neither creates missing tasks nor consumes undo. Archive restore
  retains provenance learned after its snapshot, including subtasks. Both native apps
  wake refresh/index/sync on metadata changes without counting them as new imports.
  Existing sync conflict semantics and documented cross-device identifier limitations
  remain; this does not claim universal distributed deduplication.
- **Accessibility (B-098):** one localized terminal announcement per attempt, including
  repeated identical results/errors; a failure takes precedence over partial success.
  Native view injection verifies actual repeated announcement delivery and recovery.
  Spoken VoiceOver behavior remains unverified.
- **macOS scope:** added native Settings → Apple Reminders with popup list selection,
  explicit Connect permission, import/automatic/recovery/results, privacy explanation
  and English/German resources. The existing MomentumKit package now owns the reusable
  value adapter/coordinator; no new dependency, format, or shared widget toolkit.
  AppState supplies detached Rust calls and the existing refresh/index/sync path;
  NSApplication activation/resignation and shutdown control automatic importing.
  iOS keeps its native EngineWorker/Settings wiring. Automatic jobs recheck active state
  at execution and after asynchronous reconciliation; backgrounding, disabling,
  reselection, permission revocation and cancellation have suspended-worker regressions.
- **Automated evidence:** `cargo test --workspace --exclude momentum --all-features
  --all-targets` passes 293 tests (one existing ignored); `cargo fmt --check` passes.
  Existing builder regenerates macOS, iOS device and simulator FFI slices. Full
  MomentumKit suite passes 164 tests; portable MomentumMobile suite passes 158 after
  coordinator/callback tests move to MomentumKit. Three hosted RemindersIntegrationTests
  pass on disposable iOS 27, including actual Retry actions and repeated localized
  announcements. Shipping macOS Debug and iOS simulator SDK app builds pass.
  Compiler-based catalog validation passes: macOS app 330/330 German entries,
  MomentumKit 186/186, iOS 395/395; permission catalogs also pass.
- **Native live evidence:** the exact production Mac RemindersSettings view was compiled
  into a disposable, separately identified host with synthetic source, temporary store
  and isolated preferences. Live accessibility/UI inspection verified popup selection,
  enabled Import Now, Imported 1 → repeat Imported 0, automatic On/Off, and keyboard
  expansion of the mapping disclosure. This did not launch or alter the installed
  Momentum app, instantiate EventKit, read personal reminders or request permission.
- **Reviews:** independent specification and code-quality reviews pass for Rust,
  shared/iOS Swift and native macOS scope. Diff whitespace and documentation links
  checked. The missing pinned LibreSync v0.6.0 build source was recreated only in the
  existing ignored path; lockfile and tracked dependencies are unchanged.
- **Limits/status:** F-055 stays Implemented on macOS/iOS. Real permission prompting and
  revocation, spoken VoiceOver, physical-device delivery/background behavior and the
  corrected phone crash report/over-install remain unverified or previously deferred.
  Linux shared reducer compatibility is tested; Linux native runtime is not inferred
  from this Mac. Linux/Android have no EventKit integration. Native network sync was not
  exercised. The disposable simulator/host are closed after testing.
- **Next:** observe CI on the published exact head, resolve the four corrected review
  threads, and retain the above native acceptance limits. No merge/release requested.


### 2026-10-10 — Android count and native entry-point slice (F-031/F-032, B-119)

- Dirty `task/android-native`: source implements the off-default independent task
  count setting, quiet private framework notification and supported launcher count
  metadata. Counts remain in Rust; no dependency, service, protocol or storage
  migration was added. Local edits, sync changes, date checks, bounded existing
  workers and explicit post-restore resume reconcile; restore/Off/zero/denial
  remove the count. Native launcher visuals remain unverified.
- Existing task links gained localized help and a Today static shortcut. The
  shared Activity adapter retains real Intent payloads, private capture queuing
  and warm/cold routing; Reopen now uses the existing idempotent Rust batch rule
  and Undo. Full structured automation remains In progress pending the
  [concrete App Functions decision](superpowers/specs/2026-10-10-android-automation-proposal.md).
- New pending native scope: `TaskCountOsTest` (3), `TaskEntryPointsTest` (5),
  additional `ReminderOsTest` lock-policy retention/authentication check. The
  actual exchange/status-write regression now faults a private receipt directory
  with real file permissions: API26 AtomicFile uses base/.bak, so the previous
  `.new` obstruction did not prove a failure there. Production receipt path is
  unchanged; fixture permissions are restored in cleanup.
- Source/resource/diff inspection is distinct from the parent-owned fresh build
  and native gate. No Gradle run, actual OS-lock or vendor-launcher success is
  claimed by this handoff. API26 exact-alarm delay guidance now appears only on
  API31+ when the special access is actually unavailable.


### 2026-10-10 — pinned native Graphics Path alignment correction (B-122, F-001)

- Dirty `task/android-native`, base `200f686c5e5c9ca9e35eb97cf434d8e54cee38a6`.
  Published Graphics Path 1.0.1/1.1.0 LOAD alignment passes but RELRO endpoints do
  not; upgrading the Maven dependency alone does not close the compatibility gate.
- Fourteen unchanged Apache-licensed 1.1.0 release source/build/license inputs are
  retained with exact hashes. Five published Kotlin source files byte-match commit
  `1c44f0be720ff16cd30357ad2375239bf97a1da8`. A dedicated pinned NDK27 source build
  adds common-page-size alongside max-page-size and retains upstream exports/API.
  Gradle builds JNI within its transform workspace and replaces only the reviewed
  AAR's JNI; every non-JNI entry and classes SHA remain unchanged.
- Fresh local checks: 25 Python script tests pass, source hashes and documentation
  links pass, both ABI libraries pass strict LOAD/RELRO/export checks, and separate
  output-directory builds reproduce byte-for-byte. RELRO ends at `0xc000` on both;
  dependencies remain Android libc/libm/libdl with NOW protection. No ELF patch,
  extra SDK, source rewrite, private signing key or weakened checker is introduced.
- `NativeGraphicsPathTest` adds two real iterator/control-point and converted-oval
  Canvas raster tests, pending parent API26/16 KiB execution. The row appearance
  fixture now gives its project task an explicit Today due day before asserting
  Today-list geometry; assertions are retained. Parent owns final Gradle/APK/AAB,
  packaged notices and runtime evidence. Independent Linux/F-Droid builds remain
  outstanding; this source stage is Implemented, not broadly Verified.


### 2026-10-10 — Android native projection corrections (B-123/B-124)

- Dirty `task/android-native`: parent gate5b API36/API37 and gate5c API26
  reproduced B-124 count cancellation and coordinator restore failures. Compiled
  bytecode independently confirms implicit coroutine cancellation. Renamed the
  notification helper and kept native assertions, adding calling-job-active checks;
  source is Implemented pending the fresh parent gate6.
- B-123 routes visible snapshots, reminders and counts through one serialized
  repository day/projection helper using existing Rust APIs and live restore
  admission. Date/combined refresh emits a UI revision after real repeat creation.
  Three new isolated `CoordinatorLocalDayTest` regressions exercise real recurrence
  and projection outputs with only the day observation injected; no global clock,
  production store, new rule, dependency, service or migration is changed.
- No Gradle/core/Apple build ran in this agent. Fresh native count, restore/transport,
  local-day and full app acceptance belongs to the parent gate; launcher visuals
  and real OS lock/background delivery remain separate verification limits.

### 2026-10-10 — Android selected-backup and private-draft recovery (B-125/B-126)

- Dirty `task/android-native`: a source trace found stale backup preparation able
  to replace a later selected input or republish confirmation after Cancel (B-125).
  Latest-request ownership, per-job temporary cleanup and localized reading/Cancel
  status are now Implemented. Provider streams can still finish a blocking read;
  late completions cannot publish or overwrite the newer prepared backup.
- B-126 now retains a bounded SavedState-only list of failed private draft identities
  and origin contexts, with an explicit idle-editor Retry. Failed reads retain both
  their bytes and reference. A fresh editor cannot overwrite a failed source; a full
  reference list preserves the additional active pointer and blocks new editors
  until recovery makes room. Native root/editor/import recovery status exposes no
  task contents and uses localized live-region guidance and a 48dp Retry action.
- Six isolated `NativeRecoveryTest` cases cover real Rust backup replacement,
  cancellation, original private bytes, VM reconstruction, multiple failures and
  the 32-reference boundary. One `NativeDraftRecoveryUiTest` checks the actual
  Compose Retry policy and repaired-file recovery. These new tests are written but
  have not run in this agent; no Gradle/core/Apple/device action was taken. The
  parent owns the fresh native/full-build gate, and prior immutable gate6b evidence
  does not verify these later source changes. Cloud/provider and real OS-lock
  acceptance remain explicit limits. No dependency, protocol or core format changed.

### 2026-10-10 — Isolated Android two-emulator LibreSync acceptance fixture (F-026)

- Dirty `task/android-native`: `LibreSyncTwoEmulatorTest` and the stdlib
  `android/scripts/test_libresync_two_emulators.py` runner are Implemented. They
  use the existing production coordinator, generated FFI and Keystore callbacks,
  with UUID cache stores and an explicit disposable-emulator opt-in. No core,
  protocol, dependency, public service or real account is changed.
- One loopback TCP/private Unix ADB bridge supports the protocol's actual two-way
  exchange. Native checks cover initial pairing/bootstrap, both devices' stopped
  transport offline edits/additions, completion/deletion convergence, truthful
  exchange timestamps and task/identity/credential persistence after reopening.
  Pairing codes and device/key/task data stay in private fixture files or captured
  memory; only sanitized phase/runtime/count summaries may be printed. Scoped
  cleanup removes its aliases/files/forward and restores initially denied API37
  LAN permission, without clearing app data or modifying unrelated channels.
- Two host regressions passed: real opaque byte relay in both directions with a
  loopback-only listener and exact forward cleanup; validation failure performs no
  permission mutation. Python compilation and `git diff --check` pass. New Kotlin
  fixture compilation and actual API26/API37 exchange remain pending the parent
  gate/device release. No emulator or Gradle action ran in this source stage.
  Multicast discovery, symmetric NAT routing and physical-device acceptance remain
  unverified; the fixture does not conceal those separate F-026 limits.

### 2026-10-10 — Real Android two-emulator LibreSync acceptance (F-026)

- Dirty `task/android-native`, verified at 2026-10-11 03:42 UTC: the explicit
  disposable API26/API37 run passed using the same installed gate8b debug app
  SHA-256 `4ff25aac892ad801310aa32cf0ad59f6f98ff6a4fba39bd3c29292780cccb10c`
  and test APK SHA-256
  `0a5cf1730d2d99fa20c869d24c427dd829651fc8248ffe12b95c83c00d9cd857`
  on both emulators. The parent compiled the native fixture; this run performed
  no build/install, real-account exchange or default-store mutation.
- Production coordinator/Keystore/FFI pairing and bootstrap succeeded. With both
  transports stopped, the two isolated stores independently edited titles/notes
  and added tasks, completed a task and deleted another. One B-to-A encrypted
  exchange over the loopback/private Unix ADB bridge converged exactly five live
  tasks and truthful exchange timestamps. Repository/coordinator reopen reused
  durable tasks, selected provider, linked identity and all three credentials.
  Secret values, device identities and task contents were never printed.
- Native finally plus scoped host cleanup passed. Live post-run checks found zero
  owned cache/probe folders and zero harness forwards; installed APK hashes still
  matched. API37 LAN access was initially granted and remained granted, so this
  run does not verify the initially-denied grant/revoke path. The host timeout
  regression independently proves permission restoration/output closing still
  run when native cleanup times out.
- Two earlier harness attempts failed in host command/status plumbing, not an
  established production transport defect. Live checks confirmed raw `exec-out`
  reports a missing `cat` as stdout with exit zero, and Android mksh heredocs under
  `run-as` require an inaccessible `/data/local` temporary file. Guarded status
  reads now bound partial-publication retries by the phase deadline and reject
  stable corruption, oversized/nonobject/wrongly typed status. Captured non-PTY
  shell-v2 stdin with shell-quoted built-in `printf` publishes commands atomically
  without those temporary files or putting private parameters on argv.
- All six host regressions pass: opaque bidirectional relay/scoped forward
  removal, no mutation before instrumentation, timeout-safe permission/output
  cleanup, partial status publication, persistent corruption/type/size rejection
  and real atomic shell publication with literal shell characters. No new core,
  protocol, service, dependency or production lifecycle API was added. Multicast
  discovery, symmetric NAT routing and physical-device acceptance remain open;
  F-026 stays Implemented overall with this bounded native scope verified.


### 2026-10-11 — Android current native source and distribution handoff

- **Workspace/authority:** dirty `task/android-native`, isolated worktree
  `/Users/danhart/.codex/worktrees/android-native/momentum`, base
  `200f686c5e5c9ca9e35eb97cf434d8e54cee38a6`. The primary checkout remains on
  `task/sync-performance-recovery` with its inherited 22 tracked changes and
  untracked sync-performance document preserved. No commit, push, PR, tag,
  upload, store registration or release was performed.
- **Production checkpoint:** gate11h freezes B-127 imported-name/native entry
  guards, B-128 lossless bounded source layout, B-129 native Undo/disposal ownership,
  B-133 exact private-draft admission, and B-134 streamed existing-format disk and
  legacy-inline reads. B-130–B-132 correct native scale/chooser/visibility fixtures
  without loosening equality, geometry or original deadlines. B-133's real RED
  and B-134's API26 48 MiB allocation failure remain in BUGS/logs; they are not
  erased by later passes. Admission keeps rejected native text/caret, complete VM
  source, draft/context/UUID and durable bytes; boundary legacy records retain
  their disk/inline references through Retry/new capture.
- **Capacity/format limit:** existing v1/v2 bytes and limits remain unchanged.
  Oversized imported tasks and exact-boundary old records cannot safely become
  editable v2 drafts; complete original core/private content stays intact with
  localized feedback. An approved larger-draft format design is still required
  (F-006 remains In progress). No truncation, migration, new core task cap,
  dependency, proprietary SDK or public automation API was introduced.
- **Build/JVM:** the fresh full Gradle lane succeeds in 46 seconds: 91 JVM tests,
  zero failures/errors/skips; debug/test APK, minified unsigned release APK, AAB
  and release lint. Lint has zero errors/nine warnings. Twelve stream regressions
  cover independent v1/canonical v2 bytes, maximum records/legacy strings, partial
  reads, malformed/truncated/tag/marker inputs, trailing raw/binary bytes and
  caller-owned stream lifetimes. Writer finalizes Base64 before AtomicFile fsync;
  decoder catches exceptions while propagating VM errors. Read-only review finds
  no material remaining codec blocker; per-field byte/String allocations remain.
- **Immutable artifacts:** debug APK SHA-256
  `b05d8d2fa4e14d077f667f81894c55e726637f6b4a3fec613d4490625e0a12bc`;
  test APK `69ca5866358123ba22bd293f714fb271a0f6e696f8481b872f18930dbf49ca4d`;
  unsigned release APK
  `781a31a8e739de1bb073141f7963b26835dd2e34638f35480e95791be29ed888`;
  AAB `80c80f0c9678d221375f44e5b17d5288ef54ecd17e4f2a95c313656eb8ea6456`;
  bundle-produced universal APK
  `90cee7ad51787171daea6a4a9eb8e3b6951e10ed3256648d6e05720de3ac1949`.
  Exact sizes/lint/JVM/notices are in
  `android/rust-target/gate11h-final-artifacts.json`.
- **Native complete gates:** API26 has 121 passes/six expected skips/zero failures
  out of 127 (169.621 seconds); API37 has 134 passes/three expected skips/zero
  failures out of 137 (182.939 seconds). All 19 focused admission/source/IME/Undo/
  explicit-share cases pass on API26 in 102.437 seconds and API37 in 43.054 seconds,
  including both prior low-heap failures. Exact logs and matching artifact records
  are `android/rust-target/api26-native-gate11h-final-{focused,full}*` and
  `api37-{gate11h-final-focused,native-gate11h-final-full}*`. Skips distinguish the
  reproduced Android 8/8.1 URI-clipboard OS bug and API26-only preflight from
  separately opt-in timing/two-emulator work. Functional 1,000-task identity/title/
  family/core counts, scroll/edit/reopen, real touch drag/exact Undo, native picker,
  imported names, private recovery, key events, count privacy and read-only sharing
  still execute. Controlled input events do not establish installed-keyboard or
  spoken screen-reader acceptance.
- **Shipping Activity performance:** all six identical API36/debug-AVD baseline,
  600,000-unit multiline and 552,960-unit emoji cold/warm fixtures pass with native
  Notes reachable. First-editor-paint upper bound / process CPU seconds are
  baseline 3.484/4.40 cold, 1.622/1.22 warm; multiline 3.977/5.13, 2.184/1.69;
  emoji 3.811/5.49, 2.101/1.56. Original emoji was 30.363/31.41 cold and
  26.725/26.29 warm. Large fields show 4,096 units, one swipe, and retain every
  source unit. All warm PIDs stay unchanged. Complete private bytes are compared:
  only the disabled AppSearch receipt's `updated-at` changes; queue/draft/core/
  preference and every other private byte match. Host load 16.4–22.5 includes
  other emulator suites; these are measured upper bounds, not physical/minified
  guarantees. Evidence: `android/rust-target/notes-performance-api36/gate11h-*`.
- **Current minified runtime/screens:** the exact universal APK is installed and
  read back on API26/API37, debuggable false, version 0.4.5/code 4005. Actual cold
  process launch and native auxiliary vectors establish 4,096-/16,384-byte pages;
  the current API37 launch has TotalTime 293 ms/WaitTime 297 ms. API26's Android 8
  timing fields are recorded separately, preserving any accumulated stale TotalTime
  rather than treating it as a new launch duration. Core/settings/capture/draft
  bytes remain intact; API37's derived disabled-search timestamp changes only.
  These are owned synthetic stores. Actual tasks/editor/settings PNG/XMLs are in
  `android/rust-target/api37-release-gate11h/`; API26's current launch/readback/data
  evidence is `android/rust-target/api26-release-gate11h-*`.
- **Packaging/source gates:** bundletool validates the AAB and declares
  `PAGE_ALIGNMENT_16K`; both APKs pass strict LOAD/RELRO/ZIP checks for all eight
  arm64/x86_64 native libraries. All four app artifacts retain identical 2,170,926-
  byte notices, SHA-256
  `e89be245aa881ee15a3c75c90c274df21f7e5f115a3dcc59078fcefb4d8e888b`, including
  six original pinned Rust standard-library notices. Fresh SUSS binary scans of
  both APKs return zero warnings/errors for known nonfree DEX classes and extra
  signing blocks. Prepared-source/metadata/host-tool results, final manifest and
  snapshot evidence limits are maintained in [VALIDATION.md](../android/fdroid/VALIDATION.md).
  Unchanged native inputs retain the fresh isolated offline Cargo host/bindgen/
  both-ABI proof; no output-cache copy is presented as a fresh build.
- **Other preserved evidence:** controlled API26↔API37 production LibreSync/Keystore
  pairing, encrypted offline edit/add/complete/delete convergence and reopen passed
  at gate8b. Gate7b actual minified API37 Downloads SAF replacement/cold persistence
  passed. The relevant adapters/core inputs are unchanged. After the last shared
  change, both Rust workspace lanes pass 299 tests/one ignored; generated Mac/iOS/
  CLI builds, MomentumKit 164 tests, MomentumMobile 158 tests and unsigned Apple
  Xcode builds pass. These do not prove GTK runtime, physical Apple deployment,
  arbitrary providers, hosted TLS, multicast/NAT or scheduler-originated execution.
- **Remaining/next action:** overall Android remains In progress. Continue physical
  TalkBack/Switch Access, third-party/hardware input, keyguard/cold notification
  actions, launcher/search/count surfaces, broad configuration lifecycle, external
  sync/network and battery/performance acceptance from the checklist. Optional
  AppFunctions needs approval of the existing concrete proposal; LibreSync's
  read-only connection probe needs a protocol/core decision. Independent Linux/
  F-Droid full builder, offline Maven/dependency/source review, second-host
  reproducibility, clean approved revision, signing/update validation and store
  admission remain open. The local Docker client has no running daemon; no new
  VM/service was started. CI is read-only build verification and has not run
  remotely. Official signing/public publishing is not configured or authorized.

## 2026-10-02 — dip17pm crash investigation and corrected installation (B-095 / F-055)

- **Scope/revision:** began on dirty `task/apple-reminders-import`, base `f49160b`.
  Inherited source changes were committed separately as `200f686` during this
  investigation; this task did not commit or push. Preserved inherited Rust
  provenance/recovery and shared Apple-adapter changes.
  No additional production-code change was needed: the installed app predated the
  existing callback correction. Local ledger updates only; no commit/push/release.
- **Confirmed cause:** read the first October 1 evening and latest October 2
  12:17 CDT physical Momentum crash reports. Both show `EXC_BREAKPOINT`/`SIGTRAP`
  through `_dispatch_assert_queue_fail` and `_swift_task_checkIsolatedSwift` in the
  nested `EventKitRemindersSource.incompleteReminders(in:)` projection, on
  `com.apple.eventkit.reminders.search`. This matches the earlier isolated B-095
  reproduction, rather than a new failure in the corrected Sendable adapter.
  Raw reports remain outside tracked files; no private identifiers or task data
  were added to these records.
- **Verification:** regenerated Rust/UniFFI device, simulator and Mac artifacts;
  three shared callback tests, thirteen shared import/date tests and the mobile
  engine-import regression pass. Three native RemindersIntegrationTests pass on
  the available iOS 27 acceptance simulator (isolated test host, synthetic source);
  the stale PR-review simulator destination was unavailable, so no tests ran there.
  Xcode 27 production iOS Debug build passes with
  development signing. Logs are local `/tmp/momentum-crash-*.log` files.
- **Physical action/evidence:** over-installed the signed production app as 0.4.5
  (405), preserving its existing container through ordinary app replacement.
  CoreDevice confirms installation and foreground launch. Repeated process
  inspection shows the same process remains alive; the system crash-log list
  remains at its twelve pre-install reports. This proves install/launch/process
  survival, not manually initiated Import Now results or UI visibility.
- **Status/limits:** B-095's physical crash cause is confirmed and corrected binary
  installed. F-055 remains Implemented on both Apple platforms; explicit manual
  import, permission/revocation, spoken VoiceOver and longer-use acceptance remain
  open. Linux/Android have no EventKit adapter. No personal data was inspected or
  changed for test fixtures, and no device permissions/settings were changed.


## 2026-10-02 — PR #4 branch rerun on dip17pm (B-095 / F-055)

- **Revision:** `task/apple-reminders-import`, `200f686c5e5c9ca9e35eb97cf434d8e54cee38a6`;
  inherited uncommitted ledger updates preserved. The committed shared EventKit
  adapter retains the explicit Sendable callback and nonisolated snapshot projection
  from B-095. No additional source fix was required.
- **Automated/live evidence:** Xcode 27 development-signed production iOS Debug build
  and strict signature verification passed. Regenerated shared Rust/UniFFI artifacts.
  Over-installed 0.4.5 (405), then launched with CoreDevice. Installed-app and process
  readback confirmed the replacement app running; the crash-log inventory remained
  at twelve older reports, latest 2026-10-02 12:17 CDT. Build log:
  `/tmp/momentum-pr4-device-build.log`; install/launch JSON:
  `/tmp/momentum-pr4-device-install.json` and `/tmp/momentum-pr4-device-launch.json`.
- **Limits:** install and process launch verified; manual Import Now, permission
  recovery, spoken VoiceOver and longer-use acceptance remain open. F-055 stays
  Implemented. Existing app data preserved through ordinary replacement. No merge,
  release or additional commit/push performed.


## 2026-10-02 — 0.4.6 release preparation (F-055 / B-095–B-098)

- **Base:** merged PR #4, `fff159dd9f04a881ab0e3b590fe3905758c4f924`.
  Release scope includes native Apple Reminders import, callback/retry/accessibility/
  identity fixes and the existing Unreleased documentation/screenshot changes.
- **Local release gate:** the opt-in MomentumKit NearbySyncTests passed on this Mac
  on 2026-10-02: one test, temporary nodes, bidirectional task exchange and unlink.
  Executed on `200f686`, whose tracked tree matches the merged base. Log:
  `/tmp/momentum-046-nearby.log`. This does not prove physical discovery or Linux/Mac
  interoperability.
- **Publication gate:** user authorized 0.4.6 after all CI jobs finish successfully.
  Await post-merge CI, then CI on the version/notes commit, before pushing the tag.
  The release workflow must pass and publish its expected assets before reporting
  publication complete. F-055 remains Implemented; previously recorded manual import,
  permission/revocation, spoken VoiceOver and longer-use limits remain open.

## 2026-10-05 — F-056 optional completion sound

Based on clean `main` at `3e762d3` (0.4.6) in worktree branch
`task/task-completion-sound-8bf089`; local changes only, no commit authorized yet.

- Asset: Kenney "Interface Sounds" `confirmation_001` (CC0-1.0), chosen from the four
  confirmation clips by pitch analysis as the warm, mid-register rising chime (G–D–G–D,
  0.29 s); converted to 16-bit mono WAV (25 KB) and bundled twice (gresource and the
  MomentumKit resource bundle). `LICENSES/CC0-1.0.txt`, REUSE.toml annotation and a
  NOTICE.md section record the origin.
- Shared decision: one key, `completion-sound`, default false everywhere; the chime is
  gated on the core's four completion `Message` variants, so bulk completions chime once
  and reopen/undo never do.
- Linux: GSettings key, Preferences › Tasks `SwitchRow`, `crates/app/src/sound.rs`
  (`gtk::MediaFile::for_resource`, error logged via tracing), hook in `Window::apply`,
  `--socket=pulseaudio` in all three Flatpak manifests, German po entries (non-fuzzy),
  new logic test and prefs binding assertion. `cargo check -p momentum --tests` passes on
  this Mac; Blueprint, strict schema and gresource compile and the resource path
  resolves. GTK tests not run (no Broadway here); no Linux runtime or audio heard.
- macOS: `PrefKey.completionSound`, `Preferences.completionSound`, `SoundPlayer`
  protocol, `CompletionSound` (AudioToolbox system sound), `AppState.sounds` injected by
  AppDelegate, Settings › General › Tasks toggle with caption, German catalog entries.
  `swift test` MomentumKit: 165 passed including the new chime and defaults tests.
  `xcodegen` + Debug `xcodebuild` succeeded; `task-complete.wav` is inside
  `MomentumKit_MomentumKit.bundle`; `localize.py --sync --import-gettext` then
  `--require-complete`: 332/332 app, 186/186 package, 3/3 InfoPlist, 5/5 AppShortcuts
  (the sync's key reordering was not kept; the hand-edited catalog is JSON-equal to it).
  A scratch Swift check confirmed `AudioServicesCreateSystemSoundID` accepts the clip
  without playing it. Caption kept to "A short chime when you mark a task done." because
  the alert-volume behaviour was not verified live.
- iOS: Settings › Text & Feedback › Completion sound (footer notes the Ring/Silent
  switch); RootView plays on the `completionFeedback` change through
  `InteractionFeedbackPolicy`; German catalog entries; the hosted label test now also
  asserts "Completion sound" / "Ton beim Erledigen". `ios/scripts/test.py prepare` +
  `fast`: 158 passed; `views --filter …testHapticFeedbackSettingUsesFullScopeLabelInEnglishAndGerman`
  passed on the iOS 27.0 iPhone 18 Pro simulator (iOS 18 devices fail the test host's
  deployment target); `ios/scripts/localize.py`: 397/397. Simulator left shut down.
- Not verified: the chime has not been heard live on any platform (no app was activated
  on this Mac); GTK tests and Linux runtime; Flathub review of the new PulseAudio socket;
  Linux behaviour without a GTK media backend beyond the logged error path.
- Next: hear it once per platform with the switch on and off; run `build-aux/test.sh`
  on Linux; commit when authorized.

## 2026-10-06 — F-056 sound-only main publication and patch release

Dan authorized committing/pushing the completion-sound changes to main and cutting
one normal patch release if none was underway. Refreshed main is `3e762d3` (0.4.6),
latest published release is 0.4.6, and no release run was active. A separate checkout
snapshots only F-056; the external worktree's F-057 share-sheet/core/App Group changes
and the older Reminders worktree's ledger edits remain untouched. No accounts,
credentials, legal terms or App Store submission were added.

- Checked code scope: completion-sound defaults off and persists locally; single and
  bulk completion chime once, reopening/undo are silent. The Mac regression now also
  proves switching back off is respected; a fresh preferences object reads both values.
- Isolated local checks: 166 MomentumKit tests pass with the documented Xcode resource
  backend; 158 MomentumMobile tests pass; the required opt-in nearby-sync loopback test
  passes. Native SwiftPM failed two localization-resource tests because it does not
  compile the catalog; the proper backend passes them. Linux app/tests type-check,
  project Rust formatting and Mac/iOS German completeness checks pass (332/332,
  186/186, 397/397). The iOS simulator SDK app build passes.
- AudioToolbox accepted the bundled WAV and returned its system-playback completion
  callback on this Mac, without launching Momentum or reading tasks. Audible output is
  not independently confirmed; iOS/Linux audible and device behavior remain unverified.
- Scope limits remain: iOS notification Done/URL/Shortcuts completions and `mo done`
  do not chime. No physical-device installation, personal task access or permission grant.
- Publication/release outcome and exact-head CI must be confirmed from Actions; normal
  release workflow publishes desktop/CLI assets, Homebrew and Flatpak, not an iOS IPA.

Final local native checks before publication: Mac and iOS simulator app builds pass
and both contain the bundled WAV. Three hosted iOS 27 Settings/feedback tests pass.
The initial combined run timed out waiting for keyboard selection commands; that
broader test passes on clean `3e762d3`, on the sound branch alone, and in the combined
retry. The timeout is retained as a test-flakiness observation, not a concealed pass.
Strict ASP preflight and staged secret scan pass; the display keyword acknowledgement
covers existing Wayland manifest context, with no OS display configuration changed.

## 2026-10-05 — F-057 iOS share sheet

Same worktree and base as F-056 above; local changes only.

- Shared core: `SharedTaskDraft` record and `text::shared_task_draft` (title from the
  item's own title, else the first readable text line, else the link; whitespace, quote
  and trailing-punctuation cleanup; 120-character word-boundary cut; link first in notes,
  longer selection below). Exposed as the free FFI function `shared_task_draft`; bindings
  regenerated through `ios/scripts/test.py prepare`. `cargo test -p momentum-core
  --features ffi`: 152 passed, 1 ignored; `mo` and the GTK app compile against it.
- MomentumKit: `SharedTaskInbox` / `SharedTaskItem` (atomic JSON files in the App Group
  folder, oldest first, unreadable files kept); 2 tests.
- MomentumMobile: `EngineWorker.importSharedTask` over `import_task_once` with identity
  `share:v1:<uuid>`; test proves once-only across a relaunch and Inbox placement.
- App: `MobileAppModel.importSharedTasks()` runs in `foreground()`, removes imported
  files, keeps items whose save failed, and toasts the count; isolated/demo models only
  read an injected inbox. Hosted `SharedTaskIntegrationTests` covers two items, the
  toast, the notes, and a repeated drain adding nothing.
- Extension: `ios/MomentumShare` (principal `ShareViewController`, `SharedPayload`
  loader for `public.url` and `public.plain-text`, SwiftUI `ShareComposeView` with
  Cancel/Add and an Inbox footnote), activation rule one web URL or text, App Group
  entitlements on both targets, registered in `ios/project.yml` and the `Momentum`
  scheme. German entries added for the five new strings (Add/Title/Notes/New Task
  already existed).
- Verification: core 152 tests (5 new); MomentumKit 2 inbox tests; MomentumMobile fast
  lane 159 (1 new); hosted `SharedTaskIntegrationTests` passed on the iOS 27.0 iPhone 18
  Pro simulator; `xcodebuild` of the `Momentum` scheme for the simulator succeeded with
  `MomentumShare.appex` embedded; iOS catalog 402/402 German. Live: the built app was
  installed on that simulator, Momentum showed up in Safari's share sheet for a kenney.nl
  page and the compose sheet opened, but with the message that Momentum can't receive
  shared items, because the simulator build (ad-hoc, `ENTITLEMENTS_ALLOWED=NO`) carried
  no App Group entitlement; a rebuild with the local team did not change that without
  provisioning updates. The app was uninstalled and the simulator shut down afterwards.
- Later the same day: the "can't receive shared items" result was caused by the two
  entitlements files being regenerated as empty dictionaries by `xcodegen generate`
  (a `path`-only `entitlements` entry); the group is now declared under
  `entitlements.properties` in `ios/project.yml`. A simulator rebuild then embedded the
  group, and the full flow passed live on the iOS 27.0 iPhone 18 Pro simulator: Safari
  share sheet → Momentum compose sheet (title "Interface Sounds · Kenney", link in Notes)
  → Add → one JSON file in the App Group container → launching Momentum drained it →
  Search shows the task in Inbox with notes. The test app was uninstalled and the
  simulator shut down afterwards.
- Account (with Dan's approval, through `asc`): the App Group
  `group.com.codedbydan.Momentum` was registered on the signing team, both App IDs
  (`com.codedbydan.Momentum.ios`, `com.codedbydan.Momentum.ios.Share`) were created,
  and the group was assigned to each; the App Groups capability is confirmed on both.
  Creating bundle IDs over the API needs an Admin-role key; Developer is refused. Device
  builds still need development profiles (a certificate and a registered device), which
  were not created; nothing was pushed or committed.
- Next after that: decide whether a "Today" switch belongs in the sheet; consider a
  macOS share extension over the same inbox.

## 2026-10-07 — B-099 background sync re-arm and window-return catch-up

Branch `task/background-sync-refresh` from the 0.4.8 bump (PR #6); local changes only
until Dan merges. Investigation prompted by "background sync doesn't update the UI the
next time it runs" on iOS.

- Finding: the refresh plumbing was sound on every platform (commit → `didCommit` →
  `revision` on iOS; unconditional `refresh()` after a Nextcloud exchange on macOS and
  Linux). The iOS defect was in scheduling: `syncInBackground` never re-armed the
  foreground poll and ignored a foreground return during the wake (B-033 again, on the
  F-049 path), and a 25 s budget timeout on a large sync file was shown as a failure.
  Desktops with background sync on skipped both the redraw and the catch-up on window
  return; the Mac also had no App Nap opt-out while windowless.
- Shared core: `PERIODIC_SYNC_MS` and `window_return_sync_due` (FFI), one rule for
  both desktops; bindings regenerated through `ios/scripts/test.py prepare`.
- iOS: background exchange ends through `schedule(after:)` like `run()`; timeout
  not recorded. macOS: `setMainWindowVisible(true)` redraws, catches up by the rule,
  and `keepsRunningInBackground` holds a `ProcessInfo` activity while hidden with
  automatic background sync configured. Linux: `sync_availability_changed` redraws
  and catches up by the rule.
- Evidence (2026-10-07, this worktree): core 153 tests incl. `window_return_tests`;
  MomentumKit 170 incl. `theWindowsReturnRedrawsAndDecidesCatchUpFromTheSharedRule`;
  MomentumMobile `NextcloudSyncStateTests` 27 incl. the two new cases, which fail
  within 2 s against the unfixed `syncInBackground` ("Expectation failed: rearmed",
  and the budget timeout recorded as a failure) and pass with the fix; GTK app
  type-checks with tests; rustfmt and whitespace clean. Not verified: a real
  background wake on a device, GTK runtime, and the App Nap effect.

## 2026-10-10 — F-058 sync performance and recovery handoff

- **Revision/source:** dirty task/sync-performance-recovery based on 200f686;
  automated local fixtures/builds and independent source review. Inherited Apple
  Reminders ledger changes were preserved. No commit, push, deployment or release.
- **Platforms touched:** toolkit-independent Rust Engine/Nextcloud/LibreSync/store,
  GTK English/German error wording, the catalog shared by macOS/iOS, and iOS's
  loopback transport fixture. Android requirements are recorded without scaffolding.
- **Changes:** process-local validated Nextcloud polling, metadata-only idle commits,
  bounded safe-read retries, strong overwrite guards and paired upload validators,
  same-version replacement adoption, damaged-gzip recovery classification, one durable
  LibreSync backlog publication and staged retryable receipts/snapshots. Provider policy,
  task formats, offline edits, deletion/conflict semantics and dependencies are preserved.
- **Benchmarks:** complete 10,000-task encrypted/compressed Engine idle polls:
  1.582 s uncached → 136.146 ms validated for ten polls (11.6×), including cloning and
  durable metadata persistence. Both paths use the new metadata commit, so this is a
  conservative reference rather than the exact old full-save path. Transport-only
  2.505 s → 28.729 ms (87.2×), 6,852,680 → 0 body bytes. Publishing 1,000 operations:
  original unsynced per-op serialization/rename 13.235 s → one durable batch 54.271 ms
  (243.9×). The synthetic healthy/transient matrix succeeds 10/20 → 20/20; worst
  one-fault recovery 262.698 ms. [Method and limits](SYNC-PERFORMANCE.md).

| Check | Actual result | Scope / limitation |
|---|---|---|
| Rust workspace, excluding GTK executable, all features/targets | 309 passed; 5 opt-in ignored; zero failures | Includes core, store, sync, real two-peer LibreSync, CLI and FFI consumers; the four new ignored benchmark cases were run separately and passed |
| Complete-engine HTTP regressions after extending the fixture | 14 passed, one opt-in benchmark ignored | Real loopback; conditional polling preserves concurrent completion, pending IDs, vector clock, undo and disk |
| macOS MomentumKit | 164 tests in 36 suites passed | Hostless production state/wording/resources, isolated fixtures; no UI automation or spoken accessibility claim |
| iOS portable MomentumMobile | 158 tests in 24 suites passed | Final compiled Apple wording/core artifacts; does not prove UIKit or system background scheduling |
| iOS native transport, iOS 27.0 and 26.5 | Eight passed and one hosted-TLS skip per runtime; zero failures | Real Swift/UniFFI/Rust HTTP, Keychain and two LibreSync socket peers in disposable test-host stores; validated poll/transient retry, encrypted convergence, auth and wrong-password recovery, cancellation |
| macOS production Debug build | Passed, signing disabled | Generated bindings and shipping frontend compile; no over-install or live user-store sync |
| iOS production Debug simulator build | Passed, signing disabled | Shipping frontend and Apple slices compile; no physical installation or scheduler-originated background claim |
| Linux GTK consumer compilation | cargo check -p momentum --tests passed | Built on macOS with installed GTK dependencies; Linux runtime unavailable here |
| Android shared-core/FFI compilation | aarch64-linux-android all-features code check passed | Installed Rust 1.91.1 and NDK 27.2/API-26 compiler tooling, isolated target output; no native Android client, Kotlin bindings, linked product or device claim |
| Formatting/localization/docs | Rust formatting, diff whitespace, gettext validation, Apple catalog JSON and local document-link checks passed | English/German resources retained; manual spoken delivery remains open |

- **Evidence files:** local /tmp/momentum-sync-* logs hold the workspace, package,
  benchmark, GTK/Android checks and production builds. Native reports are the ignored
  ios/DerivedData/TestReports/transport-1791681413297331000.xcresult (iOS 27) and
  transport-1791681491040583000.xcresult (iOS 26.5). The final prepare step regenerates
  bindings/static slices and refreshes the test runner's source/artifact fingerprint.
- **Review:** corrected an upload acknowledgement/validator race and an error callback
  that held owner/provider locks. Regressions cover missing/mismatched validators and
  callback reentrancy. A later wording review removed the unsupported truncation claim
  from the generalized upload-verification error. No remaining concrete source findings.
- **Status/next:** F-058 remains Implemented on Linux/macOS/iOS, with automated scopes
  above verified, and Planned on Android. Finish supported Linux native acceptance,
  disposable hosted Nextcloud/TLS and separate-device LibreSync, physical/background
  timing/energy and spoken recovery acceptance before broad native/production claims.
  Android needs its approved native client and the same provider/credential/lifecycle
  recovery contract. Existing unrelated manual deferrals stay separate.


## 2026-10-10 — 0.4.9 integration and release preparation (F-058)

- **Authorization/scope:** Dan requested merge to main and a new patch release. The
  isolated `task/sync-release-0-4-9` worktree starts at `13f469d`, preserving main's
  completion sound, iOS share extension and background-sync re-arm. Only the sync diff
  was transferred; unrelated original-checkout changes remain there.
- **Records:** new sync IDs are F-058 / B-100–B-103 because current main already uses
  F-056 for the completion sound and B-099 for background scheduling. The original
  measured sync handoff above retains its original workload/revision context.
- **Local automated verification, dirty 13f469d integration:** all-features/all-targets
  Rust workspace excluding GTK: 315 passed, 5 opt-in ignored, zero failures; GTK tests
  type-check; Android aarch64 core/FFI code check passes with Rust 1.91.1/NDK 27.2.
  Regenerated Apple bindings; MomentumKit: 170 tests in 37 suites passed; required
  opt-in nearby Swift/Rust integration: one passed; MomentumMobile: 161 tests in 25
  suites passed. iOS 27 native transport: eight passed, one hosted-TLS skip, zero
  failures (`transport-1791683390718615000.xcresult`). Formatting, gettext, catalog JSON,
  whitespace and 66 local Markdown target checks pass. Read-only integration review
  found no concrete remaining findings. The shipping iOS Debug simulator build
  passes with the share extension embedded; both bundle versions read back as 0.4.9 (409).
- **Release preparation:** all version copies and build numbers are 0.4.9 (409) through
  `build-aux/release.py`; changelog/metainfo include both sync work and the unreleased
  background fixes. Main's exact-head CI/macOS gates and the tag's Release workflow
  remain required before publication is called complete.
- **Limits:** known hosted TLS, separate-device, physical/background/energy and spoken
  accessibility acceptance remain open. Android still lacks a native client. GitHub's
  normal release produces desktop/CLI assets, not an iOS App Store distribution.


## 2026-10-10 — 0.4.9 Linux release gate correction (F-007 / F-058)

- Main integration `a7bb85c` passed core/version/translation/format checks, but CI
  [38103321967](https://github.com/dan-hart/momentum/actions/runs/38103321967)
  failed one of 85 ARM GTK tests and cancelled the paired x86 job.
- Confirmed test defect: on the runner's Sunday (2026-10-11 UTC), Tomorrow and Next
  Week both resolve to Monday. The unchanged shared rule correctly treats the second
  move as a no-op; the old GTK test wrongly expected it to create an undo batch.
- Correction is limited to the GTK regression: undo Tomorrow before testing Next Week,
  verify each restores the original day, then move to Tomorrow again before checking
  Plan for Today. Date rules, undo behavior and shipping app code are unchanged.
- The corrected test type-checks locally; its Linux runtime result and the new exact-head
  CI/macOS gates remain required before the 0.4.9 tag. No failed check is waived.


## 2026-10-11 — Android main integration and release process

- **Authority/scope:** user requested local merge to main, README updates and Android
  release integration. Android's isolated branch/worktree is retained with ignored
  acceptance artifacts; the primary `task/sync-performance-recovery` checkout's
  branch, HEAD, status and all 23 inherited file hashes remain unchanged. No push,
  tag, actual GitHub release, official signing or store submission occurred.
- **Integration:** `e99b9eb` combines Android with main `7c583a6` (0.4.9). Apple
  frontend and sync/storage source from main is preserved; B-135 fixes the shared
  malformed-percent/Unicode crash, B-136 fixes explicit Android draft publication,
  and B-137 corrects current aapt2 metadata validation. Existing main B-099–104
  remain intact; Android's previous 30 IDs were shifted to B-105–134. All 104 main
  bug sections remain verbatim, with 137 unique final bug IDs and all 60 feature
  IDs assessed in the Android checklist.
- **README/distribution:** Android overview, actual synthetic API37 screenshots
  (explicit pre-integration 0.4.5 capture), build instructions, platform limits and
  APK/AAB install/signing guidance. F-060 makes the exact-tag Android reusable job
  a required GitHub Release dependency. It builds/tests/lints a fresh committed
  snapshot and attaches APK/AAB, matching pinned source, notices, R8 mapping,
  provenance and all-asset checksums. Ordinary CI remains read-only without
  signing/upload. Absent keys produce labelled unsigned files; partial keys fail.
  APK and every signed AAB payload must match the configured certificate; stale
  outputs, untracked local inputs, debug keys and unsigned appended payload fail.
  Temporary validation keys/products never enter uploaded distribution assets.
- **Automated evidence:** 323 Rust passes/zero failures/five existing opt-in
  benchmark ignores (`integration-final-rust-tests.log`); regenerated macOS host
  and iOS device/simulator core; 170 MomentumKit plus 161 MomentumMobile passes;
  unsigned macOS arm64 Debug and iOS simulator app builds pass. The initial generic
  Mac Debug destination requested x86_64 against host-only core; the appropriate
  host destination succeeds. The CI-owned Rustfmt package list passes without
  changing original pinned LibreSync formatting. Release version check, 45 Python
  release/source regressions (including actual disposable signed-JAR mismatch/
  tamper/unsigned-entry rejection), actionlint 1.7.12 on both changed workflows,
  Markdown targets/anchors and whitespace checks pass. Logs are retained under
  `android/rust-target/integration-*`.
- **Final debug/native source:** `e99b9eb`, clean at native execution; app
  `96afa07123f1167c54855fafb8d449b212fb859c797b0d31c3877909a528b920`, test
  `3e784cda2db4584b3d4c3f76874538094485ad725f7a93803f934945c540a436`.
  91 JVM passes. API26: 127 run, 121 pass, six expected skips, zero failures,
  179.198 seconds; API37: 137 run, 134 pass, three expected skips, zero failures,
  193.974 seconds. `integration-main-final-native-results.json` records source,
  per-lane logs and unchanged ordinary task/preferences/capture/draft files.
  The initial two API26 failures and focused repeats remain recorded under B-136.
- **Clean package source:** `c24b11454152c2ae3ae1860a00891202ba6ee9a1`; Kotlin/core
  code is identical to the native checkpoint. Fresh build succeeds in 2m19s with
  JVM tests/release lint; APK and actual AAB-generated APK pass LOAD/RELRO/ZIP
  alignment for all eight libraries across arm64-v8a/x86_64.
  `integration-release-assets` contains seven products plus SHA256SUMS; all seven
  digests verify. The 19,226-file source archive matches committed task/parser/
  build inputs and resolves 406 Cargo packages offline/locked using its relocatable
  vendor config. `integration-release-package-validation.json` records the checks.
  Unsigned APK SHA-256:
  `91370b57652d6c44295bf592ac9ba28b4730e9809644de4f0c47683654190cd5`; AAB:
  `335809ea4da77cbee601c1be3b45f7547cfd0949430a3b87850224e6232e26d0`; source:
  `46ffc7b8ece300ac2b7c15ec96cb63494eed524d757773e34ccba0f5a311cff3`.
- **Actual minified package runtime:** AAB above, universal fixture APK
  `c4fa4e84595ff54798fe93763528fe9b6eb9f3b77be481521ff16eac97b16120`, signed only
  with the matching local debug fixture. Installed APK readback matches on both
  owned AVDs; 0.4.9/code4009/debuggable=false. Native Today/task UI is visible, core
  library mapped, same process remains alive, no new app crash. Native AT_PAGESZ
  is 4096 on API26 and 16384 on API37. Cold launch 172/206ms respectively. Ordinary
  task/preferences/capture/draft bytes remain unchanged; only API37's derived
  system-search receipt timestamp changes. Evidence/synthetic screenshots:
  `integration-main-release-runtime-artifacts.json` and per-API runtime records.
  Both emulator reservations are released.
- **Review/status/remaining:** independent integration/release review has no
  remaining Critical/Important findings after fixes. F-060 is Implemented with
  verified local gates; first hosted Linux/tagged workflow, official-key signing/
  upgrade continuity, physical accessibility/release QA and independent F-Droid
  builder/admission remain outstanding. No Linux GTK runtime or universal Mac
  release validation is claimed from this Mac integration. Android parity remains
  In progress: new F-056 completion sound and F-057 shared-link/Inbox contract,
  existing large-draft format decision, manual OS/server/scheduler/device scopes
  and optional unapproved AppFunctions proposal retain explicit checklist gaps.
  Next release should bump the unified version normally; this work leaves 0.4.9
  and its existing tags unchanged. Final handoff documentation follows the packaged
  source checkpoint without changing its verified production code.
- **Post-merge verification:** local main fast-forwards to `0839ecd` and keeps its
  pre-existing untracked `target` intact. Its tracked files are clean; version
  check and actionlint pass, and 267 relative Markdown targets/anchors across 20
  changed files resolve. The merged checkout's Python suite runs 45 cases: 44
  pass, one generated-binding fixture skips because this checkout has no Android
  host generator yet. That same case passed in the complete 45-pass Android
  worktree suite and its generated Kotlin/JVM/native lanes. The final documentation
  successor records this completed merge; production code remains identical to
  the clean packaged checkpoint. Primary branch/HEAD/status/file hashes remain
  unchanged. Nothing is pushed, tagged or published.
