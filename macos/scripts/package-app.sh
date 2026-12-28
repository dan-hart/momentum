#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Dan Hart
#
# Builds the release app and packages it the way a GitHub Release ships it:
#   <out>/Momentum-vX.Y.Z-macos.zip           the app, mo inside Contents/MacOS
#   <out>/mo-vX.Y.Z-macos-universal.tar.gz    the command line on its own, for Homebrew
#
#   macos/scripts/package-app.sh [out-dir]    # default: dist
#
# Distribution requires a full Developer ID Application identity and APPLE_TEAM_ID.
# Source compilation remains available independently of this distribution packager.
# Complete API-key notarization inputs are required; the ticket is stapled before zipping.
# REQUIRE_UNIVERSAL=1 fails the build unless both Apple architectures are in the binary.
set -eu
cd "$(dirname "$0")/../.."
ROOT=$PWD
# A release needs rustup's toolchain: the second Apple target for a universal binary, and
# a cargo that builds with an explicit --target (a Homebrew cargo is not guaranteed to).
export PATH="$HOME/.cargo/bin:$PATH"
OUT=$(mkdir -p "${1:-dist}" && cd "${1:-dist}" && pwd)
VERSION=$(build-aux/release.py version)
RELEASE_IDENTITY=$(build-aux/release.py identity)
RELEASE_TAG=$(printf '%s' "$RELEASE_IDENTITY" | python3 -c 'import json,sys; print(json.load(sys.stdin)["tag"])')
RELEASE_BUILD=$(printf '%s' "$RELEASE_IDENTITY" | python3 -c 'import json,sys; print(json.load(sys.stdin)["build"])')
IDENTITY=${MACOS_SIGN_IDENTITY:-}
TEAM=${APPLE_TEAM_ID:-}
DERIVED="$ROOT/build/macos-release"
APP="$DERIVED/Build/Products/Release/Momentum.app"
python3 macos/scripts/release-signing.py preflight

# Xcode resolves the MomentumCore package before any build phase runs, so the
# xcframework and bindings must exist first: release profile, every installed target.
echo "== Momentum $VERSION: build the core"
macos/scripts/build-core.sh

# Xcode's Release configuration links arm64 and x86_64; build only what the core has, so
# a Mac without the second Rust target still packages (REQUIRE_UNIVERSAL catches it in CI).
# build-core.sh stages `mo` from the same Mac targets as the library, so its slices are
# the core's architectures.
CORE_ARCHS=$(lipo -archs "$ROOT/target/xcframework-stage/mo")
echo "   core architectures: $CORE_ARCHS"

echo "== xcodegen"
(cd macos && xcodegen generate >/dev/null)

echo "== xcodebuild Release (identity: $IDENTITY)"
# The identity may contain spaces ("Developer ID Application: Name (TEAM)"): pass the
# settings as separate arguments rather than a word-split string.
set -- CODE_SIGN_STYLE=Manual "CODE_SIGN_IDENTITY=$IDENTITY" CODE_SIGN_INJECT_BASE_ENTITLEMENTS=NO \
  MOMENTUM_DISTRIBUTION_CHANNEL=direct "MOMENTUM_UPDATE_PUBLIC_KEY=${SPARKLE_PUBLIC_KEY:-}"
set -- "$@" "DEVELOPMENT_TEAM=$TEAM" OTHER_CODE_SIGN_FLAGS=--timestamp
mkdir -p "$DERIVED"
LOG="$DERIVED/xcodebuild.log"
: > "$LOG"
chmod 600 "$LOG"
if ! /usr/bin/python3 "$ROOT/macos/scripts/build-env.py" xcodebuild -project macos/Momentum.xcodeproj -scheme Momentum -configuration Release \
  -derivedDataPath "$DERIVED" ARCHS="$CORE_ARCHS" ONLY_ACTIVE_ARCH=NO "$@" build >"$LOG" 2>&1; then
  echo "xcodebuild failed; full log: $LOG" >&2
  grep -E 'error:|\*\* BUILD' "$LOG" >&2 || tail -n 60 "$LOG" >&2
  exit 1
