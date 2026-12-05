#!/usr/bin/env bash
# Package a Linux release build of HackerNewt as a tarball and a .deb.
#
# Usage: packaging/linux/bundle.sh <version> <binary> <x86_64|aarch64>
#
# Output in target/dist:
#   HackerNewt-linux-<arch>.tar.gz  the binary, desktop entry, icon and an
#                                   install.sh that installs into ~/.local
#   HackerNewt-linux-<arch>.deb     for Debian, Ubuntu and derivatives
#
# The binary links the system's X11/Wayland, xkbcommon, fontconfig, freetype
# and Vulkan libraries at run time; the .deb declares them as dependencies.
set -euo pipefail

if [ "$#" -ne 3 ]; then
  echo "usage: $0 <version> <binary> <x86_64|aarch64>" >&2
  exit 2
fi
version="$1"
binary="$2"
arch="$3"

root="$(cd "$(dirname "$0")/../.." && pwd)"
dist="$root/target/dist"
id=dev.hackernewt.HackerNewt
icon="$root/crates/hackernewt/assets/windows/hackernewt-256.png"
desktop="$root/packaging/linux/$id.desktop"
mkdir -p "$dist"

case "$arch" in
  x86_64) deb_arch=amd64 ;;
  aarch64) deb_arch=arm64 ;;
  *) echo "unknown architecture: $arch" >&2; exit 2 ;;
esac

# Tarball: HackerNewt/{hackernewt,install.sh,share/...}
work="$(mktemp -d)"
tree="$work/HackerNewt"
install -Dm755 "$binary" "$tree/hackernewt"
install -Dm755 "$root/packaging/linux/install.sh" "$tree/install.sh"
install -Dm644 "$desktop" "$tree/share/applications/$id.desktop"
install -Dm644 "$icon" "$tree/share/icons/hicolor/256x256/apps/$id.png"
tarball="$dist/HackerNewt-linux-$arch.tar.gz"
tar -C "$work" -czf "$tarball" HackerNewt
echo "Built $tarball"

# Debian package. Pre-releases sort before the release ("0.2.0~beta.1").
deb_version="$(printf '%s' "$version" | tr - '~')"
pkg="$work/deb"
install -Dm755 "$binary" "$pkg/usr/bin/hackernewt"
install -Dm644 "$desktop" "$pkg/usr/share/applications/$id.desktop"
install -Dm644 "$icon" "$pkg/usr/share/icons/hicolor/256x256/apps/$id.png"
size="$(du -sk "$pkg/usr" | cut -f1)"
mkdir -p "$pkg/DEBIAN"
cat >"$pkg/DEBIAN/control" <<EOF
Package: hackernewt
Version: $deb_version
Section: net
Priority: optional
Architecture: $deb_arch
Installed-Size: $size
Depends: libc6, libxkbcommon0, libxkbcommon-x11-0, libwayland-client0, libxcb1, libx11-xcb1, libfontconfig1, libfreetype6, libvulkan1
Recommends: mesa-vulkan-drivers | vulkan-icd
Maintainer: raitucarp <https://raitucarp.name>
Homepage: https://hackernewt.raitucarp.name
Description: Real-time desktop client for Hacker News
 HackerNewt is a fast, native reader for Hacker News: live rankings,
 threads that keep their context, bookmarks and collections, and a job
 board built for people looking for work.
EOF
deb="$dist/HackerNewt-linux-$arch.deb"
dpkg-deb --root-owner-group --build "$pkg" "$deb"
dpkg-deb --info "$deb"
echo "Built $deb"
