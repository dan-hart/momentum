# Momentum for iOS

Native SwiftUI client of the shared Rust engine. Minimum iOS/iPadOS 26; development
uses Xcode 27 and XcodeGen. The app has Today, Upcoming, Search and Settings tabs with
projects, tags, Morning/Evening and the archive behind Lists; View Options on every list
(grouping, sorting, the Upcoming range and a Compact layout); pull to refresh; Nextcloud
and LibreSync with background sync; backups; notifications; and the shared Shortcuts
actions. It is built from source and tested on a real iPhone. Internal TestFlight
distribution is configured; public App Store distribution remains future work. The
[parity checklist](../docs/IOS-PARITY-CHECKLIST.md) and
[progress ledger](../docs/PROGRESS.md) record verification and the remaining gaps
against the desktop apps.

Current mobile sync choices are Off, Nextcloud, and LibreSync. Only the selected
provider owns the shared store or runs transport work.

## Build

Use the repository's Rust/LibreSync setup described in the [Mac build guide](../macos/README.md).
Install the Apple targets with rustup:

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
./ios/scripts/build-core.sh --debug
xcodegen generate --spec ios/project.yml
python3 macos/scripts/build-env.py xcodebuild -project ios/Momentum.xcodeproj -scheme Momentum \
  -configuration Debug -destination 'generic/platform=iOS Simulator' \
  CODE_SIGNING_ALLOWED=NO build
