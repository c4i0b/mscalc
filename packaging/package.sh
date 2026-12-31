#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
binary="$root/target/release/mscalc"
if [[ ! -f "$binary" ]]; then
    echo "package.sh: missing $binary; build it first with 'cargo build --release'" >&2
    exit 1
fi

version="$(sed -n 's/^version = "\(.*\)"$/\1/p' "$root/Cargo.toml" | head -n 1)"
if [[ -z "$version" ]]; then
    echo "package.sh: could not read package version from Cargo.toml" >&2
    exit 1
fi

arch="$(uname -m)"
name="mscalc-${version}-linux-${arch}"
stage_root="$root/target/package"
stage="$stage_root/$name"
tarball="$root/target/${name}.tar.gz"

rm -rf "$stage"
install -d "$stage"
install -m 755 "$binary" "$stage/mscalc"
install -m 644 "$root/packaging/mscalc.desktop" "$stage/mscalc.desktop"
install -m 644 "$root/assets/mscalc.svg" "$stage/mscalc.svg"
install -m 755 "$root/packaging/install.sh" "$stage/install.sh"
install -m 644 "$root/README.md" "$stage/README.md"
install -m 644 "$root/LICENSE" "$stage/LICENSE"

rm -f "$tarball"
tar -C "$stage_root" -czf "$tarball" "$name"
printf 'created %s\n' "$tarball"
