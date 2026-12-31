#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

cargo build --quiet
tmp="${TMPDIR:-/tmp}"
default_out="$tmp/mscalc-smoke.png"
light_out="$tmp/mscalc-smoke-light.png"
dark_out="$tmp/mscalc-smoke-dark.png"
rm -f "$default_out" "$light_out" "$dark_out"

xvfb-run -a ./target/debug/mscalc --screenshot "$default_out"
xvfb-run -a ./target/debug/mscalc --theme light --screenshot "$light_out"
xvfb-run -a ./target/debug/mscalc --theme dark --screenshot "$dark_out"

python3 - "$default_out" "$light_out" "$dark_out" <<'PY'
import pathlib
import struct
import sys
import zlib


def read_rgba(path):
    data = path.read_bytes()
    assert data.startswith(b"\x89PNG\r\n\x1a\n"), f"not a PNG: {path}"
    width, height = struct.unpack(">II", data[16:24])
    assert width == 360 and height == 540, (width, height)
    assert len(data) > 1000, len(data)
    bit_depth, color_type, compression, filter_method, interlace = data[24:29]
    assert (bit_depth, color_type, compression, filter_method, interlace) == (8, 6, 0, 0, 0)
    pos = 8
    idat = bytearray()
    while pos < len(data):
        length = struct.unpack(">I", data[pos : pos + 4])[0]
        kind = data[pos + 4 : pos + 8]
        chunk = data[pos + 8 : pos + 8 + length]
        if kind == b"IDAT":
            idat.extend(chunk)
        pos += 12 + length
    raw = zlib.decompress(bytes(idat))
    stride = width * 4
    rows = []
    previous = bytearray(stride)
    pos = 0
    for _ in range(height):
        filter_type = raw[pos]
        pos += 1
        row = bytearray(raw[pos : pos + stride])
        pos += stride
        for i in range(stride):
            left = row[i - 4] if i >= 4 else 0
            up = previous[i]
            up_left = previous[i - 4] if i >= 4 else 0
            if filter_type == 1:
                row[i] = (row[i] + left) & 255
            elif filter_type == 2:
                row[i] = (row[i] + up) & 255
            elif filter_type == 3:
                row[i] = (row[i] + ((left + up) // 2)) & 255
            elif filter_type == 4:
                p = left + up - up_left
                pa, pb, pc = abs(p - left), abs(p - up), abs(p - up_left)
                predictor = left if pa <= pb and pa <= pc else up if pb <= pc else up_left
                row[i] = (row[i] + predictor) & 255
            else:
                assert filter_type == 0, filter_type
        rows.append(bytes(row))
        previous = row
    return width, height, b"".join(rows)


default_path, light_path, dark_path = map(pathlib.Path, sys.argv[1:4])
for path in (default_path, light_path, dark_path):
    width, height, pixels = read_rgba(path)
    assert width == 360 and height == 540
    assert len(pixels) == width * height * 4

_, _, light_pixels = read_rgba(light_path)
_, _, dark_pixels = read_rgba(dark_path)
total = 360 * 540
differing = sum(
    1
    for offset in range(0, len(light_pixels), 4)
    if light_pixels[offset : offset + 4] != dark_pixels[offset : offset + 4]
)
assert differing > total // 2, f"light and dark screenshots differ in only {differing}/{total} pixels"
print(
    f"screenshot OK: 360x540, {default_path.stat().st_size} bytes; "
    f"light/dark differ in {differing}/{total} pixels"
)
PY
