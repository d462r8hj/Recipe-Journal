#!/bin/bash
# Builds the release files for a version:
#   on a Mac:   target/release-files/Recipe-Journal-<version>-macOS.dmg
#               target/release-files/Recipe-Journal-<version>-iOS.ipa
#   on Linux:   target/release-files/Recipe-Journal-<version>-x86_64.flatpak
#               target/release-files/Recipe-Journal-<version>-x86_64.AppImage (if appimagetool is installed)
#               target/release-files/Recipe-Journal-<version>-linux-x86_64.tar.gz
# usage: scripts/make-release.sh 0.4.0-alpha.1
#
# Without an Apple developer team the Mac app is only ad-hoc signed (not notarized)
# and the IPA is unsigned – fine for an early alpha, see CHANGELOG.md.
set -euo pipefail
VERSION="${1:?give a version, e.g. 0.4.0-alpha.1}"
APP_DIR="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$APP_DIR/target/release-files"
mkdir -p "$OUT"
cd "$APP_DIR"

if [ "$(uname -s)" = "Linux" ]; then
  echo "== Linux: Flatpak"
  "$APP_DIR/scripts/build-flatpak.sh" "$VERSION"
  echo "== Linux: AppImage"
  "$APP_DIR/scripts/build-appimage.sh" "$VERSION" || echo "   (AppImage skipped)"
  echo "== Linux: tar.gz (binary, menu entry, icons, file types; install with scripts/install-linux.sh layout)"
  STAGE="$(mktemp -d)"
  "$APP_DIR/scripts/install-linux.sh" --prefix "$STAGE/Recipe-Journal-$VERSION" --no-cache >/dev/null
  TGZ="$OUT/Recipe-Journal-$VERSION-linux-x86_64.tar.gz"
  tar -C "$STAGE" -czf "$TGZ" "Recipe-Journal-$VERSION"
  rm -rf "$STAGE"
  echo "   $TGZ"
  (cd "$OUT" && sha256sum Recipe-Journal-"$VERSION"-*x86_64* > "SHA256SUMS-$VERSION-linux.txt")
  echo "== done: $OUT"
  exit 0
fi

echo "== macOS"
cargo build --release
MAC_APP="$APP_DIR/target/Recipe-Journal.app"
STAGE="$(mktemp -d)"
cp -R "$MAC_APP" "$STAGE/"
ln -s /Applications "$STAGE/Applications"
DMG="$OUT/Recipe-Journal-$VERSION-macOS.dmg"
rm -f "$DMG"
hdiutil create -volname "Recipe-Journal $VERSION" -srcfolder "$STAGE" -ov -format UDZO "$DMG" >/dev/null
rm -rf "$STAGE"
echo "   $DMG"

echo "== iOS"
REZEPTBUCH_REBUILD_CORE=1 "$APP_DIR/apple/iOS/build-core.sh" >/dev/null
ARCHIVE="$APP_DIR/target/ios-archive/Recipe-Journal.xcarchive"
rm -rf "$ARCHIVE"
xcodebuild -project apple/iOS/RecipeJournal.xcodeproj -scheme RecipeJournal -configuration Release \
  -destination 'generic/platform=iOS' -archivePath "$ARCHIVE" \
  CODE_SIGNING_ALLOWED=NO CODE_SIGNING_REQUIRED=NO CODE_SIGN_IDENTITY="" archive >/dev/null
PAYLOAD="$(mktemp -d)"
mkdir -p "$PAYLOAD/Payload"
cp -R "$ARCHIVE/Products/Applications/Recipe-Journal.app" "$PAYLOAD/Payload/"
IPA="$OUT/Recipe-Journal-$VERSION-iOS.ipa"
rm -f "$IPA"
(cd "$PAYLOAD" && zip -qry "$IPA" Payload)
rm -rf "$PAYLOAD"
echo "   $IPA"

(cd "$OUT" && shasum -a 256 "Recipe-Journal-$VERSION-"* > "SHA256SUMS-$VERSION.txt")
echo "== done: $OUT"
