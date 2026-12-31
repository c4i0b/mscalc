#!/usr/bin/env bash
set -euo pipefail

script_path="${BASH_SOURCE[0]:-}"
script_dir=""
if [[ -n "$script_path" && "$script_path" != "-" && -f "$script_path" ]]; then
    script_dir="$(cd "$(dirname "$script_path")" && pwd)"
fi

usage() {
    cat <<'EOF'
Usage: install.sh [options]

Install mscalc from a release tarball or from the latest GitHub release.
Set PREFIX (default: $HOME/.local) and optional DESTDIR for staged installs.

  --version TAG  Install a specific release tag instead of the latest
  --uninstall    Remove the installed binary, desktop entry and icon

Examples:
  curl -fsSL https://github.com/c4i0b/mscalc/releases/latest/download/install.sh | bash
  curl -fsSL https://github.com/c4i0b/mscalc/releases/latest/download/install.sh | bash -s -- --uninstall
EOF
}

uninstall=0
version_requested=""
prefix="${PREFIX:-}"
destdir="${DESTDIR:-}"
while (($# > 0)); do
    case "$1" in
        --uninstall) uninstall=1 ;;
        --version)
            if (($# < 2)); then
                echo "install.sh: --version requires a release tag" >&2
                exit 2
            fi
            version_requested="$2"
            shift
            ;;
        --version=*) version_requested="${1#--version=}" ;;
        PREFIX=*) prefix="${1#PREFIX=}" ;;
        DESTDIR=*) destdir="${1#DESTDIR=}" ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            echo "install.sh: unknown argument: $1" >&2
            usage >&2
            exit 2
            ;;
    esac
    shift
done

prefix="${prefix:-$HOME/.local}"
if [[ "$prefix" != "/" ]]; then
    prefix="${prefix%/}"
fi
if [[ -n "$destdir" && "$destdir" != "/" ]]; then
    destdir="${destdir%/}"
fi
if [[ "$prefix" != /* ]]; then
    echo "install.sh: PREFIX must be an absolute path: $prefix" >&2
    exit 1
fi

bindir="$destdir$prefix/bin"
applications_dir="$destdir$prefix/share/applications"
icon_dir="$destdir$prefix/share/icons/hicolor/scalable/apps"

if (( uninstall )); then
    rm -f \
        "$bindir/mscalc" \
        "$applications_dir/mscalc.desktop" \
        "$icon_dir/mscalc.svg"
    printf 'uninstalled mscalc from %s\n' "$destdir$prefix"
    exit 0
fi

binary=""
desktop=""
icon=""
tmpdir=""
cleanup() {
    if [[ -n "$tmpdir" ]]; then
        rm -rf "$tmpdir"
    fi
}
trap cleanup EXIT

if [[ -n "$script_dir" ]] && \
    [[ -f "$script_dir/mscalc" && -f "$script_dir/mscalc.desktop" && -f "$script_dir/mscalc.svg" ]]; then
    binary="$script_dir/mscalc"
    desktop="$script_dir/mscalc.desktop"
    icon="$script_dir/mscalc.svg"
elif [[ -n "$script_dir" ]] && \
    [[ -f "$script_dir/../target/release/mscalc" && -f "$script_dir/mscalc.desktop" && -f "$script_dir/../assets/mscalc.svg" ]]; then
    repo_root="$(cd "$script_dir/.." && pwd)"
    binary="$repo_root/target/release/mscalc"
    desktop="$repo_root/packaging/mscalc.desktop"
    icon="$repo_root/assets/mscalc.svg"
else
    if command -v curl >/dev/null 2>&1; then
        download() { curl -fsSL --retry 3 -o "$2" "$1"; }
        latest_url() { curl -fsSLI -o /dev/null -w '%{url_effective}' "https://github.com/c4i0b/mscalc/releases/latest"; }
    elif command -v wget >/dev/null 2>&1; then
        download() { wget -q -O "$2" "$1"; }
        latest_url() { wget -q -O /dev/null --server-response "https://github.com/c4i0b/mscalc/releases/latest" 2>&1 | awk '/Location:/ {print $2}' | tr -d '\r'; }
    else
        echo "install.sh: curl or wget is required to download a release" >&2
        exit 1
    fi

    version="${version_requested#v}"
    if [[ -z "$version" ]]; then
        effective="$(latest_url)"
        case "$effective" in
            */releases/tag/v*) version="${effective##*/v}" ;;
            *)
                echo "install.sh: could not determine the latest release" >&2
                exit 1
                ;;
        esac
    fi
    if [[ ! "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+([.-][0-9A-Za-z.-]+)?$ ]]; then
        echo "install.sh: invalid release version: $version" >&2
        exit 1
    fi

    arch="$(uname -m)"
    name="mscalc-${version}-linux-${arch}"
    url="https://github.com/c4i0b/mscalc/releases/download/v${version}/${name}.tar.gz"
    tmpdir="$(mktemp -d)"
    archive="$tmpdir/${name}.tar.gz"
    printf 'downloading %s\n' "$url"
    download "$url" "$archive"
    tar -xzf "$archive" -C "$tmpdir"
    binary="$tmpdir/$name/mscalc"
    desktop="$tmpdir/$name/mscalc.desktop"
    icon="$tmpdir/$name/mscalc.svg"
fi

for source in "$binary" "$desktop" "$icon"; do
    if [[ ! -f "$source" ]]; then
        echo "install.sh: missing source file: $source" >&2
        echo "build a release binary with 'cargo build --release' and run packaging/install.sh" >&2
        exit 1
    fi
done

install -d "$bindir" "$applications_dir" "$icon_dir"
install -m 755 "$binary" "$bindir/mscalc"
install -m 644 "$desktop" "$applications_dir/mscalc.desktop"
install -m 644 "$icon" "$icon_dir/mscalc.svg"

printf 'installed %s\n' "$bindir/mscalc"
printf 'installed %s\n' "$applications_dir/mscalc.desktop"
printf 'installed %s\n' "$icon_dir/mscalc.svg"
