#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
out="$PWD/dist"
work="$PWD/.build"
mkdir -p "$work/cache" "$out"
build=$(mktemp -d "$work/rollcase-XXXXXX")
# Leave only a ZIP. Spotlight can discover even a verification copy of an .app.
cleanup() {
  if [[ -n "$build" && "$build" == "$work"/rollcase-* ]]; then
    rm -rf -- "$build"
  fi
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM
icon="$build/Rollcase.iconset"
app="$build/Rollcase.app"
mkdir -p "$icon" "$app/Contents/MacOS"
flags=(-swift-version 5 -target arm64-apple-macosx13.0 -module-cache-path "$work/cache")
swiftc "${flags[@]}" Icon.swift -o "$build/icon"
"$build/icon" "$icon"
cp Info.plist "$app/Contents/Info.plist"
cp -R Resources "$app/Contents/Resources"
cp "$icon/Rollcase.icns" "$app/Contents/Resources/Rollcase.icns"
swiftc "${flags[@]}" -O Archive.swift Host.swift main.swift -o "$app/Contents/MacOS/Rollcase"
plutil -lint "$app/Contents/Info.plist"
codesign --force --sign - --timestamp=none "$app"
codesign --verify --deep --strict --verbose=2 "$app"
ditto -c -k --keepParent "$app" "$build/Rollcase.zip"
ditto -x -k "$build/Rollcase.zip" "$build/verification"
codesign --verify --deep --strict "$build/verification/Rollcase.app"
mv -f "$build/Rollcase.zip" "$out/Rollcase.zip"
echo "Verified $out/Rollcase.zip"