fi
[ -d "$APP" ] || { echo "no app at $APP" >&2; exit 1; }

echo "== sign all nested executable code with the distribution identity"
python3 macos/scripts/release-signing.py sign --app "$APP"

echo "== verify the bundle"
BUNDLE_VERSION=$(/usr/libexec/PlistBuddy -c 'Print CFBundleShortVersionString' "$APP/Contents/Info.plist")
[ "$BUNDLE_VERSION" = "$VERSION" ] || { echo "app says $BUNDLE_VERSION, workspace says $VERSION" >&2; exit 1; }
BUNDLE_BUILD=$(/usr/libexec/PlistBuddy -c 'Print CFBundleVersion' "$APP/Contents/Info.plist")
[ "$BUNDLE_BUILD" = "$RELEASE_BUILD" ] || { echo "app build $BUNDLE_BUILD, release build $RELEASE_BUILD" >&2; exit 1; }
ARCHS=$(lipo -archs "$APP/Contents/MacOS/Momentum")
echo "   architectures: $ARCHS"
if [ "${REQUIRE_UNIVERSAL:-0}" = 1 ]; then
  case "$ARCHS" in *arm64*x86_64*|*x86_64*arm64*) ;; *) echo "not a universal binary: $ARCHS" >&2; exit 1 ;; esac
fi
CLI_VERSION=$("$APP/Contents/MacOS/mo" --version | awk '{print $2}')
[ "$CLI_VERSION" = "$VERSION" ] || { echo "mo says $CLI_VERSION, workspace says $VERSION" >&2; exit 1; }
# The relaunch helper must be shipped and signed with the same architectures; a
# missing helper must fail packaging rather than breaking Restart after an update.
HELPER="$APP/Contents/MacOS/MomentumRelaunch"
[ -x "$HELPER" ] || { echo "missing MomentumRelaunch helper" >&2; exit 1; }
[ "$(lipo -archs "$HELPER")" = "$ARCHS" ] || { echo "relaunch helper architecture mismatch" >&2; exit 1; }
codesign --verify --strict --verbose=1 "$HELPER"
codesign --verify --deep --strict --verbose=1 "$APP"

echo "== notarize"
NOTARY_ZIP="$DERIVED/notarize.zip"
ditto -c -k --norsrc --keepParent "$APP" "$NOTARY_ZIP"
xcrun notarytool submit "$NOTARY_ZIP" --key "$APPLE_NOTARY_KEY_FILE" \
  --key-id "$APPLE_NOTARY_KEY_ID" --issuer "$APPLE_NOTARY_ISSUER_ID" --wait
xcrun stapler staple "$APP"
xcrun stapler validate "$APP"
spctl --assess --type execute --verbose=2 "$APP"

echo "== package"
ZIP="$OUT/Momentum-$RELEASE_TAG-macos.zip"
rm -f "$ZIP"
# --norsrc: without it, ditto stores extended attributes as AppleDouble entries that
# Info-ZIP's unzip (which Homebrew uses) extracts as stray ._ files inside the bundle,
# breaking the code signature's resource seal. The signature seals no xattrs.
ditto -c -k --norsrc --keepParent "$APP" "$ZIP"
python3 macos/scripts/release-signing.py archive --archive "$ZIP"

STAGE="$DERIVED/cli"
rm -rf "$STAGE" && mkdir -p "$STAGE"
# Preserve the identical signed CLI payload already included in the notarized app.
cp "$APP/Contents/MacOS/mo" "$STAGE/mo"
codesign --verify --strict "$STAGE/mo"
TAR="$OUT/mo-$RELEASE_TAG-macos-universal.tar.gz"
rm -f "$TAR"
tar -czf "$TAR" -C "$STAGE" mo

echo "== done"
ls -l "$ZIP" "$TAR"
