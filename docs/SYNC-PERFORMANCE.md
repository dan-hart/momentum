<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- Copyright (C) 2026 Dan Hart -->
# Sync performance and recovery

## 2026-12-20 AlwaysOn server benchmark

See the [server benchmark](../sync/libresync/contrib/momentum/BENCHMARKS.md)
for 10,001 and 20,001 operations. Each run timed a writer, hub and reader on
one host and checked the retained records. These timings measure managed
transport and storage. The direct device UI results below measure a different
path.

## 2026-12-19 LibreSync edit to peer visibility

0.5.1 local changes on `559c2d7`, Linux ARM64 release binaries, before the
subsequent shutdown-only fix. Each row shows median time for 11 single-task
additions after one warm-up. The speedup divides Nextcloud by LibreSync.

| Workload | Run | LibreSync | Nextcloud | Speedup |
|---|---|---:|---:|---:|
| Consecutive | 1 | 41.654 ms | 878.709 ms | 21.1× |
| Consecutive | 2 | 31.043 ms | 729.192 ms | 23.5× |
| After idle | 1 | 14.341 ms | 508.376 ms | 35.4× |
| After idle | 2 | 23.861 ms | 493.672 ms | 20.7× |

Two disposable stores, the release test binary and a real Nextcloud 35.0.4
Apache/SQLite container shared one VM and disk. Both paths used loopback,
with no added network delay. The timer starts before the writer saves a task
and ends when the reader can query it. Reopening the reader must return all
12 tasks. LibreSync pushes automatically. Default Nextcloud honors its normal
750 ms minimum interval between upload starts. The reader downloads immediately
after upload, eliminating any delay for its normal poll. The idle workload
waits 750 ms outside the timer before each edit.

The 10× target passed for both medians in this setup. Individual samples vary.
This does not measure initial pairing, large restores, rendering, mobile
suspension, a live tailnet or the optimized Nextcloud protocol. The in-memory
WebDAV fixture skips real server work. An earlier Mac development run against
that fixture measured 75.7 vs 752.5 ms consecutive and 74.2 vs 64.5 ms idle,
so that synthetic comparison did not reach 10×.

To reproduce, provision **only** a fresh disposable Nextcloud instance on
loopback port 18354 with a test user named `fixture`. Store its throwaway
password in a private file outside the checkout. Each run creates random
folders on that server. Destroy the test instance and secret afterward.

```sh
MOMENTUM_DISPOSABLE_NEXTCLOUD=1 cargo test --release -p momentum-core --lib \
  benchmark_peer_visibility -- --ignored --nocapture --test-threads=1 < "$FIXTURE_PASSWORD_FILE"
```

Leave the variable unset and omit input redirection for the in-memory fixture.

## 2026-12-06 before and after on four platforms

Baseline `4db4338` with the same benchmark fixtures. Candidate is the local
`task/sync-benchmarks` worktree based on that revision. Both builds use the Rust
release profile and the pinned LibreSync 0.6.0 source. The fixtures use disposable
stores, localhost sockets, and synthetic tasks.

