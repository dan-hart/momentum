# AlwaysOn performance and recovery

Measured on December 20, 2026 (Central time). Baseline is LibreSync
`f192dfaaa3adb2191f13e68104ba338751fcd8f7`. After uses the local
`task/alwayson-fast` implementation with incremental storage enabled on all
three sessions. No user profiles, native UI or external services participated.

## Single-edit delivery

Time starts before the writer imports a new operation and ends when the reader
returns its committed value. Both clients pair only to the hub. Each sample
includes the two transfers, authentication and durable storage at all three
sessions. Times use loopback on one machine. They exclude device wake-up,
transport over a VPN, the application applying its inbox and UI rendering.

| Host | Starting ops | Before median | After median | Time saved | Speedup | Worst after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Mac | 10,001 | 2,219.39 ms | 59.06 ms | 97.3% | 37.6× | 81.56 ms |
| Mac | 20,001 | 2,883.48 ms | 57.13 ms | 98.0% | 50.5× | 74.68 ms |
| NAS | 10,001 | 28,649.15 ms | 657.91 ms | 97.7% | 43.5× | 2305.68 ms |

[Raw timings](samples.csv) include intermediate milestones measured from the
same starting instant. Mac runs used 11 edits per case on Apple silicon.
NAS runs used five edits per case in disposable Linux x86-64 build
containers on the NAS. Each test used the same synthetic Momentum fixture,
varied arrival intervals and fresh scratch storage. The test compared every
operation value at all three participants before teardown. These small
samples describe this run only. The two after medians on Mac are close enough
that their order is not evidence that larger histories sync faster.

## Bulk import and cost

On the Mac the single initial transfer through both hops took 2.507 s before
and 1.223 s after for 10,001 operations. At 20,001 it took 4.899 s before and
2.368 s after. Each bulk measurement is one observation.
On the NAS the first transfer took 37.079 s before and 17.292 s after
(53.4% less time, 2.14×). Its live hub directory grew from 26.9 MB to
82.7 MB. The slowest edit in the optimized NAS run still took 2.31 s.
Disk contention, scheduling and network delays can all affect delivery.

Disk space is the main measured trade-off. With 20,001 operations on Mac,
the hub's live directory immediately after import grew from 53.9 MB to
165.2 MB including SQLite and the write-ahead log. This is not a measurement
of storage after checkpoint and shutdown. Recovery copies need additional
space. The incremental writer still authenticates a list of active revisions
on each commit. It avoids rewriting unchanged record bodies and retained
recovery snapshots.

## Reproduction

Use the same harness on both revisions. At the baseline, copy
`crates/libresync/tests/alwayson_perf.rs` into that checkout first and omit
`--features incremental`. The four unknown-feature warnings on the original
revision are expected. Run release builds without concurrent compilation.

```sh
for size in 10000 20000; do
  PRELOAD=$size SAMPLES=11 cargo test --locked --release -p libresync \
    --features incremental --test alwayson_perf -- --ignored --nocapture
done
cargo test --locked --release -p libresync --features incremental --test alwayson_perf
cargo test --locked --release -p libresync-alwayson-daemon --features momentum-server --test momentum
```

PRELOAD sets the largest initial zero-based index. For Linux the same harness
was built with `--no-run --target x86_64-unknown-linux-musl` and run with
`PRELOAD=10000 SAMPLES=5` and `--ignored --nocapture`. The build container
used its own filesystem and no external network. The live database was never
used for testing.

## Reliability checks

- Reopen after abrupt exit, verify 10,001 committed records, replay duplicate
  operations and test conflicting input without partial publication.
- Send a tombstone, stop the writer and restart the hub before connecting
  a reader. Check all records, the deleted value and the stored receipt.
  Storage by the hub never implies the application has applied the change.
- Inject an SQLite transaction abort before the head update. Verify the old
  state, fenced writes and successful reopen. Reject damaged, swapped or
  missing rows, missing state with surviving identity and incompatible journals.
- Preserve an approved pre-merge snapshot across edits and restart. Prune it
  independently without losing any active records.
- Exercise the daemon's local QR generation, cancellation, directory
  permissions and process restart. Separately, on the Mac, Apple Vision
  decoded the daemon's SVG-rendered QR for two disposable Rust clients. The writer went offline after receiving its durable acknowledgment.
  The test killed and restarted the daemon before pairing the reader. All 10,001 records matched
  in three consecutive runs.

The default and all-feature release workspace suites passed on macOS, as
did Clippy with warnings denied and rustfmt. The six non-benchmark tests in
`alwayson_perf` also passed in the Linux NAS container.

These checks do not simulate physical disk loss or a whole-host power outage.
The mounted volume needs an independent backup once it contains live data.
