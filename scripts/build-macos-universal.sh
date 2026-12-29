#!/usr/bin/env bash
set -euo pipefail

# Build a Universal macOS binary (Apple Silicon arm64 + Intel x86_64),
# wrap it into SideBridge.app (macOS 13.0+ Ventura), and package a .dmg.
# Run this script on macOS with Rust (rustup) and Xcode Command Line Tools installed.

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "Error: build-macos-universal.sh must be run on macOS (or via GitHub Actions macos-14 runner)." >&2
  exit 1
fi

APP_NAME="SideBridge"
BUNDLE_ID="dev.talarc.sidebridge"
VERSION="0.1.0"
MIN_MACOS="13.0"
ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
DIST_DIR="${ROOT_DIR}/dist/macos"
APP_BUNDLE="${DIST_DIR}/${APP_NAME}.app"
DMG_PATH="${DIST_DIR}/${APP_NAME}-${VERSION}-universal.dmg"

cd "${ROOT_DIR}"

echo "==> Ensuring Rust targets for Apple Silicon (arm64) and Intel (x86_64)..."
rustup target add aarch64-apple-darwin x86_64-apple-darwin

echo "==> Building Apple Silicon (aarch64-apple-darwin)..."
MACOSX_DEPLOYMENT_TARGET="${MIN_MACOS}" cargo build --release --target aarch64-apple-darwin

echo "==> Building Intel (x86_64-apple-darwin)..."
MACOSX_DEPLOYMENT_TARGET="${MIN_MACOS}" cargo build --release --target x86_64-apple-darwin

echo "==> Creating Universal binary with lipo..."
rm -rf "${DIST_DIR}"
mkdir -p "${APP_BUNDLE}/Contents/MacOS" "${APP_BUNDLE}/Contents/Resources"

lipo -create \
  "target/aarch64-apple-darwin/release/sidebridge" \
  "target/x86_64-apple-darwin/release/sidebridge" \
  -output "${APP_BUNDLE}/Contents/MacOS/sidebridge"

chmod +x "${APP_BUNDLE}/Contents/MacOS/sidebridge"

cat > "${APP_BUNDLE}/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key>
  <string>en</string>
  <key>CFBundleExecutable</key>
  <string>sidebridge</string>
  <key>CFBundleIdentifier</key>
  <string>${BUNDLE_ID}</string>
  <key>CFBundleInfoDictionaryVersion</key>
  <string>6.0</string>
  <key>CFBundleName</key>
  <string>${APP_NAME}</string>
  <key>CFBundleDisplayName</key>
  <string>${APP_NAME}</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>${VERSION}</string>
  <key>CFBundleVersion</key>
  <string>${VERSION}</string>
  <key>LSMinimumSystemVersion</key>
  <string>${MIN_MACOS}</string>
  <key>NSHighResolutionCapable</key>
  <true/>
  <key>NSPrincipalClass</key>
  <string>NSApplication</string>
</dict>
</plist>
EOF

# Ad-hoc sign so macOS Ventura accepts the Universal bundle locally
codesign --force --deep --sign - "${APP_BUNDLE}"

echo "==> Verifying Universal architectures..."
lipo -info "${APP_BUNDLE}/Contents/MacOS/sidebridge"

echo "==> Packaging DMG..."
STAGING="${DIST_DIR}/dmg-staging"
mkdir -p "${STAGING}"
cp -R "${APP_BUNDLE}" "${STAGING}/"
ln -s /Applications "${STAGING}/Applications"

hdiutil create \
  -volname "${APP_NAME}" \
  -srcfolder "${STAGING}" \
  -ov \
  -format UDZO \
  "${DMG_PATH}"

rm -rf "${STAGING}"
echo "==> Done: ${DMG_PATH}"
