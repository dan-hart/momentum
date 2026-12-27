# Momentum Sync on Docker

This AlwaysOn server hosts one managed Momentum space. It speaks LibreSync
managed pairing v2. Momentum builds using the legacy 0.6 Engine need a client
update before they can scan this invitation. The server does not import a
legacy store or connect to accounts.

## Build and start

Build on a Linux machine with Cargo, a Rust toolchain supporting the lockfile,
and the musl C compiler for the target. The example builds for x86-64.
The package script sends Docker just a static executable, its license and the
Dockerfile. Run these commands at the repository root.

```sh
rustup target add x86_64-unknown-linux-musl
CC_x86_64_unknown_linux_musl=musl-gcc cargo build --locked --release \
  -p libresync-alwayson-daemon --features momentum-server --target x86_64-unknown-linux-musl
contrib/momentum/package.sh target/x86_64-unknown-linux-musl/release/libresync-alwayson-daemon | gzip -n > backend.tar.gz
docker build --network none -t momentum-sync:local - < backend.tar.gz
```

For a separate host, copy the tar and compose.yaml to the host, verify the
tar checksum, and run the Docker build there. Keep matching source available.
The Compose file uses the local image and does not pull from a registry.

Use a **fresh, dedicated directory** on local persistent storage with locking
and fsync support. The example assumes ordinary Docker UID mapping. Use the
mapped UID for rootless Docker. Select a private host IPv4 address reachable
from every device. Keep the same address and restrict TCP 52345 to trusted
devices. The container advertises the mapped host address and disables mDNS.

```sh
cd contrib/momentum
export MOMENTUM_IP="$(tailscale ip -4)"
export MOMENTUM_DATA=/srv/momentum-sync/data
sudo mkdir -p /srv/momentum-sync
sudo mkdir -m 700 "$MOMENTUM_DATA" && sudo chown 65532:65532 "$MOMENTUM_DATA"
docker compose up -d --no-build
docker exec momentum-sync /momentum-sync momentum status
docker exec momentum-sync /momentum-sync momentum pair
```

Use the same environment for future Compose commands. The image runs as
UID/GID 65532 with a read-only root and a writable /data mount. Docker sends
SIGINT for orderly shutdown. A health check queries the running session over
its owner-only Unix socket. Health alone does not prove a peer applied changes.

## Pair and monitor

Scan the QR in a compatible managed client. Use a wide terminal with light text
on a dark background or use `pair-svg` in a private viewer. Each invitation
is a five-minute secret. Generating another replaces it. Do not log, share
or save the output. No active invitation is printed on server startup.

Use `docker exec momentum-sync /momentum-sync momentum COMMAND` for local
administration. There is no network administration interface.

- `status` returns whether the session runs and counts linked devices and reviews.
- `cancel` closes pairing. It does not revoke a completed enrollment.
- `review` shows pending merges, peer display names, counts and review tokens.
  Names alone do not authenticate a device.
- `combine TOKEN` accepts the exact reviewed merge. Use `decline TOKEN` to
  reject it. Both populated sides may need review. Resolve stale previews by
  reviewing again. There is no automatic overwrite.

## Recovery and limits

The server is a trusted peer with owner-only plaintext **key files** and an
encrypted SQLite store. Protect the entire volume and backups. Keep existing
clients and their data until independent verification. Never point a legacy
binary, a second server or a file synchronization tool at the live directory.

Stop the container cleanly before copying the whole data directory, including
keys, session marker, database and any WAL files. Preserve permissions. Keep
an independent encrypted backup, test restores offline and mount the restored
directory at the same /data path. Do not restore only a database, start a
blank replacement on a missing mount, or run the restored identity alongside
the live one. After a storage error, check the volume and backup before
reopening. Never delete the marker to force initialization.

The complete export still has a 128 MiB limit and a 100,000-record cap.
The server retains up to five pre-merge snapshots. Initial transfers, the
WAL, snapshots and simultaneous peers need extra memory and disk. The sample
1 GiB container limit is a starting point for small personal workloads.
See [benchmark and recovery checks](BENCHMARKS.md).
