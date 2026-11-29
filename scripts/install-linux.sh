#!/bin/bash
# Installs the Linux app without a package: binary, menu entry, icon and file types.
# usage: scripts/install-linux.sh [--prefix ~/.local] [--no-cache]
#   default prefix: ~/.local (only for you, no root needed); remove with --uninstall
set -euo pipefail
APP_DIR="$(cd "$(dirname "$0")/.." && pwd)"
APP_ID="app.recipejournal.RecipeJournal"
PREFIX="$HOME/.local"
CACHE=1
UNINSTALL=0
while [ $# -gt 0 ]; do
  case "$1" in
    --prefix) PREFIX="$2"; shift ;;
    --no-cache) CACHE=0 ;;
    --uninstall) UNINSTALL=1 ;;
  esac
  shift
done
SHARE="$PREFIX/share"
FILES=(
  "$PREFIX/bin/rezeptbuch"
  "$SHARE/applications/$APP_ID.desktop"
  "$SHARE/metainfo/$APP_ID.metainfo.xml"
  "$SHARE/mime/packages/$APP_ID.xml"
  "$SHARE/icons/hicolor/scalable/apps/$APP_ID.svg"
)
for s in 16 24 32 48 64 128 256 512; do FILES+=("$SHARE/icons/hicolor/${s}x${s}/apps/$APP_ID.png"); done

if [ "$UNINSTALL" = 1 ]; then
  rm -f "${FILES[@]}"
else
  BIN="$APP_DIR/target/release/rezeptbuch"
  [ -x "$BIN" ] || (cd "$APP_DIR" && cargo build --release -p rezeptbuch)
  L="$APP_DIR/packaging/linux"
  install -Dm755 "$BIN" "$PREFIX/bin/rezeptbuch"
  install -Dm644 "$L/$APP_ID.desktop" "$SHARE/applications/$APP_ID.desktop"
  install -Dm644 "$L/$APP_ID.metainfo.xml" "$SHARE/metainfo/$APP_ID.metainfo.xml"
  install -Dm644 "$L/$APP_ID.mime.xml" "$SHARE/mime/packages/$APP_ID.xml"
  install -Dm644 "$L/icons/scalable/$APP_ID.svg" "$SHARE/icons/hicolor/scalable/apps/$APP_ID.svg"
  for s in 16 24 32 48 64 128 256 512; do
    install -Dm644 "$L/icons/${s}x${s}/$APP_ID.png" "$SHARE/icons/hicolor/${s}x${s}/apps/$APP_ID.png"
  done
fi
if [ "$CACHE" = 1 ]; then
  command -v update-mime-database >/dev/null && update-mime-database "$SHARE/mime" || true
  command -v update-desktop-database >/dev/null && update-desktop-database "$SHARE/applications" || true
  command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q -t "$SHARE/icons/hicolor" || true
fi
if [ "$UNINSTALL" = 1 ]; then echo "removed from $PREFIX"; else echo "installed to $PREFIX"; fi
