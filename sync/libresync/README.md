# Momentum Sync server

This directory is an independent Rust workspace for the self-hosted AlwaysOn
server. Start here for the [Docker setup and QR commands](contrib/momentum/README.md),
[benchmark results](contrib/momentum/BENCHMARKS.md) and [raw timings](contrib/momentum/samples.csv).

## Source and scope

The core and daemon come from [LibreSync 0.8.0](https://github.com/dan-hart/LibreSync/tree/f192dfaaa3adb2191f13e68104ba338751fcd8f7)
plus the local `task/alwayson-fast` changes tested on December 20, 2026.
The two crates include the exact server source, build recipe, synthetic data
and recovery tests. Their [AGPL-3.0-only license](LICENSE) applies. The standalone
workspace omits the upstream CLI, SDK bindings, demos and tray application.
Its lockfile contains the remaining dependency graph. The upstream history in
[CHANGELOG.md](CHANGELOG.md) also describes those other products.

Cargo builds the server from this directory. Run the following checks here.

```sh
cargo test --locked --release --workspace --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
```

Run the consumer check from the Momentum repository root with the
[direct transport source](../../docs/P2P.md#building) prepared.

```sh
cargo test --locked -p momentum-p2p alwayson_records_replay_once_and_match_the_bootstrap_task
```

## Client compatibility

The server accepts managed pairing v2. It uses a separate encrypted SQLite
store with full synchronous commits. Each change preserves the other record
bodies and retained pre-merge snapshots. Connect only with a compatible
managed client. The server is a trusted peer and holds private key files.

Momentum's four apps still use the existing direct device transport and
Nextcloud. The six-digit direct link screen cannot redeem a server QR code.
The shared test verifies operation, tombstone and snapshot decoding. Native
enrollment, merge review, application receipts after durable writes, restart
and provider switching still need app integration and device testing.

See [security boundaries](SECURITY.md), [managed sessions](docs/MANAGED-SESSION.md)
and the [wire protocol](docs/PROTOCOL.md). The upstream
[integration notes](docs/MOMENTUM-MANAGED-MIGRATION.md) describe an older
source revision. Do not apply that patch to the current apps or reuse existing
data directories for the managed server.
