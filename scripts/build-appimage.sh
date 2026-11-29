#!/bin/bash
# Builds an AppImage of the Linux app (alternative to the Flatpak).
#   target/release-files/Recipe-Journal-<version>-x86_64.AppImage
# usage: scripts/build-appimage.sh [version]
# Needs appimagetool in PATH (or APPIMAGETOOL=/path/to/appimagetool).
# Without it, the AppDir is left in target/appimage/ for inspection.
set -euo pipefail
APP_DIR="$(cd "$(dirname "$0")/.." && pwd)"
APP_ID="app.recipejournal.RecipeJournal"
VERSION="${1:-$(grep -m1 '^version' "$APP_DIR/Cargo.toml" | cut -d'"' -f2)}"
OUT="$APP_DIR/target/release-files"
DIR="$APP_DIR/target/appimage/Recipe-Journal.AppDir"
mkdir -p "$OUT"
cd "$APP_DIR"

cargo build --release -p rezeptbuch
rm -rf "$DIR"
"$APP_DIR/scripts/install-linux.sh" --prefix "$DIR/usr" --no-cache >/dev/null
cp "packaging/linux/$APP_ID.desktop" "$DIR/$APP_ID.desktop"
cp "packaging/linux/icons/256x256/$APP_ID.png" "$DIR/$APP_ID.png"
ln -sf "$APP_ID.png" "$DIR/.DirIcon"
cat > "$DIR/AppRun" <<'RUN'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
export XDG_DATA_DIRS="$HERE/usr/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
exec "$HERE/usr/bin/rezeptbuch" "$@"
RUN
chmod +x "$DIR/AppRun"

TOOL="${APPIMAGETOOL:-$(command -v appimagetool || true)}"
if [ -z "$TOOL" ]; then
  echo "appimagetool not found – AppDir ready in $DIR"
  echo "get it from https://github.com/AppImage/appimagetool/releases and run again"
  exit 0
fi
IMG="$OUT/Recipe-Journal-$VERSION-x86_64.AppImage"
ARCH=x86_64 "$TOOL" --no-appstream "$DIR" "$IMG"
echo "== done: $IMG"
