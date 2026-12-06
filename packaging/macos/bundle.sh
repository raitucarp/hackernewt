#!/usr/bin/env bash
# Wrap release builds of HackerNewt in HackerNewt.app, then a .dmg and a .zip.
#
# Usage: packaging/macos/bundle.sh <version> <binary> [<binary>]
#   One binary:  bundled as is (named after its architecture).
#   Two binaries (aarch64 and x86_64): merged with lipo into a universal app.
#
# Output in target/dist:
#   HackerNewt.app
#   HackerNewt-macos-<universal|arm64|x86_64>.dmg  (drag-to-Applications image)
#   HackerNewt-macos-<universal|arm64|x86_64>.zip  (the bare .app)
#
# Signing: with MACOS_SIGNING_IDENTITY set (a "Developer ID Application"
# identity in the keychain) the app is signed with the hardened runtime and a
# secure timestamp, ready for notarization. Without it the app is ad-hoc
# signed, which Apple silicon needs to run it at all; Gatekeeper will then ask
# users to confirm the first launch (right-click -> Open).
set -euo pipefail

if [ "$#" -lt 2 ]; then
  echo "usage: $0 <version> <binary> [<binary>]" >&2
  exit 2
fi
version="$1"
shift

root="$(cd "$(dirname "$0")/../.." && pwd)"
dist="$root/target/dist"
app="$dist/HackerNewt.app"
icon_src="$root/crates/hackernewt/assets/windows/hackernewt-256.png"

if [ "$#" -gt 1 ]; then
  label=universal
else
  label="$(lipo -archs "$1")"
fi

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"

# The executable: universal when given both architectures.
if [ "$#" -gt 1 ]; then
  lipo -create -output "$app/Contents/MacOS/hackernewt" "$@"
else
  cp "$1" "$app/Contents/MacOS/hackernewt"
fi
chmod 755 "$app/Contents/MacOS/hackernewt"
lipo -info "$app/Contents/MacOS/hackernewt"

# Info.plist with the version filled in.
sed "s/@VERSION@/$version/g" "$root/packaging/macos/Info.plist" >"$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"

# The icon: an .iconset rendered from the 256 px brand PNG.
iconset="$(mktemp -d)/HackerNewt.iconset"
mkdir -p "$iconset"
for size in 16 32 64 128 256; do
  sips -z "$size" "$size" "$icon_src" --out "$iconset/icon_${size}x${size}.png" >/dev/null
done
for size in 16 32 64 128; do
  cp "$iconset/icon_$((size * 2))x$((size * 2)).png" "$iconset/icon_${size}x${size}@2x.png"
done
rm "$iconset/icon_64x64.png" "$iconset/icon_64x64@2x.png"
iconutil -c icns "$iconset" -o "$app/Contents/Resources/HackerNewt.icns"

# Sign.
if [ -n "${MACOS_SIGNING_IDENTITY:-}" ]; then
  codesign --force --options runtime --timestamp --sign "$MACOS_SIGNING_IDENTITY" "$app"
else
  codesign --force --sign - "$app"
fi
codesign --verify --strict --verbose=2 "$app"

# A disk image with the app and a shortcut to /Applications.
stage="$(mktemp -d)/HackerNewt"
mkdir -p "$stage"
cp -R "$app" "$stage/"
ln -s /Applications "$stage/Applications"
dmg="$dist/HackerNewt-macos-$label.dmg"
rm -f "$dmg"
# hdiutil sizes the image from its own estimate of the folder, which is now
# and then too small ("No space left on device", v0.1.4's first release run).
# Reserve the app's size plus a quarter and 16 MB, and try up to three times
# for the other intermittent failure, "Resource busy".
size_mb=$(($(du -sm "$stage" | cut -f1) * 5 / 4 + 16))
for attempt in 1 2 3; do
  if hdiutil create -volname "HackerNewt $version" -srcfolder "$stage" -fs HFS+ -size "${size_mb}m" -ov -format UDZO "$dmg"; then
    break
  fi
  if [ "$attempt" -eq 3 ]; then
    echo "hdiutil failed three times" >&2
    exit 1
  fi
  echo "hdiutil failed (attempt $attempt); retrying" >&2
  rm -f "$dmg"
  sleep 5
done
if [ -n "${MACOS_SIGNING_IDENTITY:-}" ]; then
  codesign --force --timestamp --sign "$MACOS_SIGNING_IDENTITY" "$dmg"
fi

# The bare app, zipped the way Finder would (keeps signatures and xattrs).
zip="$dist/HackerNewt-macos-$label.zip"
rm -f "$zip"
ditto -c -k --sequesterRsrc --keepParent "$app" "$zip"

echo "Built $dmg"
echo "Built $zip"
