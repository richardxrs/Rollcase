#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p .build/cache
swiftc -swift-version 5 -target arm64-apple-macosx13.0 -module-cache-path "$PWD/.build/cache" Archive.swift Tests/ArchiveTests.swift -o .build/archive-tests
.build/archive-tests
node Tests/gestures.mjs
