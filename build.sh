#!/bin/bash
# Produces only a ZIP. Never installs, replaces or opens an existing app.
set -euo pipefail
cd "$(dirname "$0")"
export MACOSX_DEPLOYMENT_TARGET=13.0
[ "$(uname -m)" = arm64 ] || { echo "Build on Apple silicon" >&2; exit 1; }
cargo build --release --locked --offline
mkdir -p .build dist
stage=$(mktemp -d "$PWD/.build/package-XXXXXX")
trap 'rm -rf -- "$stage"' EXIT
name="Rollcase Metal Preview.app"
app="$stage/$name"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp target/release/rollcase-metal "$app/Contents/MacOS/"
cp Info.plist "$app/Contents/"
cp Resources/Rollcase.icns "$app/Contents/Resources/"
cp -R Resources/photos "$app/Contents/Resources/"
plutil -lint "$app/Contents/Info.plist"
codesign --force --sign - --timestamp=none "$app"
codesign --verify --deep --strict "$app"
ditto -c -k --keepParent "$app" "$stage/preview.zip"
ditto -x -k "$stage/preview.zip" "$stage/verify"
codesign --verify --deep --strict "$stage/verify/$name"
mv "$stage/preview.zip" dist/Rollcase-Metal-Preview.zip
echo "Verified dist/Rollcase-Metal-Preview.zip"