Automatic edit results are reported in
[Nextcloud push with bounded blocking reads](#nextcloud-push-with-bounded-blocking-reads)
and [automatic LibreSync edit timing](#automatic-libresync-edit-timing).

| Runtime | LibreSync before | LibreSync after | Speedup | Nextcloud loopback before → after | Nextcloud with 60 ms per GET before → after |
|---|---:|---:|---:|---:|---:|
| macOS, Apple Silicon | 2,084.0 ms | 19.0 ms | 109.8× | 100.5 → 85.8 ms | 236.9 → 168.7 ms |
| Linux, ARM64 Lima VM | 2,248.3 ms | 220.2 ms | 10.2× | 43.7 → 29.4 ms | 170.9 → 93.5 ms |
| iOS 26.5, ARM64 simulator | 2,037.5 ms | 22.8 ms | 89.6× | 96.9 → 90.0 ms | 227.7 → 161.8 ms |
| Android API 36, ARM64 emulator | 2,236.7 ms | 241.7 ms | 9.3× | 72.9 → 95.1 ms | 202.6 → 132.6 ms |

- LibreSync times five measured exchanges after one warm-up. Each sends one new
  operation to a recently paired peer at a loopback address. The timer spans
  `sync_all` through the transport completion event. The receiving journal must
  contain exactly that operation. The receiver withdraws its multicast
  advertisement so the paired address is consistent across runtimes. The
  baseline keeps its ordinary discovery wait. A separate Linux run with
  advertisements enabled measured 9.8×.
- Nextcloud times eleven complete engine polls after an initial download of
  10,000 tasks. Each poll sees a same-version replacement with a changed ETag.
  The fixture generates encrypted, compressed replacements before the timer in
  the same process, which warms the encryption key derivation cache. Each
  completed poll must adopt the edited task and leave the local queue empty.
  Each runtime went from 22 GETs to 11 in both scenarios. With the fixed 60 ms
  server-side delay per GET, reduced request count improved the median on each
  platform. With zero injected delay, the wall-clock result varied by runtime.
  Concurrent build activity and filesystem costs limit the loopback comparison.
  Hosted WebDAV and uncached key derivation still need measurements.
- These are measurements of the shipping Rust paths on each platform runtime.
  They exclude UI, foreground and background scheduling delays, and physical
  peer discovery. Android missed 10× in the paired workload. Nextcloud still
  needs further acceleration.

An isolated socket experiment enabled `TCP_NODELAY` on both ends of the
pinned LibreSync 0.6.0 connection in a disposable source copy. A Linux syscall
trace of the standard candidate showed repeated socket reads waiting about 40 ms.
With the socket change, the median was 18.946 ms on macOS, 0.564 ms on Linux,
19.037 ms on iOS and 3.531 ms on Android. The two-line socket change is in the
local LibreSync backport worktree based on `839c98c`. Momentum's matching candidate
builds in the table use the established LibreSync source pin. Updating that pin
requires a publishable dependency revision and matching source provenance.

Copy the fixtures in `momentum-core/src/portable_tests.rs`,
`momentum-sync/src/mock_dav.rs`, and `momentum-p2p/src/feature_tests.rs` from the
candidate into an isolated reference checkout under `crates/`. Run both
revisions with the same runtime and host configuration. On mobile build for
`aarch64-apple-ios-sim` or `aarch64-linux-android` with `--no-run`. Execute
the emitted release test binary with the same filter and test flags using
`xcrun simctl spawn` on the selected simulator or `adb -s SERIAL shell` on
the selected emulator. Give the Android binary its own writable `TMPDIR`.

```sh
cargo test --release -p momentum-p2p --lib benchmark_linked_peer_exchange -- --ignored --nocapture --test-threads=1
cargo test --release -p momentum-core --all-features --lib benchmark_changed_legacy_polls -- --ignored --nocapture --test-threads=1
```

## Optimized Nextcloud cold catch-up

The fixture seeds one checkpoint and 31 operation batches. Three fresh readers
fetch and replay the same collection with 60 ms of server-side delay per GET.
The readers verify that the task order matches the writer, and the fixture counts
GETs through completion. Both builds use the same concurrent-capable server.
The candidate overlaps up to eight batch reads and keeps replay in manifest
order. Oversized batches are read singly. The simulated GET delay isolates the
benefit of overlapping requests. Hosted WebDAV latency and throttling vary.

| Runtime | Before median | After median | Speedup |
|---|---:|---:|---:|
| macOS, Apple Silicon | 2,317.6 ms | 520.5 ms | 4.45× |
| Linux, ARM64 Lima VM | 2,287.1 ms | 453.6 ms | 5.04× |
| iOS 26.5, ARM64 simulator | 2,297.8 ms | 621.2 ms | 3.70× |
| Android API 36, ARM64 emulator | 2,182.7 ms | 457.3 ms | 4.77× |

Each exchange used 34 GETs in both builds. This workload measures the optimized
provider through reconstruction. It excludes the outer engine's durable commit,
app scheduling, and UI. The source comparison uses the serial reader in
`4db4338` and the concurrent reader in dirty `task/sync-benchmarks` with an
identical timing fixture. For the reference, copy
`crates/momentum-sync/src/mock_dav.rs` and the timing fixture
`benchmark_optimized_cold_catch_up` from `optimized_tests.rs`.

```sh
cargo test --release -p momentum-sync --lib benchmark_optimized_cold_catch_up -- --ignored --nocapture --test-threads=1
```

## Encrypted legacy sync after restart

Five fresh legacy reader sessions each fetch a changed encrypted snapshot with
10,000 existing tasks and 60 ms of server-side delay on GET. The fixture
discards the benchmark password's process-local derived keys before timing each
exchange. It checks that the received tasks match the writer and counts
decryptions. The timer covers the provider exchange, including reading and
updating the sidecar. The store is reopened before the timer and saved after it.

The reference decrypts the cached and newly downloaded bodies. The candidate
uses the saved nonsecret information for the conditional GET and defers
decryption of the saved body to the unchanged response. A bad password still
fails authentication of the encrypted payload.

| Runtime | Before median | After median | Reduction |
|---|---:|---:|---:|
| macOS, Apple Silicon | 354.9 ms | 272.3 ms | 23% |
| Linux, ARM64 Lima VM | 371.6 ms | 243.7 ms | 34% |
| iOS 26.5, ARM64 simulator | 421.5 ms | 335.2 ms | 20% |
| Android API 36, ARM64 emulator | 423.8 ms | 286.7 ms | 32% |

Every sample went from two decryptions to one. Each runtime used the same
fixture before and after this change. The comparison starts from the preceding
`task/sync-benchmarks` changes. It covers a cold encrypted legacy exchange
with a changed remote. It uses synthetic delay and excludes native scheduling.

```sh
cargo test --release -p momentum-sync --lib benchmark_v2_cold_changed_snapshot -- --ignored --nocapture --test-threads=1
```

### Legacy Nextcloud edit to peer visibility

This release fixture runs nine task creations after warming two isolated engine
stores on the same legacy collection. The timer starts before the writer
durably adds the task, includes the shared 750 ms edit window and the verified
upload, and ends when the reader can query the new task. The mock adds 60 ms to
each GET. Both engines must finish with empty pending queues.

| Runtime | Published before → after | Visible on peer before → after |
|---|---:|---:|
| macOS, Apple Silicon | 967 → 916 ms | 1,185 → 1,034 ms |
| Linux, ARM64 Lima VM | 821 → 817 ms | 952 → 885 ms |
| iOS 26.5, ARM64 simulator | 934 → 955 ms | 1,123 → 1,093 ms |
| Android API 36, ARM64 emulator | 832 → 852 ms | 969 → 931 ms |

Each runtime dropped from 27 to 18 GETs over nine edits. Each had nine PUTs in
both builds. Publication times varied, including increases in the mobile
runs. Visibility medians improved by 3–13%. Repeating the iOS pair in reverse
order gave 1,153 → 1,082 ms to peer visibility.

The fixture wakes the reader immediately after publication. Native push
delivery, push sampling and periodic reconciliation can add time on top of
these measurements. The edit window alone consumes more than a 10× target
allows for this controlled workload. Shortening the exchange cannot achieve
that target by itself.

Use the same fixture from `crates/momentum-core/src/portable_tests.rs` and mock
DAV from `crates/momentum-sync/src/mock_dav.rs` with a clean `4db4338` reference.
In the reference fixture, call
`measure_legacy_edit_to_peer_visibility(sync_edit_delay_ms())` once.

```sh
cargo test --release -p momentum-core --lib benchmark_legacy_edit_to_peer_visibility -- --ignored --nocapture --test-threads=1
```

### Warm legacy Nextcloud writes

B-205 runs the same fixture against the B-204 build and the build with the
guarded warm PUT. The writer uses its exact in-memory baseline to build the
upload and sends the baseline's strong ETag with `If-Match`. A conflict
triggers a normal fetch and rebase. The normal post-upload length and ETag
checks still run. A newly opened client authenticates its persisted baseline
with the server before reusing it.

Nine edits take nine GETs after B-205, down from 18 after B-204 and 27 at
`4db4338`. The warm writer's GET is gone. The remaining GET belongs to the
reader. Each of the three builds retains nine PUTs and includes the 750 ms
first-edit window.

| Runtime | Published B-204 → B-205 | Visible on peer B-204 → B-205 |
|---|---:|---:|
| macOS, Apple Silicon | 923 → 868 ms | 1,040 → 1,007 ms |
| Linux, ARM64 Lima VM | 817 → 754 ms | 885 → 822 ms |
| iOS 26.5, ARM64 simulator | 930 → 869 ms | 1,051 → 998 ms |
| Android API 36, ARM64 emulator | 842 → 781 ms | 915 → 859 ms |

The B-204 binary was rerun for macOS, iOS and Android. The Linux comparison
uses the B-204 result from the preceding section on the same VM. All runs
inject 60 ms per GET and wake the reader immediately after publication.

### Isolated Nextcloud edit timing

B-206 compares the previous 750 ms window and the new 25 ms window using
the same writer and reader fixture and the same release binary. Each run
uses nine edits and 60 ms of injected delay per GET. The fixture explicitly
models an edit eligible for the short window. It wakes the reader after
verified publication, so real notification delivery and polling can add
latency.

| Runtime | Median time until visible on peer, 750 ms → 25 ms | Speedup |
|---|---:|---:|
| macOS, Apple Silicon | 978 → 259 ms | 3.78× |
| Linux, ARM64 Lima VM | 819 → 90 ms | 9.09× |
| iOS 26.5, ARM64 simulator | 1,026 → 276 ms | 3.71× |
| Android API 36, ARM64 emulator | 838 → 114 ms | 7.35× |

Both cases used nine GETs and nine PUTs on every runtime. Comparing the
25 ms results to the original `4db4338` runs above gives 4.58× on macOS,
10.57× on Linux, 4.06× on iOS, and 8.49× on Android for this fixture.

### Isolated edit phase timing

The release fixture also reports the time spent durably adding the task, the
writer's exchange after the edit window, and the second client's exchange
through task visibility. The reader exchange includes the injected 60 ms
GET delay. The three phase medians are calculated independently.

| Runtime | Durable local edit | Writer exchange | Reader exchange | Time until visible |
|---|---:|---:|---:|---:|
| macOS, Apple Silicon | 49.7 ms | 53.6 ms | 120.1 ms | 256.3 ms |
| Linux, ARM64 Lima VM | 0.1 ms | 0.8 ms | 62.2 ms | 96.6 ms |
| iOS 26.5, ARM64 simulator | 44.1 ms | 53.1 ms | 117.5 ms | 244.9 ms |
| Android API 36, ARM64 emulator | 5.8 ms | 7.6 ms | 71.6 ms | 113.9 ms |

All four phase runs used the 25 ms window. The repeated Linux run reached
9.85× against `4db4338`, compared with 10.57× in the previous run.

#### Apple transaction flushes

B-207 uses ordinary file sync to submit staged members before the existing
directory flushes. Apple's full sync asks the drive to flush its cache, so
the directory flush persists the same-volume files already submitted in
that phase. Momentum still makes the undo journal durable before replacing
any live file and still fully flushes the live files before retiring the
journal. Single-file writes that need their own flush before a rename
continue to use full sync. [Apple fcntl manual](https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man2/fcntl.2.html)

| Runtime | Durable local edit before → after | Writer exchange before → after | Reader exchange before → after | Time until visible before → after |
|---|---:|---:|---:|---:|
| macOS, Apple Silicon | 56.8 → 24.8 ms | 65.2 → 33.8 ms | 129.4 → 99.8 ms | 288.0 → 193.4 ms |
| iOS 26.5, ARM64 simulator | 56.5 → 24.8 ms | 66.6 → 39.9 ms | 129.9 → 100.4 ms | 287.6 → 197.8 ms |

The Apple comparisons ran serially, with one benchmark process at a time.
The order was reversed on macOS. Both used the 25 ms window, nine edits,
nine GETs, and nine PUTs. A separate iOS candidate run alongside native tests
measured 241.5 ms, which illustrates the variance under concurrent activity.
Linux and Android keep their original file-sync call at each stage. Their
candidate checks passed with medians of 98.0 and 123.3 ms, respectively.

Process-interruption tests passed at every existing recovery checkpoint.
The benchmark uses synthetic WebDAV latency and wakes the reader
immediately. Sudden power loss, native push delivery and hosted WebDAV
performance remain unverified.

### Authenticated Nextcloud push wake

The release benchmark measures from the test server sending an authenticated
file hint to the owner draining that hint. Each of seven samples establishes
a trusted loopback HTTPS/WSS connection. The control checks at one-second
intervals. The candidate drains the same latch after a worker signal.
This measures only the hint-delivery phase. Native executor scheduling and
the subsequent WebDAV exchange add to real edit-to-peer latency.

| Runtime | Median first hint to drain, timer → wake | Speedup |
|---|---:|---:|
| Linux, ARM64 Lima VM | 864.9 → 60.3 ms | 14.34× |
| macOS, Apple Silicon | 994.5 → 59.1 ms | 16.84× |
| iOS 26.5, ARM64 simulator | 989.5 → 58.0 ms | 17.07× |
| Android API 36, ARM64 emulator | 853.6 → 58.0 ms | 14.73× |

The fixture sends the file hint immediately after authentication, during the
first check interval. A hint arriving just before a periodic check would have
a shorter wait in the timer case.

```sh
cargo test --release -p momentum-sync --lib benchmark_nextcloud_push_wake -- --ignored --nocapture --test-threads=1
```

### Durable Nextcloud edit through a push hint

This fixture times a durable task creation through verified WebDAV
publication, an authenticated TLS WebSocket hint, and a durable reader
exchange. The reader reopens its store after each sample to confirm the
task persisted. The WebDAV mock adds 60 ms per GET. A separate TLS fixture
releases a file hint after the writer completes publication.

The reference uses `4db4338` with benchmark-only fixtures. Its modeled
one-second timer uses seven residual waits from 100 to 850 ms to cover
different arrival times in the polling interval. The
writer's coalescing time is 750 ms. The reader adds 750 ms after
observing the hint on Linux, macOS and Android. The iOS reader checks
immediately once it has observed the hint.

The B-208 candidate models an isolated 25 ms edit, reacts to the real Rust push
signal, and uses the current idle reader policy. Linux, macOS and Android
add a 25 ms window. iOS starts as soon as the hint is observed. Both
builds use the platform's Rust release runtime, `SyncSession`, and the
production store. The fixture models native timer intervals. Native
dispatch and hosted Nextcloud latency remain outside its scope.

| Runtime | Median edit to durable peer visibility, original → current | Speedup |
|---|---:|---:|
| Linux, ARM64 Lima VM | 2,105 → 149 ms | 14.09× |
| macOS, Apple Silicon | 2,290 → 232 ms | 9.87× |
| iOS 26.5, ARM64 simulator | 1,541 → 213 ms | 7.22× |
| Android API 36, ARM64 emulator | 2,163 → 216 ms | 10.03× |

All four runs went from 14 to seven GETs across seven edits. Both builds
used seven PUTs per run. Repeating the borderline comparisons with the
candidate first gave 2,322 → 247 ms on macOS (9.39×) and
2,180 → 209 ms on Android (10.44×).

```sh
cargo test --release -p momentum-sync --lib benchmark_nextcloud_edit_through_push -- --ignored --nocapture --test-threads=1
```

For the reference, copy the test-only mock DAV and push fixtures into
`4db4338`, omit the new wake-specific tests and registration call, type
the resulting wake channel as `()`, and set `MOMENTUM_PUSH_FLOW_REFERENCE=1`
when invoking the test binary.

### Immediate idle Nextcloud exchanges

B-209 uses the same seven-edit fixture and starts quiet automatic exchanges
as soon as the native executor is ready. The legacy restart cache is still
written through a private temporary file and atomic rename. Its availability
after interruption is best-effort. The committed store and WebDAV response
determine whether a saved cache can be reused.

| Runtime | Median with 25 ms window → immediate | Speedup against `4db4338` |
|---|---:|---:|
| Linux, ARM64 Lima VM | 157 → 121 ms | 17.35× |
| macOS, Apple Silicon | 235 → 147 ms | 15.62× |
| Android API 36, ARM64 emulator | 154 → 131 ms | 16.57× |
| iOS 26.5, ARM64 simulator | 210 → 144–193 ms | 7.94–10.69× |

The iOS comparison used a fresh, serial baseline run of 1,535 ms. Four
serial candidate medians were 144, 193, 160, and 147 ms. Two cleared 10×.
An earlier iOS run alongside native tests took 1,234 ms on the previous
build and 547 ms on the candidate. The serial runs establish improvement,
with the simulator's 10× threshold still sensitive to run conditions.
The other platforms use the original runs from the preceding section
as their reference. GET and PUT counts match the preceding candidate.

### Server-side push with overlapping SyncSession exchanges

With `MOMENTUM_PUSH_FLOW_OVERLAP=1`, the mock server emits a TLS file
hint once the new file is available to readers. The writer verifies the
upload and persists its own receipt while the reader can already fetch
and save the update. Each sample still verifies the writer's upload
result and reopens the reader's store. Fresh TLS connections were used
for both builds, and timer residuals and WebDAV latency match the
previous benchmark. Both peers share one runtime and filesystem.

| Runtime | Median edit to durable peer visibility, `4db4338` → current | Speedup |
|---|---:|---:|
| Linux, ARM64 Lima VM | 2,109 → 121 ms | 17.46× |
| macOS, Apple Silicon | 2,232 → 141 ms | 15.88× |
| Android API 36, ARM64 emulator | 2,147 → 131 ms | 16.40× |
| iOS 26.5, ARM64 simulator | 1,501 → 147–151 ms | 9.95–10.23× |

The first iOS candidate run's phase medians were 22.0 ms from edit to
hint emission, 32.2 ms from hint emission to detection, and 89.1 ms
from detection to durable reader visibility. The repeat measured
26.1, 29.8, and 92.5 ms. The reader phase includes the 60 ms injected
GET delay. The three independent medians need not sum to the
end-to-end median.

With `MOMENTUM_PUSH_FLOW_SETTLED=1`, the fixture gives the TLS link
150 ms to settle before starting the edit timer. The iOS reference
and candidate medians were 1,480 and 168 ms (8.80×). In exploratory
candidate runs, the Linux push phase dropped from 59.5 to 9.2 ms
after settling. The macOS and iOS push-phase medians were higher in
their settled runs.

An iOS diagnostic compared the same candidate with ordinary fixture
sockets and with `MOMENTUM_PUSH_FLOW_SERVER_NODELAY=1`. The median push
phase changed from 27.3 to 30.4 ms, and edit-to-peer visibility changed
from 151 to 156 ms. The socket option affected only the test server.
Hosted notification timing remains unverified.

### Nextcloud push with bounded blocking reads

B-211 replaces the 50 ms retry sleep on an empty socket with blocking I/O
on the worker thread. Authenticated reads time out after 250 ms so the
worker can check its activity lease. Explicit socket shutdown interrupts
a pending read when the native owner invalidates the session.

The settled benchmark uses seven quiet edits, 150 ms after opening each
authenticated WebSocket. The WebDAV fixture injects 60 ms per GET and sends
the hint when the uploaded response becomes available to the reader.
Both revisions verify the writer upload and reopen the reader's store.

| Runtime | `4db4338` median | Candidate median | Speedup |
|---|---:|---:|---:|
| Linux ARM64 VM | 2,109.046 ms | 61.278 ms | 34.42× |
| macOS ARM64 | 2,206.547 ms | 105.190 ms | 20.98× |
| Android ARM64 emulator | 2,142.105 ms | 93.661 ms | 22.87× |
| iOS ARM64 simulator | 1,496.133 ms | 117.631–123.250 ms | 12.14–12.72× |

The iOS control with the previous 50 ms sleep took 157.933–161.288 ms
in two serial runs. Median hint detection was 34–43 ms with the sleep
and 76–81 µs with blocking reads. The candidate used seven GETs and
seven PUTs per run on each runtime. The reference used 14 GETs and
seven PUTs. These are foreground Rust transport measurements with
modeled native timer intervals and an isolated server.

```sh
MOMENTUM_PUSH_FLOW_OVERLAP=1 MOMENTUM_PUSH_FLOW_SETTLED=1 cargo test --release \
  -p momentum-sync --lib benchmark_nextcloud_edit_through_push -- --ignored --nocapture --test-threads=1
```

### Real Nextcloud transport benchmark

The release fixture uses a disposable collection and nine synthetic task
edits. It explicitly reserves a fresh collection with MKCOL, then performs
real WebDAV exchanges using the release transport and store. The timer
includes saving the local edit, verifying and saving the upload, and
downloading and saving the peer's view. The fixture reopens the peer's
store for each edit, then deletes the collection and verifies its absence.

Set `MOMENTUM_NEXTCLOUD_TEST_URL`, `MOMENTUM_NEXTCLOUD_TEST_USERNAME` and
`MOMENTUM_NEXTCLOUD_TEST_PASSWORD` for an approved disposable test
account. The endpoint requires HTTPS or literal loopback HTTP. Use
the same fixture on both revisions. Run all platforms against the same
server configuration and use a fresh collection for each run.

```sh
cargo test --release -p momentum-sync --lib benchmark_hosted_nextcloud_edit -- --ignored --nocapture --test-threads=1
```

The quiet fixture waits 1.1 seconds outside each sample. In the separate
rapid mode (`MOMENTUM_NEXTCLOUD_TEST_RAPID=1`), Nextcloud 32.0.15 reused
an ETag after a same-second overwrite. The reader's conditional GET
returned HTTP 304 and missed the edit. An unconditional GET on a separate
probe returned the changed bytes under the same validator. See
[B-213](BUGS.md#b-213--nextcloud-can-reuse-an-etag-after-a-same-second-overwrite).

#### Isolated Nextcloud 32.0.15 results

Both builds connected over local HTTP to the same Nextcloud 32.0.15
Apache/SQLite container on a dedicated VM. The reference used production
sources at `4db4338`. Each build ran nine timed edits, reopened the
peer's store and verified collection deletion.

| Runtime | Before → after median | Speedup |
|---|---:|---:|
| Linux ARM64 VM | 450.059 → 346.056 ms | 1.30× |
| macOS ARM64 | 593.524 → 410.381 ms | 1.45× |
| iOS ARM64 simulator | 609.318 → 427.935 ms | 1.42× |
| Android ARM64 emulator | 463.579 → 369.517 ms | 1.25× |

Apache recorded 20 GETs in every reference run and 11 in every
candidate run, including two seed GETs. Both revisions used 10 PUTs.
The fixture starts exchanges directly. Native scheduling, push delivery,
TLS and RocketNAS performance remain outside this comparison.

### Nextcloud edits queued during an exchange

B-212 retains the 750 ms interval between automatic exchange starts.
When an edit arrives during an exchange, it waits until that exchange
finishes and the remainder of the interval elapses. Repeated local
changes share the same follow-up.

The release benchmark queues a second edit while the first PUT response
is held open at the isolated WebDAV server. It releases the reply 800 ms
after the first exchange starts and verifies that the first commit leaves
the new edit pending. Both runs sync the follow-up and reopen the reader's
store to verify the saved task. The control applies the previous iOS
750 ms post-exchange window. Desktop and Android also used a 750 ms timer
while an exchange was active, so their former residual delay varied.

| Runtime | First exchange finished to peer save, control → shared deadline | Queued edit to peer save, control → shared deadline |
|---|---:|---:|
| Linux ARM64 VM | 815 → 62 ms | 1,618 → 867 ms |
| macOS ARM64 | 875 → 106 ms | 1,707 → 931 ms |
| iOS ARM64 simulator | 874 → 116 ms | 1,706 → 947 ms |
| Android ARM64 emulator | 831 → 79 ms | 1,642 → 891 ms |

Each median uses five samples. Both modes use the same release code for
durable task edits and WebDAV exchanges, with a 60 ms delay per GET.
Only the follow-up deadline changes between modes. The benchmark wakes
the reader when the follow-up upload completes. It measures a shared
policy with real exchanges and disposable stores. Native dispatch and
hosted push timing are outside its scope.

```sh
cargo test --release -p momentum-core --lib benchmark_nextcloud_followup_edit -- --ignored --nocapture --test-threads=1
```

### Automatic LibreSync edit timing

The reference uses `4db4338` with the same benchmark fixture. Both
builds use pinned LibreSync 0.6.0. Two local Engine owners pair and
complete a warm-up exchange. The benchmark then times five quiet
edits, from the writer's durable task creation to visibility after
the reader commits it. The reader's listener stays active with its
automatic scheduler paused, so the writer initiates every timed exchange.
Each reader store is reopened to verify persistence.

The native Rust scheduler decides when each exchange begins. The
fixture spaces the edits beyond the burst window outside the measured
interval. The connections and stores are disposable loopback fixtures
within each platform runtime. Physical-network and OS background
delivery remain separate.

| Runtime | Reference median | Candidate median | Speedup |
| --- | ---: | ---: | ---: |
| Linux ARM64 VM | 7,209.265 ms | 214.540 ms | 33.60× |
| macOS ARM64 | 7,199.344 ms | 135.417 ms | 53.16× |
| iOS ARM64 simulator | 7,237.146 ms | 130.534 ms | 55.44× |
| Android ARM64 emulator | 7,257.358 ms | 271.766 ms | 26.70× |

Two earlier Linux candidate runs took 2.20–2.21 s per edit. A socket
trace showed the peer connection starting after discovery. The table uses
a clean Release rebuild, which measured 213–218 ms across five edits.
One macOS candidate sample took 2,268 ms. The other four took 80–136 ms.
The macOS candidate and iOS reference required a loopback wake to
unblock listener teardown after all five persistence checks and timings
had completed.

```sh
cargo test --release -p momentum-core --lib benchmark_automatic_nearby_edit -- --ignored --nocapture --test-threads=1
```

## 2026-10-23 client acceleration (F-075)

F-075 adds nine client improvements across Linux, macOS, iOS and Android. Server
administration/tuning is deferred at the user's request. No measured speed multiplier
is claimed; real-server latency and bandwidth depend on the installation and workload.

### Existing connections

Legacy v2 remains the default. A native client can start a quiet automatic
exchange immediately when the last exchange started at least 750 ms ago.
Queued edits wait for the active exchange and any time remaining in that
750 ms window. Foreground
reconciliation uses 5 seconds during recent activity, then 15 seconds, then 150 seconds
while idle. Native power, foreground/background and selected-provider rules still apply.
OS background scheduling is not a guarantee of a particular wake interval.

The shared transport reuses a bounded HTTP connection pool. Conditional downloads
use an exact validated baseline even with pending edits; an encrypted baseline sidecar
preserves encryption at rest and never stores credentials. Changed configuration,
corrupt cache, conflicts and failed validation invalidate cached knowledge. Task and
optional settings exchanges run independently within one provider lease and deadline;
settings consent and review remain separate. Unchanged legacy polls validate before
cloning the full task store. Concurrent local edits remain pending for the next exchange.

If the server already advertises Nextcloud Client Push, foreground clients discover
its endpoint and listen for best-effort invalidation hints. Only same-origin validated
HTTPS/WSS is accepted; credentials never follow discovery or websocket redirects.
Notifications coalesce and trigger ordinary authoritative synchronization. Missing
capabilities, disconnects and unsupported hosting retain periodic reconciliation.
Changing providers, backgrounding and power restrictions stop native push work.
No server installation, APNs, FCM or proprietary Momentum service is required.
See [Nextcloud's protocol](https://github.com/nextcloud/notify_push/blob/main/DEVELOPING.md).

### Optional optimized collection

Sync settings offer an explicit **Upgrade** action with an explanation on each native
platform. Consent is specific to the server, account and folder. Upgrade every device
participating in that collection; older apps continue seeing the retained legacy file,
which is no longer the authoritative optimized dataset. Do not mix legacy and optimized
writers expecting them to synchronize with each other.

Upgrade creates a separate `momentum-v3` collection, retaining the original legacy
file. It is one-way for that connection: a durable local marker is recorded before
attempting optimized sync, including uncertain failures. Turning sync Off remains
available. A downgrade requires a future verified migration flow; clearing preferences
or restoring a task backup does not authorize a silent downgrade.

Optimized sync publishes immutable operation batches and periodically makes checkpoints,
with historical archives referenced separately. Manifest append order defines replay;
stable operation IDs prevent duplicate actions. Objects are verified before a
strong-ETag compare-and-swap manifest publication. Interrupted writes leave unreferenced
objects and retain local pending edits. No destructive garbage collection is added.
An initialized collection that loses its manifest fails closed instead of importing a
stale legacy copy. Independent acknowledged manifest receipts preserve unchanged-poll,
restore and undo behavior without changing legacy cursors.

Encrypted optimized objects use a versioned Argon2-protected vault-key envelope and
fresh AES-GCM nonces with collection/type/object context authentication. A one-entry,
expiring in-memory key cache amortizes password derivation; invalidation and lifecycle
changes release idle keys. Keys are never persisted in plaintext. Existing legacy
ciphertexts and password handling remain compatible.

Verified folder copying reconstructs committed optimized data, encrypts it for the
new collection identity, checks source stability and refuses conflicting destinations.
Optional settings are copied too. Source data and local pending edits remain intact;
local preferences change only after verified success. A failed partial copy may need
a different empty destination; it never authorizes overwriting an existing collection.

### Verification boundaries

Regression tests use disposable stores and mock HTTP/TLS/WebSocket servers. They cover
pool reuse, conditional/restart caching, pending edits, CAS conflicts, uncertain uploads,
ordered replay, checkpoints/archives, wrong keys, malformed objects, restore, undo,
folder copying, native scheduling/consent and push authentication/cancellation/fallback.
The dated F-075 entry in [PROGRESS.md](PROGRESS.md) records actual platform checks.
Real Nextcloud installations, suspended-device timing, physical-device acceptance and
the proposed 10× target require separate measurement.

## Historical 2026-10-10 evidence (F-058)

The following records its original checkout and measured scope. Its cache/scheduling
and Android availability descriptions are historical; F-075 above describes the current design.

F-058, B-100–B-103. Evidence recorded 2026-10-10 on the dirty
`task/sync-performance-recovery` checkout based on `200f686`. Local changes only.
All fixtures use temporary task stores and loopback servers, with synthetic contents.

## Scope and measured targets

The request is 10× faster sync, 2× reliability and 2× recovery across platforms.
These are acceptance targets for named workloads, not universal production claims.
The same Rust transport and orchestration feed Linux, macOS and iOS; Android has no
native client in this checkout. Its implementation and device verification remain Planned.

| Workload | Reference | Revised | Result |
|---|---|---|---|
| Ten complete shared-engine idle polls, 10,000 tasks, compression and encryption enabled | Uncached body polls, with the new metadata commit: 1.582 s | Validated polls, including store cloning and durable metadata commit: 136.146 ms | 11.6× faster complete engine path |
| Ten idle Nextcloud exchanges, 10,000 tasks, compression and encryption enabled | Full GET/decrypt/decompress/parse each time: 2.505 s | Validated conditional GET: 28.729 ms | 87.2× faster transport; body bytes 6,852,680 → 0 |
| Publish 1,000 offline LibreSync operations | Original per-operation journal serialization/rename: 13.235 s | One staged, durable batch: 54.271 ms | 243.9× faster publication |
| Twenty exchanges: ten healthy, ten with one injected HTTP 503 | Original single-attempt GET succeeds 10/20 | Bounded retry succeeds 20/20 | 2× successful exchanges in this specified fault matrix |
| Recovery from that single transient 503 | Failure exits the exchange; idle native polling is every 150 s | Worst same-exchange recovery: 262.698 ms | Under 0.3 s in the fixture; avoids waiting for another poll |

Timings are one local debug-profile sample on an Apple Silicon Mac. The engine reference
alternates otherwise equivalent output-compression preferences to invalidate its session;
both sides use the optimized metadata commit, making this a conservative comparison to
the old full-store save. The engine test includes admission, snapshot cloning, encrypted
HTTP exchange and durable timestamp persistence. It excludes Swift/GTK presentation,
whole-app startup and real network latency. The separate transport sample covers `momentum-sync`
without the engine clone or commit. LibreSync timing covers backlog publication, not discovery,
pairing, snapshot transfer or whole-engine incoming reconciliation. The reference
publication loop retains its original cheaper unsynced write; the new path also fsyncs
the file and parent directory. There is no production reliability-rate or physical-device
energy claim. Manual retry and the 10 s edit debounce can recover earlier than idle polling.
The 150 s comparison is existing scheduling policy, not a timed real-server outage.

## Behavior

- An engine retains a validated Nextcloud configuration/version/ETag in memory. Only
  unchanged stores with no pending edits use conditional GET. Credentials, encryption
  options, destination, version or validator changes require the body again. Restarting
  the process starts without a validation cache.
- A no-change exchange persists only the successful-sync timestamp. It preserves task
  files, pending edits, vector clocks, undo and cached indexes, including edits made while
  the request was in flight. The existing owner, generation and cancellation barriers stay.
- GET and upload-verification PROPFIND retry eligible transient errors up to three attempts,
  with 250/500 ms backoff inside the original total deadline. Cancellation interrupts the
  backoff. Authentication, TLS and damaged data fail immediately. Uncertain PUTs are not
  automatically replayed.
- Existing remote files require a strong ETag for conditional overwrite. A successful PUT
  must have a matching stored size and matching PUT/PROPFIND validators before local edits
  are acknowledged. Missing or changed validators retain pending edits and report recovery.
  Same-version remote replacements are adopted when their ETag changes.
- LibreSync publishes pending operations in one journal transaction. Inbound receipts,
  snapshot publication and pruning publish their memory changes only after persistence.
  Failed saves stay retryable; unchanged adapter loads skip journal writes. Error callbacks
  run after releasing the engine/provider locks.
- Invalid gzip is classified as a damaged remote copy, enabling existing replacement
  recovery. English/German upload errors accurately say that local edits remain queued.

No persisted format, provider policy, dependency, account requirement or sync interval
changed. The validation cache contains no new logged or persisted credentials.

## Repeat the evidence

```sh
cargo test --workspace --exclude momentum --all-features --all-targets
cargo test -p momentum-sync benchmark_ -- --ignored --nocapture --test-threads=1
cargo test -p momentum-p2p benchmark_offline_publish -- --ignored --nocapture
cargo test -p momentum-core --all-features benchmark_idle_engine_exchange -- --ignored --nocapture
cargo check -p momentum --tests
python3 ios/scripts/test.py prepare
swift test --package-path macos/Packages/MomentumKit
python3 ios/scripts/test.py fast
python3 ios/scripts/test.py transport \
  --destination 'platform=iOS Simulator,id=YOUR_TEST_SIMULATOR'
```

The ignored benchmarks stay out of ordinary test runs. Regression tests cover failed
verification, mismatched validators, same-version replacements, transient reads,
cancellation/deadlines, concurrent edits, metadata persistence failures, failed journal
receipts, snapshot retry and callback reentrancy. The iOS transport lane exercises real
Swift → UniFFI → Rust → HTTP/disk and two real LibreSync peers in isolated stores.
See [PROGRESS.md](PROGRESS.md) for completed platform checks and remaining boundaries.

## Remaining platform acceptance

Linux requires GNOME runtime checks on a supported Linux environment. Apple platforms
require disposable hosted Nextcloud/TLS and separate-device LibreSync acceptance for
network behavior outside loopback, plus physical-device/background and battery evidence.
The changed recovery text still needs spoken accessibility acceptance. Existing unrelated
deferred checks are not resumed by this change.

Android must use the same core through native bindings, platform credential storage,
one selected provider, offline persistence, actionable status/retry, and lifecycle-aware
background limits. Repeat the fault matrix and native two-device convergence there when
its approved frontend exists; Rust source portability alone is not Android app verification.
The shared Rust/UniFFI code checks for `aarch64-linux-android` with installed Rust 1.91.1
and NDK 27.2/API-26 compiler tooling; that test-tool choice does not establish the eventual
Android app's minimum SDK, library linkage or runtime behavior.

Protocol references: [HTTP conditional requests](https://www.rfc-editor.org/rfc/rfc9110.html)
and [Nextcloud WebDAV properties and response validators](https://docs.nextcloud.com/server/stable/developer_manual/client_apis/WebDAV/basic.html).
