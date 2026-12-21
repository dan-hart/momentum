<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- Copyright (C) 2026 Dan Hart -->
# Sync with nearby devices

Momentum can sync directly between your devices on the same network, without a server,
using [LibreSync](https://github.com/dan-hart/LibreSync) as the transport. Choose LibreSync or Nextcloud as the active provider; they do not run together.
Switching providers retains tasks, pending changes and saved connections. Changes
received through LibreSync can be uploaded later if you switch to Nextcloud.

## Using it

1. On **both devices**, open Settings → Sync, choose **LibreSync**, then open
   **Nearby Devices** or **Manage Devices**. Allow local network access if asked.
   Keep both apps open.
2. On just **one device**, choose the other device's name. Enter the six digits
   shown on the other screen and select **Link**.
3. Look for the name under linked devices. Add a task and check that it appears
   on the other screen. Mark it done there to check the return trip.

A code works once and expires after five minutes. If necessary, request another
code or reopen the device list. If the device identity changed after a reinstall,
confirm you have the right device before unlinking and pairing it again.
Only link devices whose tasks you want to combine. Release and Devel builds
can see each other.

### If the other device is missing

- Check that both apps are open on the same LAN or on a reachable tailnet.
  Use **Link by IP address**. On the other device, look for its addresses
  in the device list or IP entry panel. Enter its LAN address or its Tailscale
  IPv4 address (usually starting with `100.`) and its code. Include the
  displayed port after the colon. Omitting it uses TCP 52345.
- If only one device has a different port, have that device **show** its code
  and enter its address and port on the device using 52345. Without multicast,
  the receiver initially assumes that the initiator listens on 52345. If both
  have custom ports, initiate a link in each direction to save both routes.
- Allow the selected TCP port between the devices. There is no need to
  publish a port to the internet. Sync Now retries a missed exchange.
  Mobile systems may pause the listener when the app leaves the foreground.

## What travels

- **Operations, not files.** Every change is one of Momentum's operations (the same ops
  the Nextcloud sync uploads). Each becomes one immutable LibreSync record keyed by the
  op id, so records never conflict and last-writer-wins on the transport loses nothing.
  The receiving device applies the typed action through `momentum_oplog::apply`, exactly like a
  local change, and queues it for a future Nextcloud upload if that provider is selected later,
  unless the server already has that op id.
- **A bootstrap snapshot.** Each device publishes a gzip-compressed snapshot of its whole
  state (at most once a minute, only when it changed). A device syncing for the first time
  adopts the newest snapshot if it has no tasks of its own, otherwise merges in the
  entities it does not have; after that only ops are applied.
- **Tombstones after 30 days.** A device tombstones its own ops older than `KEEP_DAYS`,
  so the shared state stays bounded; later joiners rely on the snapshot.

Everything is end-to-end encrypted by LibreSync (XChaCha20-Poly1305 with a per-app key
exchanged at link time, TLS with pinned self-signed certificates on the wire). The app
key and device certificate live in the keyring beside the Nextcloud password; the engine
state (`state.bin`), op journal and device list live in `p2p/` under the data directory.

## Network

- TCP on port 52345 (any free port if that one is taken, for example a Devel build next to
  the release) and multicast UDP 5353 for mDNS discovery. Fedora Workstation's default
  firewall zone allows both; on Fedora Server or with ufw open them as described in
  LibreSync's `docs/PACKAGING-LINUX.md`.
- Only devices with the same app id (`io.github.dan_hart.Momentum`, shared by Devel and
  release builds) are discovered.
  This is a cross-platform protocol identifier, independent of the macOS bundle ID
  `com.codedbydan.Momentum`.
- Try saved addresses first. Discovery retries missed peers. The listener learns the
  authenticated IP, never the ephemeral source port. Pairing by IP works without
  an initial LAN meeting. The existing task, journal and wire formats are unchanged.

## Building

LibreSync is AGPL-3.0-only and not on crates.io, so the crate is a path dependency on a
checkout next to the workspace at `libresync-src` (a git dependency would also work now
that the repository is public; the checkout keeps one pinned copy for cargo, meson and
flatpak-builder alike):

- locally: check out v0.6.0, then `ln -s ../LibreSync libresync-src` (the directory is gitignored);
- in CI: `actions/checkout` of `dan-hart/LibreSync` at the pinned tag into
  `libresync-src` (a `LIBRESYNC_TOKEN` secret is only needed if that repository were
  private; it is public);
- in the Flatpak manifests: a second `dir` source copies `../libresync-src` into the build.

`crates/momentum-p2p` is the only crate that talks to LibreSync; the app sees `P2p`, `Event`,
`LinkedDevice` and `OpRecord`. `cargo test -p momentum-p2p` runs two nodes on localhost: wrong
code refused, link, exchange both ways, bootstrap a third device, unlink.

For scripted testing, `MOMENTUM_P2P_CODE=123456` (Devel builds only) opens the pairing
window with that code at startup, and `cargo run -p momentum-p2p --example peer` is a minimal
command-line device: `peer DIR link ADDR CODE`, `peer DIR push "title"`,
`peer DIR sync`, `peer DIR inbox`.


The [build adapter](../build-aux/libresync/build.rs) copies the pinned Rust sources
into Cargo's private output directory and applies [network.patch](../build-aux/libresync/network.patch)
with the system `patch` tool. This keeps the verified AGPL source tree intact.
The backport separates inbound approval from outbound code entry, reports incoming
links, exposes interface addresses, enables TCP_NODELAY and bounds listener shutdown.

## Repeating the two-host test

For an automated check in a disposable Linux VM, run
`cargo test --release -p momentum-core --lib --no-run`, then pass the printed
binary path to `python3 build-aux/test-libresync-network.py`. It uses noninteractive
sudo for two temporary network namespaces and runs both peers as the invoking user.
The namespaces have only loopback and one virtual cable. The second case uses
overlay-range addresses without connecting to a real tailnet.

On two **isolated** test hosts with no active Momentum data, build with
`cargo test --release -p momentum-core --lib --no-run`. Run the printed executable
on the first host with `routed_two_host_exchange --ignored --nocapture --test-threads=1`.
Within 30 seconds run the same command on the second host with
`MOMENTUM_TEST_PEER=discover` for LAN discovery or set it to the first host's IP
and printed port for direct pairing. Enter the test code on the second host's
standard input. Keep disposable codes out of shared logs. Both processes exchange
four tasks automatically and reopen their private stores. See also the
[performance comparison](SYNC-PERFORMANCE.md) and the Android
[two-emulator runner](../android/scripts/test_libresync_two_emulators.py).
