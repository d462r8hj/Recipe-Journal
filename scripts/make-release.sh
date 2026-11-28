#!/bin/bash
# Builds the release files for a version:
#   target/release-files/Recipe-Journal-<version>-macOS.dmg
#   target/release-files/Recipe-Journal-<version>-iOS.ipa
# usage: scripts/make-release.sh 0.4.0-alpha.1
#
# Without an Apple developer team the Mac app is only ad-hoc signed (not notarized)
# and the IPA is unsigned – fine for an early alpha, see CHANGELOG.md.
set -euo pipefail
VERSION="${1:?Version angeben, z. B. 0.4.0-alpha.1}"
APP_DIR="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$APP_DIR/target/release-files"
mkdir -p "$OUT"
cd "$APP_DIR"

echo "== macOS"
cargo build --release
MAC_APP="$APP_DIR/target/Recipe-Journal.app"
STAGE="$(mktemp -d)"
cp -R "$MAC_APP" "$STAGE/"
ln -s /Applications "$STAGE/Programme – Applications"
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
echo "== fertig: $OUT"
