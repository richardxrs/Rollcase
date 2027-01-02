#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
cargo test --locked --offline
cargo run --release --locked --offline --features qa -- --snapshot
if [[ "${1:-}" == "--gpu" ]]; then
  cargo run --release --locked --offline --features qa -- --gpu-check
fi
