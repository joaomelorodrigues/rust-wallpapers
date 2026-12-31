#!/bin/bash
# Builds dist/Rust Wallpapers.app and its .dmg, for Apple silicon and Intel.
# SIGN_IDENTITY picks the certificate; without one the app is signed for this Mac only.
set -euo pipefail
cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=13.0

VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
APP="dist/Rust Wallpapers.app"
cargo build --release --target aarch64-apple-darwin --target x86_64-apple-darwin
rm -rf dist
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
lipo -create target/{aarch64,x86_64}-apple-darwin/release/rust-wallpapers -output "$APP/Contents/MacOS/rust-wallpapers"
cp assets/icon.icns "$APP/Contents/Resources/"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleIdentifier</key><string>com.joaomelorodrigues.rustwallpapers</string>
    <key>CFBundleName</key><string>Rust Wallpapers</string>
    <key>CFBundleExecutable</key><string>rust-wallpapers</string>
    <key>CFBundleIconFile</key><string>icon</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>$VERSION</string>
    <key>CFBundleVersion</key><string>$VERSION</string>
    <key>LSMinimumSystemVersion</key><string>$MACOSX_DEPLOYMENT_TARGET</string>
    <key>LSApplicationCategoryType</key><string>public.app-category.utilities</string>
    <key>LSUIElement</key><true/>
    <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST

codesign --force --options runtime --sign "${SIGN_IDENTITY:--}" "$APP"
codesign --verify --strict "$APP"

DISK=$(mktemp -d)
trap 'rm -rf "$DISK"' EXIT
ditto "$APP" "$DISK/Rust Wallpapers.app"
ln -s /Applications "$DISK/Applications"
hdiutil create -quiet -volname "Rust Wallpapers" -srcfolder "$DISK" -format ULFO "dist/Rust Wallpapers $VERSION.dmg"
echo "Built $APP and its .dmg ($VERSION)"
