#!/usr/bin/env sh
# Install HackerNewt from this folder for the current user (no root needed):
#   ./install.sh            installs into ~/.local
#   sudo PREFIX=/usr/local ./install.sh   installs system-wide
# Remove it again with: ./install.sh --uninstall
set -eu

here="$(cd "$(dirname "$0")" && pwd)"
prefix="${PREFIX:-$HOME/.local}"
id=dev.hackernewt.HackerNewt

bin="$prefix/bin/hackernewt"
desktop="$prefix/share/applications/$id.desktop"
icon="$prefix/share/icons/hicolor/256x256/apps/$id.png"

if [ "${1:-}" = "--uninstall" ]; then
  rm -f "$bin" "$desktop" "$icon"
  echo "Removed HackerNewt from $prefix"
  exit 0
fi

install -Dm755 "$here/hackernewt" "$bin"
install -Dm644 "$here/share/applications/$id.desktop" "$desktop"
install -Dm644 "$here/share/icons/hicolor/256x256/apps/$id.png" "$icon"
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$prefix/share/applications" || true
command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -q "$prefix/share/icons/hicolor" || true

echo "Installed HackerNewt into $prefix"
case ":$PATH:" in
  *":$prefix/bin:"*) ;;
  *) echo "Note: $prefix/bin is not on your PATH; launch it from your app menu or add it." ;;
esac
