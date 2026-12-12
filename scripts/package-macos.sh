#!/usr/bin/env bash
# Wraps the built binary in a minimal macOS app bundle ("Skopia Browser.app").
#
#   ./scripts/package-macos.sh [target/release] [dist]
set -euo pipefail

TARGET_DIR="${1:-target/release}"
OUT_DIR="${2:-dist}"
APP="$OUT_DIR/Skopia Browser.app"

rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS"
cp "$TARGET_DIR/skopia-browser" "$APP/Contents/MacOS/skopia-browser"
VERSION=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Skopia Browser</string>
  <key>CFBundleDisplayName</key><string>Skopia Browser</string>
  <key>CFBundleIdentifier</key><string>ai.skopia.browser</string>
  <key>CFBundleExecutable</key><string>skopia-browser</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>${VERSION}</string>
  <key>CFBundleVersion</key><string>${VERSION}</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST

# Zip it so the download keeps the bundle structure and executable permission.
(cd "$OUT_DIR" && ditto -c -k --keepParent "Skopia Browser.app" "skopia-browser-macos.zip" 2>/dev/null \
  || zip -qry "skopia-browser-macos.zip" "Skopia Browser.app")
rm -rf "$APP"
cp README.md LICENSE "$OUT_DIR/"
echo "Done: $OUT_DIR/skopia-browser-macos.zip"
