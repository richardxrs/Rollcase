#!/bin/bash
# Produces only a ZIP. Never installs, replaces or opens an existing app.
set -euo pipefail
cd "$(dirname "$0")"
export MACOSX_DEPLOYMENT_TARGET=13.0
[ "$(uname -m)" = arm64 ] || { echo "Build on Apple silicon" >&2; exit 1; }
# Keep local toolchain paths out of the published executable.
CARGO_ENCODED_RUSTFLAGS="${CARGO_ENCODED_RUSTFLAGS:-}${CARGO_ENCODED_RUSTFLAGS:+$'\x1f'}--remap-path-prefix=$HOME=/build" \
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
version=$(plutil -extract CFBundleShortVersionString raw "$app/Contents/Info.plist")
archive="dist/Rollcase-$version.zip"
mv "$stage/preview.zip" "$archive"
echo "Verified $archive"
