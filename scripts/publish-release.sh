#!/bin/bash
# Creates the GitHub pre-release for a tag and uploads every release file of that version
# (DMG, IPA from a Mac; Flatpak, AppImage, tar.gz from Linux) and the checksums.
# Needs the GitHub CLI logged in with an account that may write to the repo
# (e.g. `gh auth login` as d462r8hj, then `gh auth switch`).
# usage: scripts/publish-release.sh 0.4.0-alpha.1
set -euo pipefail
VERSION="${1:?give a version, e.g. 0.4.0-alpha.1}"
REPO="d462r8hj/Recipe-Journal"
APP_DIR="$(cd "$(dirname "$0")/.." && pwd)"
FILES="$APP_DIR/target/release-files"
ls "$FILES/Recipe-Journal-$VERSION-"* >/dev/null 2>&1 || "$APP_DIR/scripts/make-release.sh" "$VERSION"

# Release notes = the section for this version in CHANGELOG.md
NOTES="$(mktemp)"
awk -v v="## $VERSION" 'index($0, v) == 1 {on=1; next} on && /^## / {exit} on {print}' "$APP_DIR/CHANGELOG.md" > "$NOTES"

UPLOAD=("$FILES/Recipe-Journal-$VERSION-"* "$FILES/SHA256SUMS-$VERSION"*.txt)
if gh release view "v$VERSION" --repo "$REPO" >/dev/null 2>&1; then
  # second machine (e.g. Linux after the Mac): add its files to the existing release
  gh release upload "v$VERSION" --repo "$REPO" --clobber "${UPLOAD[@]}"
else
  gh release create "v$VERSION" --repo "$REPO" --verify-tag --prerelease \
    --title "Recipe-Journal $VERSION" --notes-file "$NOTES" "${UPLOAD[@]}"
fi
rm -f "$NOTES"
