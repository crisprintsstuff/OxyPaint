#!/usr/bin/env bash
set -euo pipefail
export MACOSX_DEPLOYMENT_TARGET=11.0
rustup target add x86_64-apple-darwin
cargo build --release --locked --target x86_64-apple-darwin
work=$(mktemp -d)
stage="$work/stage"
app="$stage/OxyPaint.app"
exe=Contents/MacOS/oxypaint
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp README.md "$app/Contents/Resources/"
ln -s /Applications "$stage/Applications"
lipo -create target/release/oxypaint target/x86_64-apple-darwin/release/oxypaint -output "$app/$exe"
plist="$app/Contents/Info.plist"
cat > "$plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
  <key>CFBundleIdentifier</key><string>io.github.crisprintsstuff.OxyPaint</string>
  <key>CFBundleName</key><string>OxyPaint</string>
  <key>CFBundleExecutable</key><string>oxypaint</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>${VERSION%%-*}</string>
  <key>CFBundleVersion</key><string>${VERSION%%-*}</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
plutil -lint "$plist"
codesign --force --sign - --timestamp=none "$app"
dmg="dist/OxyPaint-$VERSION-macos-universal.dmg"
hdiutil create -volname OxyPaint -srcfolder "$stage" -format UDZO "$dmg"
hdiutil verify "$dmg"
mount="$work/mounted"
hdiutil attach -readonly -nobrowse -mountpoint "$mount" "$dmg"
trap 'hdiutil detach "$mount"' EXIT
mounted="$mount/OxyPaint.app"
codesign --verify --strict --all-architectures "$mounted"
lipo -archs "$mounted/$exe"
lipo "$mounted/$exe" -verify_arch arm64 x86_64
test "$("$mounted/$exe" --version)" = "OxyPaint $VERSION"
