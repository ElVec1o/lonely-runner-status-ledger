#!/usr/bin/env bash
# Build the checker and run it on the repository root.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$here"
cargo build --release --manifest-path ledger-check/Cargo.toml
./ledger-check/target/release/ledger-check "$here"
