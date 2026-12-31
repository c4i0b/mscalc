#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

python3 tools/check_repo.py
cargo test --quiet
tools/gui-smoke.sh
