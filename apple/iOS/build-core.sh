#!/bin/bash
# Builds the Rust core for iPhone/iPad (device + simulator) as an XCFramework
# that the Xcode project links. Run from anywhere; Xcode also runs it before building.
set -euo pipefail
APP_DIR="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$APP_DIR"
export PATH="$HOME/.cargo/bin:$PATH"
# Xcode sets these for its own targets; they must not leak into cargo.
unset SDKROOT MACOSX_DEPLOYMENT_TARGET IPHONEOS_DEPLOYMENT_TARGET TARGETED_DEVICE_FAMILY ARCHS 2>/dev/null || true
export IPHONEOS_DEPLOYMENT_TARGET=26.0

TARGET_DIR="$APP_DIR/target/ios-core"
for t in aarch64-apple-ios aarch64-apple-ios-sim; do
  cargo build -p rezeptbuch-core --release --lib --target "$t" --target-dir "$TARGET_DIR"
done

OUT="$APP_DIR/target/RezeptbuchCore.xcframework"
HEADERS="$TARGET_DIR/headers"
rm -rf "$OUT" "$HEADERS"
mkdir -p "$HEADERS"
cp "$APP_DIR/core/include/rezeptbuch.h" "$HEADERS/"
cat > "$HEADERS/module.modulemap" <<'EOF'
module CRezeptbuch {
    header "rezeptbuch.h"
    export *
}
EOF
xcodebuild -create-xcframework \
  -library "$TARGET_DIR/aarch64-apple-ios/release/librezeptbuch_core.a" -headers "$HEADERS" \
  -library "$TARGET_DIR/aarch64-apple-ios-sim/release/librezeptbuch_core.a" -headers "$HEADERS" \
  -output "$OUT" >/dev/null
echo "Built $OUT"
