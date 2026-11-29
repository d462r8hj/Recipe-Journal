#!/bin/bash
# Builds the Flatpak of the Linux app from this repo.
#   target/flatpak/repo                                   local Flatpak repository
#   target/release-files/Recipe-Journal-<version>-x86_64.flatpak   single-file bundle
# usage: scripts/build-flatpak.sh [version] [--install]
#
# Needs: flatpak, flatpak-builder (or the Flathub app org.flatpak.Builder) and the
# SDK: flatpak install --user flathub org.freedesktop.Sdk//26.08 \
#        org.freedesktop.Sdk.Extension.rust-stable//26.08 org.flatpak.Builder
# The build runs offline; the crates are vendored first (`cargo vendor`).
set -euo pipefail
APP_DIR="$(cd "$(dirname "$0")/.." && pwd)"
APP_ID="app.recipejournal.RecipeJournal"
VERSION="${1:-$(grep -m1 '^version' "$APP_DIR/Cargo.toml" | cut -d'"' -f2)}"
INSTALL=""
for a in "$@"; do [ "$a" = "--install" ] && INSTALL="--install"; done
[ "$VERSION" = "--install" ] && VERSION="$(grep -m1 '^version' "$APP_DIR/Cargo.toml" | cut -d'"' -f2)"
WORK="$APP_DIR/target/flatpak"
OUT="$APP_DIR/target/release-files"
mkdir -p "$WORK" "$OUT"
cd "$APP_DIR"

echo "== vendoring crates"
rm -rf "$WORK/vendor"
cargo vendor --locked --versioned-dirs "$WORK/vendor" >/dev/null

if command -v flatpak-builder >/dev/null; then
  BUILDER=(flatpak-builder)
else
  BUILDER=(flatpak run --filesystem="$APP_DIR" org.flatpak.Builder)
fi

echo "== building the Flatpak (this takes a while on small machines)"
"${BUILDER[@]}" --user --force-clean $INSTALL \
  --install-deps-from=flathub \
  --state-dir="$WORK/state" \
  --repo="$WORK/repo" \
  "$WORK/build" packaging/flatpak/$APP_ID.yml

BUNDLE="$OUT/Recipe-Journal-$VERSION-x86_64.flatpak"
flatpak build-bundle --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo \
  "$WORK/repo" "$BUNDLE" "$APP_ID"
echo "== done: $BUNDLE"
echo "   install: flatpak install --user $BUNDLE"
