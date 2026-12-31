#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

craft-anything --version >/dev/null
craft-anything-cli --version >/dev/null
cargo fmt --check
cargo clippy --all-targets -- -D warnings
