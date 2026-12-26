#!/bin/bash
set -eu
cd "$(dirname "$0")"
mkdir -p .build/cache
swiftc -swift-version 5 -target arm64-apple-macosx13.0 -module-cache-path "$PWD/.build/cache" Archive.swift Host.swift Tests/Web.swift -o .build/webtest
.build/webtest "$PWD/Resources"
