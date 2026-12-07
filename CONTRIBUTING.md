# Contributing

- Build with GNOME Builder (open the folder, press Run) or with the commands in the README. First put a LibreSync checkout next to the workspace: `ln -s ../LibreSync libresync-src` (see `docs/P2P.md`).
- Run `cargo fmt -p momentum -p mo -p momentum-model -p momentum-oplog -p momentum-store -p momentum-sync -p momentum-p2p` before committing (not `--all`, which would also reformat the LibreSync checkout); CI checks formatting and builds the Flatpak for x86_64 and aarch64.
- Before changing UI, read [DESIGN.md](DESIGN.md) and the guidance for each affected
  platform. Reuse the platform's existing components and theme. Update the guide in
  the same change when introducing or revising a shared pattern or a platform-specific
  design decision.
- For the GTK app, follow the [GNOME Human Interface Guidelines](https://developer.gnome.org/hig/).
  Use standard widgets, keep styling in the existing stylesheet, preserve full
  keyboard access, and give icon buttons tooltips.
- For the GTK app, every user-visible string goes through `gettext` (Rust) or `_("…")` (Blueprint), and every file with strings is listed in `po/POTFILES.in` (`build-aux/check-potfiles.sh` enforces it in CI). Regenerate `po/momentum.pot` with the change that adds strings; see `docs/TRANSLATING.md`.
- For the GTK app, every icon-only control gets a tooltip and an accessible label; run `build-aux/a11y-dump.py` against the open app before sending UI changes. See `docs/ACCESSIBILITY.md`.
- Every change comes with tests: reducer and model rules in their crates, UI behaviour in `crates/app/src/tests/ui.rs`. Run `build-aux/test.sh` before pushing; CI runs the same suite headless. See `docs/TESTING.md`.
- Sync-format changes must preserve the established task/backup/sync formats; add a test in `crates/momentum-sync/src/feature_tests.rs` against the in-process WebDAV mock (`mock_dav.rs`).
- License is GPL-3.0-or-later with SPDX headers (see `REUSE.toml` for files that cannot carry one); there is no contributor license agreement.
- Releases: `build-aux/release.py bump X.Y.Z`, commit, push a `vX.Y.Z` tag. One workflow then runs every test and publishes the GitHub Release with all binaries, the Homebrew tap, the signed Flatpak repository on `gh-pages` and the Flathub update. See `docs/RELEASING.md`.
