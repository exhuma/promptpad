#!/usr/bin/env bash
# Adds a menu entry for the locally built app (or removes it again), so
# that Wayland desktops show its icon: they look the icon up through a
# desktop entry named after the window's app id, "promptpad". The .deb
# brings its own entry -- remove this one before installing that.
#
# Usage: scripts/dev_desktop_entry.sh install|remove
set -euo pipefail

repo="$(cd "$(dirname "$0")/.." && pwd)"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
entry="$data/applications/promptpad.desktop"
icons="$repo/src-tauri/icons"
sizes=(16 24 32 48 64 128)

icon_path() { echo "$data/icons/hicolor/$1x$1/apps/promptpad.png"; }

case "${1:-}" in
  install)
    for size in "${sizes[@]}"; do
      install -Dm644 "$icons/${size}x${size}.png" "$(icon_path "$size")"
    done
    install -Dm644 "$icons/128x128@2x.png" "$(icon_path 256)"
    install -Dm644 "$icons/icon.png" "$(icon_path 512)"
    mkdir -p "$(dirname "$entry")"
    cat > "$entry" <<EOF
[Desktop Entry]
Type=Application
Name=promptpad
Comment=Local-first prompt scratchpad (local build)
Exec="$repo/target/release/promptpad"
Icon=promptpad
StartupWMClass=promptpad
Categories=Utility;
Terminal=false
EOF
    echo "Installed $entry"
    ;;
  remove)
    rm -f "$entry"
    for size in "${sizes[@]}" 256 512; do rm -f "$(icon_path "$size")"; done
    echo "Removed $entry and its icons"
    ;;
  *)
    echo "usage: $0 install|remove" >&2
    exit 2
    ;;
esac