```

The shared builder regenerates UniFFI and publishes one XCFramework containing Mac,
iOS device, and simulator libraries. The generated Xcode project and binary artifacts
are ignored. Device installation requires normal local signing configuration.

The app embeds the `MomentumShare` share extension. Both targets declare the App Group
`group.com.codedbydan.Momentum` under `entitlements.properties` in `project.yml`; XcodeGen
writes `Momentum/Momentum.entitlements` and `MomentumShare/MomentumShare.entitlements`
from those properties on every generate, so edit the spec, not the files. The extension
leaves shared items in the group container and the app imports them when it next comes to
the foreground. Simulator builds embed the group without any provisioning. Device builds
need the group and both App IDs registered on the signing team (Xcode automatic signing
with a team, or `asc web app-groups`), otherwise the wildcard team profile is rejected
with "doesn't support the App Group". The extension links the Rust core only for drafting
the title and notes and never opens the task store.

## Internal TestFlight

The requested App Store Connect identity is `com.codedbydan.Momentum`; the embedded
share extension uses `com.codedbydan.Momentum.Share`. Both require App Store signing
profiles with `group.com.codedbydan.Momentum` assigned on the same personal signing team.
The App Store Connect name is **Momentum Tasks!** with the subtitle
**Open-Source To-Do List**. The installed app and share extension display
**Momentum**.
Changing the bundle ID creates a separate iOS app identity from earlier development
builds; preparing a build does not migrate or alter those installations' local tasks.

Use `asc xcode archive` and `asc xcode export` to produce the signed IPA, then
`asc publish testflight --app APP_ID --ipa PATH --group GROUP_ID --wait` for an internal
group. Confirm the app's bundle ID/account, signed app and extension entitlements,
version/build, completed processing, and the group's internal-test access before
reporting availability. An unsigned build is a compilation check only. Keep certificates,
private keys, profiles, and upload receipts outside the repository.

Create the final archive with signing enabled for both targets. Exporting an unsigned
archive with valid profiles can produce signatures that omit the source App Group
entitlement; check the actual signed app and extension, not just their profiles. The
2026-10-10 upload preparation reproduced this omission and verified the corrected
signed archive/IPA before upload.

The shipping bundles include privacy manifests for their private preferences and
private/group file access; the app also declares user-selected backup file access.
Sync implements standard encryption in Rust libraries, so answer the beta encryption
questions from that implementation rather than assuming encryption is OS-only.
The 2026-10-23 patch build **0.4.13 (414)** is available in the personal-account
[Internal TestFlight app](https://appstoreconnect.apple.com/apps/6821523171/testflight).
The dated [F-059/B-104 progress record](../docs/PROGRESS.md) records server acceptance
and the remaining device QA. This manual iOS flow is separate
from the desktop Release workflow.

## Isolated verification

Use the [fast iOS testing guide](TESTING.md) for the incremental package lane,
in-process SwiftUI view tests, filtering, timing and optional coverage. The default
command is `python3 ios/scripts/test.py` after one initial `prepare` run. The
recommended quick gate is `python3 ios/scripts/test.py unit --destination
'platform=iOS Simulator,id=YOUR_TEST_SIMULATOR'`; it runs portable code tests and
real SwiftUI rendering without launching the app.

```sh
swift test --package-path ios/Packages/MomentumMobile
python3 ios/scripts/localize.py --sync /path/to/ios-derived-data
```

The iOS project deliberately has no XCUITest targets. Native UI coverage uses XCTest,
`UIHostingController`, production SwiftUI source and isolated stores/preferences in a
minimal simulator host. It does not use ViewInspector or a physical device. `--demo`
continues to provide the separate disposable preview store and must not enable
transport or use personal sync credentials.

## Nextcloud sync

1. Open **Settings → Sync → Sync Provider** and select **Nextcloud**.
2. Enter your Nextcloud website address, username and app password. The setup
   explains how to create the app password under Nextcloud Personal settings →
   Security. **Advanced Nextcloud options** contains the sync folder, encryption,
   compression and upgrade tools. Use your other devices’ existing folder and
   encryption password when connecting to existing tasks.
   Momentum requires HTTPS for remote servers and accepts HTTP only for an isolated
   localhost test server. Login details, query strings and fragments do not belong
   in the server URL.
3. Set **When to sync** as needed, then **Save Connection** (also available in the
   navigation bar while there are unsaved edits).
   **Connection Saved** confirms that the connection details were stored; it does
   not claim that a server exchange succeeded.
4. Choose **Test Connection** to verify the saved server and credentials without
   uploading or downloading tasks. A missing Momentum folder is accepted when the
   authenticated account root is reachable because the first sync can create it.
5. Choose **Sync Now**. Check **Last Successful Sync** and **Pending Changes**.
   If an exchange fails, the Sync screen names the problem in one sentence (for
   example "The copy on the server is damaged" or "Sync took too long to finish"),
   says what to do, shows when it last tried, and keeps the technical message
   behind **Details**. Choose **Try Again** after correcting the connection. When
   the copy on the server is damaged, **Replace Server Copy…** publishes this
   device's tasks after confirmation and keeps the damaged file on the server as
   `sync-data.json.damaged`.

When sync is enabled, task lists end with one compact status link such as **Last
synced just now**, **Syncing…**, or **Sync needs attention**. Tap it to open Sync
settings and recovery. Detailed provider, pending-change and linked-device state stays
on the Sync screen instead of occupying primary task-list space.

Connection details are stored in the device Keychain. Automatic sync combines edits
and periodically checks for changes while the app is active. Exchanges stop when
the app leaves the foreground; local edits remain available offline. Selecting
**Off** retains both local tasks and the saved connection.

If sync reports `failed to lookup address information` or `nodename nor servname
provided, or not known`, check the saved server URL and open that server's
`/status.php` page in Safari on the same iPhone. If Safari also cannot find the
server, restore the phone's DNS/network connection before retrying Momentum.
Private Tailscale server names require working Tailscale DNS; a Connected label
alone does not prove name resolution works. Disconnecting and reconnecting the
existing Tailscale connection can recover a stalled resolver. See
[Tailscale's DNS troubleshooting](https://tailscale.com/docs/reference/troubleshooting/resolve-domain-names-failure).
Then use **Test Connection** and **Sync Now**, and confirm a new **Last Successful
Sync**, cleared errors, and the expected **Pending Changes** count. Keep the saved
credentials, encryption password and sync folder intact during this diagnosis.

## LibreSync

1. Open **Settings → Sync → Sync Provider** and select **LibreSync**.
2. Open **Nearby Devices** on both Momentum devices. Each device shows a temporary
   six-digit pairing code and discovers reachable peers while this screen is open.
3. Select the other device, enter its code, and choose **Link**. Linked devices and
   last-sync state remain visible, and **Unlink** requires destructive confirmation.
4. Choose **Test Connection** to start or join an outbound exchange and wait for that
   exact cycle. The result cannot be satisfied by inbound work or a different sync.

LibreSync exchanges encrypted task data directly between linked peers while Momentum
is open. The lifecycle starts only for the selected foreground provider, stops and
drains on provider/background/restore transitions, reuses its Keychain-backed identity,
and requests an immediate exchange each time a linked listener starts. Local
edits coalesce before syncing. Manual **Sync Now** remains available. See
[link editing and Tailscale](../docs/P2P.md#editing-a-link) for routing options.

Low Power Mode pauses automatic sync and discretionary Spotlight/background-refresh
work. **Sync Now**, task editing and already scheduled local notifications remain
available. Automatic work resumes when Low Power Mode turns off.

Nextcloud automatic sync uploads edits 10 seconds after they settle and polls every 150 seconds
while the app is open; pulling down any list reloads it and runs one exchange right away.

**Sync in the background** (Settings › Sync, on by default) asks iOS for an occasional
background wake, at most every 15 minutes and only when iOS decides, that runs one
bounded Nextcloud exchange without the app on screen. It applies only while the saved
connection syncs automatically and Low Power Mode is off; an expiring wake cancels the
exchange without recording a failure. LibreSync stays a foreground transport.

Production-source setup/recovery, real Rust HTTP exchanges, and real two-peer
LibreSync sockets have passed on iOS 26.5 and 27 with isolated stores and Keychain
identities. The transport lane also contains an opt-in hosted HTTPS Nextcloud test;
it skips unless all `MOMENTUM_NEXTCLOUD_TEST_*` variables identify a disposable
folder. Physical-device acceptance and spoken VoiceOver checks remain open. Saved-connection layout and
rendered contrast pass the recorded simulator scope; see B-038/B-067 in the
[bug ledger](../docs/BUGS.md).

## Appearance

The default base accent is #FF6600. Custom accent choices come exclusively from
[DHFlatUIColors](https://github.com/dan-hart/DHFlatUIColors), pinned to revision
`821b077fc94ba45422ded8f38ee5b532dbabfd3e`, licensed GPL-3.0. Palette attribution:
[Flat UI Colors](https://flatuicolors.com/). No transitive package dependencies.
The picker offers AsNeeded’s nine curated colors in spectrum order, without country
groupings: Alizarin, Carrot, Orange, Emerald, Turquoise, Peter River, Amethyst,
Pomegranate, and Green Sea. Retained choices keep their saved IDs; retired choices
resolve to Momentum Default. The exact chosen base is shown in Settings. Momentum Default stays exactly
#FF6600 in both light and dark mode, including Increase Contrast, by user request.
Filled default actions use white text and symbols in both appearances. Increase
Contrast is the only exception and uses calculated contrasting ink. Exact orange text on light surfaces is not
a claim of WCAG text contrast. Custom colors adapt
to normal/increased contrast. Tests cover these policies and invalid saved choices. Body text uses semantic system colors, and selection includes a
checkmark and accessibility state.

The iOS icon is the editable [MomentumIcon.icon](Momentum/Resources/MomentumIcon.icon)
Icon Composer document. Its default appearance preserves the orange background and
white checkmark/motion motif. Dark appearance uses Apple's charcoal-to-black gradient
and an exact sRGB #FF6600 checkmark. The system provides edge treatment, corner masks,
and tinted/clear appearances; the artwork fills the background without baked margins.
See [icon design and export notes](Design/README.md) for previews and verification.
App/icon source remains under the repository's GPL-3.0-or-later notices.

## Automation

The iOS target compiles the same App Intents declarations as macOS: Create Task,
Find Tasks, Set Task Completed (including reopen), Plan Tasks for Today and Open
Task. Their parameters, task/project entities and results are shared. Task mutations
run on the app's existing engine actor and refresh visible lists and notifications;
Open Task waits for an in-progress capture/editor instead of replacing its draft.
Mobile actions require authentication. Dated native Shortcuts evidence is retained in
the progress ledger, but its former XCUITest/AppIntentsTesting targets were removed by
the 2026-09-18 testing decision. Current units cover action mapping, shared-engine
ownership and mutations. Shortcuts discovery/presentation, cold/background invocation
and locked-device behavior are manual system-acceptance boundaries.

`momentum://` supports `add`/`create-task` with
`title`, optional `notes`, `due` (`yyyy-MM-dd`) and comma-separated `tags`, plus
`complete-task?title=…`. Percent-encode parameter values. URL creation follows the
desktop convention: without `due`, the task is unscheduled. Receiving a URL while
Momentum is open preserves the selected tab.

## Apple Reminders

Settings → Apple Reminders offers optional one-time import and automatic one-way
import from a selected list, disabled by default. Connect explicitly requests access.
Only incomplete reminders are imported into Inbox; Apple Reminders remains unchanged.
Automatic import checks while Momentum is active and when it reopens. iOS does not
guarantee imports while Momentum is closed. See [mapping, verification and identity
limits](../docs/APPLE-REMINDERS.md).

See the [Settings and daily-view guide](../docs/SETTINGS.md) for the native Settings
overhaul, search discovery, About, completion messages and sound auditioning.

### Build environment privacy

Use the guarded command-line examples above. The shared core builder and packaging/
test scripts drop unrelated shell credentials before invoking build tools. Raw
`xcodebuild` or Xcode launched from a credential-bearing shell can still log scheme
pre-action environments; launch Xcode from a clean desktop environment or use the
CLI launcher. See [Apple build environment isolation](../docs/BUILD-ENVIRONMENT.md).
