#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

write_reference=0
if [[ "${1:-}" == "--write-reference" ]]; then
    write_reference=1
fi

cargo build --quiet
out_dir="${TMPDIR:-/tmp}/mscalc-visual"
mkdir -p "$out_dir"
modes=(std sci prog date unit graph)

capture_path() {
    local mode="$1"
    local theme="$2"
    if [[ "$mode" == "std" ]]; then
        printf '%s/mscalc-%s.png' "$out_dir" "$theme"
    else
        printf '%s/mscalc-%s-%s.png' "$out_dir" "$mode" "$theme"
    fi
}

committed_mode_path() {
    local mode="$1"
    local theme="$2"
    printf '%s/docs/reference/captures/modes/mscalc-%s-%s.png' "$root" "$mode" "$theme"
}

committed_standard_path() {
    local theme="$1"
    printf '%s/docs/reference/captures/mscalc-%s.png' "$root" "$theme"
}

for mode in "${modes[@]}"; do
    for theme in light dark; do
        output="$(capture_path "$mode" "$theme")"
        rm -f "$output"
        xvfb-run -a ./target/debug/mscalc \
            --mode "$mode" --theme "$theme" --screenshot "$output"
    done
done

light="$(capture_path std light)"
dark="$(capture_path std dark)"

captures=()
for mode in "${modes[@]}"; do
    for theme in light dark; do
        captures+=("$(capture_path "$mode" "$theme")")
    done
done

python3 - "${captures[@]}" <<'PY'
import pathlib
import struct
import sys

for name in sys.argv[1:]:
    path = pathlib.Path(name)
    data = path.read_bytes()
    assert data.startswith(b"\x89PNG\r\n\x1a\n"), f"not a PNG: {path}"
    width, height = struct.unpack(">II", data[16:24])
    assert (width, height) == (360, 540), (width, height)
    assert len(data) > 1000, len(data)
print(f"deterministic light/dark captures OK: 360x540 x {len(sys.argv) - 1}")
PY

for mode in "${modes[@]}"; do
    mode_light="$(capture_path "$mode" light)"
    mode_dark="$(capture_path "$mode" dark)"
    comparison="$(
        craft-anything-cli --allow-run \
            --project "$root/target/craft-project" \
            web-pixels-compare \
            --before "{\"path\":\"$mode_light\"}" \
            --after "{\"path\":\"$mode_dark\"}" \
            --output-format json
    )"
    printf '%s\n' "$comparison" > "$out_dir/light-vs-dark-$mode.json"
    python3 - "$mode" "$comparison" <<'PY'
import json
import sys

mode = sys.argv[1]
report = json.loads(sys.argv[2])
result = report["result"]
assert result["comparable"], result
assert result["width"] == 360 and result["height"] == 540, result
assert not result["identical"], result
assert result["differing_pixels"] > 1000, result
print(
    f"web-pixels-compare OK [{mode}]: "
    f"{result['differing_pixels']}/{result['total_pixels']} pixels differ"
)
PY
done

python3 - "$root" "$out_dir" <<'PY'
import math
import pathlib
import struct
import sys
import zlib

root = pathlib.Path(sys.argv[1])
out_dir = pathlib.Path(sys.argv[2])
TITLEBAR_HEIGHT = 32
OUT_SIZE = (360, 540)


def read_rgb(path):
    data = path.read_bytes()
    assert data.startswith(b"\x89PNG\r\n\x1a\n"), f"not a PNG: {path}"
    width, height = struct.unpack(">II", data[16:24])
    bit_depth, color_type, compression, filter_method, interlace = data[24:29]
    assert (bit_depth, color_type, compression, filter_method, interlace) == (8, 6, 0, 0, 0), path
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
        rows.append(row)
        previous = row
    rgb_rows = []
    for row in rows:
        rgb = bytearray(width * 3)
        for x in range(width):
            rgb[x * 3 : x * 3 + 3] = row[x * 4 : x * 4 + 3]
        rgb_rows.append(bytes(rgb))
    return width, height, rgb_rows


def write_rgba(path, width, height, pixels):
    raw = b"".join(
        b"\x00" + pixels[y * width * 4 : (y + 1) * width * 4] for y in range(height)
    )

    def chunk(kind, payload):
        body = kind + payload
        return struct.pack(">I", len(payload)) + body + struct.pack(">I", zlib.crc32(body) & 0xFFFFFFFF)

    data = (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(raw, 9))
        + chunk(b"IEND", b"")
    )
    path.write_bytes(data)


def crop_resize_rgb(source, target, titlebar_height, out_width, out_height):
    width, height, rows = read_rgb(source)
    crop_top = titlebar_height
    crop_height = height - crop_top
    x_indices = []
    for ox in range(out_width):
        sx = min(max((ox + 0.5) * width / out_width - 0.5, 0.0), width - 1.0)
        x0 = math.floor(sx)
        x1 = min(width - 1, x0 + 1)
        x_indices.append((x0, x1, sx - x0))
    out = bytearray(out_width * out_height * 4)
    for oy in range(out_height):
        sy = min(
            max((oy + 0.5) * crop_height / out_height - 0.5, 0.0),
            crop_height - 1.0,
        )
        y0 = math.floor(sy)
        y1 = min(crop_height - 1, y0 + 1)
        ty = sy - y0
        row0 = rows[crop_top + y0]
        row1 = rows[crop_top + y1]
        base = oy * out_width * 4
        for ox in range(out_width):
            x0, x1, tx = x_indices[ox]
            a = x0 * 3
            b = x1 * 3
            top = [
                row0[a + c] * (1.0 - tx) + row0[b + c] * tx for c in range(3)
            ]
            bottom = [
                row1[a + c] * (1.0 - tx) + row1[b + c] * tx for c in range(3)
            ]
            offset = base + ox * 4
            for c in range(3):
                out[offset + c] = int(round(top[c] * (1.0 - ty) + bottom[c] * ty))
            out[offset + 3] = 255
    write_rgba(target, out_width, out_height, bytes(out))


def crop_box_resize_rgb(source, target, box, out_width, out_height):
    width, height, rows = read_rgb(source)
    left, top, right, bottom = box
    assert 0 <= left < right <= width and 0 <= top < bottom <= height, (source, box)
    crop_width = right - left
    crop_height = bottom - top
    x_indices = []
    for ox in range(out_width):
        sx = min(max((ox + 0.5) * crop_width / out_width - 0.5, 0.0), crop_width - 1.0)
        x0 = math.floor(sx)
        x1 = min(crop_width - 1, x0 + 1)
        x_indices.append((x0, x1, sx - x0))
    out = bytearray(out_width * out_height * 4)
    for oy in range(out_height):
        sy = min(
            max((oy + 0.5) * crop_height / out_height - 0.5, 0.0),
            crop_height - 1.0,
        )
        y0 = math.floor(sy)
        y1 = min(crop_height - 1, y0 + 1)
        ty = sy - y0
        row0 = rows[top + y0]
        row1 = rows[top + y1]
        base = oy * out_width * 4
        for ox in range(out_width):
            x0, x1, tx = x_indices[ox]
            a = (left + x0) * 3
            b = (left + x1) * 3
            top_rgb = [
                row0[a + c] * (1.0 - tx) + row0[b + c] * tx for c in range(3)
            ]
            bottom_rgb = [
                row1[a + c] * (1.0 - tx) + row1[b + c] * tx for c in range(3)
            ]
            offset = base + ox * 4
            for c in range(3):
                out[offset + c] = int(round(top_rgb[c] * (1.0 - ty) + bottom_rgb[c] * ty))
            out[offset + 3] = 255
    write_rgba(target, out_width, out_height, bytes(out))


for theme in ("light", "dark"):
    source = root / "docs" / "reference" / "windows" / f"windows11-standard-{theme}.png"
    target = out_dir / f"reference-{theme}-aligned.png"
    crop_resize_rgb(source, target, TITLEBAR_HEIGHT, OUT_SIZE[0], OUT_SIZE[1])

mode_reference_crops = (
    (
        "sci-light",
        "docs/reference/windows/microsoft-scientific-light.png",
        (18, 52, 498, 760),
    ),
)
for label, relative, box in mode_reference_crops:
    crop_box_resize_rgb(
        root / relative, out_dir / f"reference-{label}-aligned.png", box, OUT_SIZE[0], OUT_SIZE[1]
    )
print("aligned client-area references OK (360x540)")
PY

for theme in light dark; do
    capture="$out_dir/mscalc-$theme.png"
    reference="$root/docs/reference/windows/windows11-standard-$theme.png"
    aligned="$out_dir/reference-$theme-aligned.png"

    raw_json="$(
        craft-anything-cli --allow-run \
            --project "$root/target/craft-project" \
            web-pixels-compare \
            --before "{\"path\":\"$capture\"}" \
            --after "{\"path\":\"$reference\"}" \
            --common-area --tolerance 8 \
            --output-format json
    )"
    aligned_json="$(
        craft-anything-cli --allow-run \
            --project "$root/target/craft-project" \
            web-pixels-compare \
            --before "{\"path\":\"$capture\"}" \
            --after "{\"path\":\"$aligned\"}" \
            --common-area --tolerance 8 \
            --output-format json
    )"
    printf '%s\n' "$raw_json" > "$out_dir/standard-$theme-raw.json"
    printf '%s\n' "$aligned_json" > "$out_dir/standard-$theme-aligned.json"
    python3 - "$theme" "$raw_json" "$aligned_json" <<'PY'
import json
import sys

theme = sys.argv[1]
raw = json.loads(sys.argv[2])["result"]
aligned = json.loads(sys.argv[3])["result"]
assert raw["comparable"], raw
assert raw["differing_pixels"] > 0, raw
assert raw["layout_similarity"] >= 0.85, raw
assert raw["perceptual_similarity"] >= 0.45, raw
assert aligned["comparable"], aligned
assert aligned["width"] == 360 and aligned["height"] == 540, aligned
assert aligned["differing_pixels"] > 0, aligned
assert aligned["layout_similarity"] >= 0.95, aligned
assert aligned["perceptual_similarity"] >= 0.75, aligned
assert aligned["difference_fraction"] < 0.2, aligned
print(
    f"reference compare OK [{theme}]: "
    f"raw {raw['differing_pixels']}/{raw['total_pixels']} differ, "
    f"layout {raw['layout_similarity']:.3f}, detail {raw['perceptual_similarity']:.3f}; "
    f"aligned {aligned['differing_pixels']}/{aligned['total_pixels']} differ, "
    f"layout {aligned['layout_similarity']:.3f}, detail {aligned['perceptual_similarity']:.3f}"
)
PY
done

compare_mode_reference() {
    local label="$1"
    local capture="$2"
    local reference="$3"
    local tolerance="$4"
    local min_layout="$5"
    local min_detail="$6"
    local max_difference="$7"
    if [[ ! -f "$reference" ]]; then
        echo "mode reference missing for $label: $reference (run just visual-reference)" >&2
        exit 1
    fi
    local comparison="$(
        craft-anything-cli --allow-run \
            --project "$root/target/craft-project" \
            web-pixels-compare \
            --before "{\"path\":\"$capture\"}" \
            --after "{\"path\":\"$reference\"}" \
            --common-area --tolerance "$tolerance" \
            --output-format json
    )"
    printf '%s\n' "$comparison" > "$out_dir/mode-ref-$label.json"
    python3 - "$label" "$comparison" "$tolerance" "$min_layout" "$min_detail" "$max_difference" <<'PY'
import json
import sys

label = sys.argv[1]
result = json.loads(sys.argv[2])["result"]
tolerance = int(sys.argv[3])
min_layout = float(sys.argv[4])
min_detail = float(sys.argv[5])
max_difference = float(sys.argv[6])
assert result["comparable"], result
assert result["width"] == 360 and result["height"] == 540, result
assert result["differing_pixels"] > 0, result
assert result["difference_fraction"] < max_difference, result
assert result["layout_similarity"] >= min_layout, result
assert result["perceptual_similarity"] >= min_detail, result
print(
    f"mode reference compare OK [{label}]: "
    f"{result['differing_pixels']}/{result['total_pixels']} pixels differ "
    f"({result['difference_fraction'] * 100:.2f}%, tolerance {tolerance}), "
    f"layout {result['layout_similarity']:.3f}, detail {result['perceptual_similarity']:.3f}"
)
PY
}

compare_mode_reference sci-light "$out_dir/mscalc-sci-light.png" \
    "$out_dir/reference-sci-light-aligned.png" 24 0.25 0.40 0.85

if [[ "$write_reference" -eq 1 ]]; then
    mkdir -p docs/reference/captures/modes
    cp "$light" docs/reference/captures/mscalc-light.png
    cp "$dark" docs/reference/captures/mscalc-dark.png
    for mode in "${modes[@]}"; do
        for theme in light dark; do
            source_capture="$(capture_path "$mode" "$theme")"
            destination="$(committed_mode_path "$mode" "$theme")"
            cp "$source_capture" "$destination"
        done
    done
    python3 - "$root" "$out_dir" <<'PY'
import hashlib
import json
import pathlib
import re
import struct
import sys

root = pathlib.Path(sys.argv[1])
out_dir = pathlib.Path(sys.argv[2])
modes = ("std", "sci", "prog", "date", "unit", "graph")
themes = ("light", "dark")


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def png_size(path):
    data = path.read_bytes()
    assert data.startswith(b"\x89PNG\r\n\x1a\n"), f"not a PNG: {path}"
    width, height = struct.unpack(">II", data[16:24])
    return [width, height]


def load_result(name):
    report = json.loads((out_dir / name).read_text())
    assert "result" in report, report
    return report["result"]


def sub_once(text, pattern, replacement):
    updated, count = re.subn(
        pattern, lambda _match: replacement, text, flags=re.MULTILINE
    )
    assert count == 1, f"README pattern expected 1 match, got {count}: {pattern!r}"
    return updated


standard_path = root / "docs/reference/windows11-standard-evidence.json"
standard = json.loads(standard_path.read_text())
standard_hashes = {}
for theme in themes:
    rel = f"docs/reference/captures/mscalc-{theme}.png"
    path = root / rel
    digest = sha256(path)
    standard_hashes[theme] = digest
    entry = standard["deterministic_captures"][theme]
    entry["path"] = rel
    entry["size"] = png_size(path)
    entry["sha256"] = digest

metrics = standard["comparison_metrics"]
raw_metrics = metrics["raw_genuine_reference"]
aligned_metrics = metrics["client_area_aligned"]
standard_raw = {}
standard_aligned = {}
for theme in themes:
    raw_result = load_result(f"standard-{theme}-raw.json")
    aligned_result = load_result(f"standard-{theme}-aligned.json")
    standard_raw[theme] = raw_result
    standard_aligned[theme] = aligned_result

    raw_entry = raw_metrics[theme]
    raw_entry["against"] = f"docs/reference/windows/windows11-standard-{theme}.png"
    raw_entry["common_area"] = [raw_result["width"], raw_result["height"]]
    raw_entry["differing_pixels"] = raw_result["differing_pixels"]
    raw_entry["total_pixels"] = raw_result["total_pixels"]
    raw_entry["difference_fraction"] = raw_result["difference_fraction"]
    raw_entry["layout_similarity"] = round(raw_result["layout_similarity"], 3)
    raw_entry["perceptual_similarity"] = round(raw_result["perceptual_similarity"], 3)
    raw_entry["max_channel_delta"] = raw_result["max_channel_delta"]

    aligned_entry = aligned_metrics[theme]
    aligned_entry["differing_pixels"] = aligned_result["differing_pixels"]
    aligned_entry["total_pixels"] = aligned_result["total_pixels"]
    aligned_entry["difference_fraction"] = aligned_result["difference_fraction"]
    aligned_entry["layout_similarity"] = round(aligned_result["layout_similarity"], 3)
    aligned_entry["perceptual_similarity"] = round(aligned_result["perceptual_similarity"], 3)

standard_path.write_text(json.dumps(standard, indent=2, ensure_ascii=False) + "\n")

modes_path = root / "docs/reference/windows11-modes-evidence.json"
modes_doc = json.loads(modes_path.read_text())
mode_lightdark = {}
for mode in modes:
    for theme in themes:
        rel = f"docs/reference/captures/modes/mscalc-{mode}-{theme}.png"
        path = root / rel
        entry = modes_doc["deterministic_captures"][f"{mode}-{theme}"]
        entry["path"] = rel
        entry["size"] = png_size(path)
        entry["sha256"] = sha256(path)
    result = load_result(f"light-vs-dark-{mode}.json")
    mode_lightdark[mode] = result
    entry = modes_doc["comparison_metrics"]["light_vs_dark"][mode]
    entry["differing_pixels"] = result["differing_pixels"]
    entry["total_pixels"] = result["total_pixels"]

mode_references = {
    "scientific-light": (
        "mode-ref-sci-light.json",
        "docs/reference/captures/modes/mscalc-sci-light.png",
        "docs/reference/windows/microsoft-scientific-light.png",
        24,
    ),
}
mode_reference_results = {}
mode_reference_metrics = modes_doc["comparison_metrics"]["genuine_reference_aligned"]
for key, (result_name, capture_rel, against_rel, tolerance) in mode_references.items():
    result = load_result(result_name)
    mode_reference_results[key] = result
    entry = mode_reference_metrics[key]
    entry["capture"] = capture_rel
    entry["against"] = against_rel
    entry["tolerance"] = tolerance
    entry["differing_pixels"] = result["differing_pixels"]
    entry["total_pixels"] = result["total_pixels"]
    entry["difference_fraction"] = result["difference_fraction"]
    entry["layout_similarity"] = round(result["layout_similarity"], 3)
    entry["perceptual_similarity"] = round(result["perceptual_similarity"], 3)
    entry["max_channel_delta"] = result["max_channel_delta"]

modes_path.write_text(json.dumps(modes_doc, indent=2, ensure_ascii=False) + "\n")

readme_path = root / "docs/reference/README.txt"
readme = readme_path.read_text()
for theme in themes:
    digest = standard_hashes[theme]
    readme = sub_once(
        readme,
        rf"captures/mscalc-{theme}\.png \(sha256 [0-9a-f]{{64}}\)",
        f"captures/mscalc-{theme}.png (sha256 {digest})",
    )

    raw_result = standard_raw[theme]
    raw_replacement = (
        f"- {theme}: {raw_result['differing_pixels']}/{raw_result['total_pixels']} pixels differ "
        f"({raw_result['difference_fraction'] * 100:.2f}%), "
        f"layout_similarity {round(raw_result['layout_similarity'], 3):.3f},\n"
        f"  perceptual_similarity {round(raw_result['perceptual_similarity'], 3):.3f}, "
        f"common area {raw_result['width']}x{raw_result['height']}."
    )
    readme = sub_once(
        readme,
        rf"- {theme}: \d+/\d+ pixels differ \([\d.]+%\), layout_similarity [\d.]+,\n"
        rf"  perceptual_similarity [\d.]+, common area \d+x\d+\.",
        raw_replacement,
    )

    aligned_result = standard_aligned[theme]
    aligned_replacement = (
        f"- {theme}: {aligned_result['differing_pixels']}/{aligned_result['total_pixels']} pixels differ "
        f"({aligned_result['difference_fraction'] * 100:.2f}%), "
        f"layout_similarity {round(aligned_result['layout_similarity'], 3):.3f},\n"
        f"  perceptual_similarity {round(aligned_result['perceptual_similarity'], 3):.3f}."
    )
    readme = sub_once(
        readme,
        rf"- {theme}: \d+/\d+ pixels differ \([\d.]+%\), layout_similarity [\d.]+,\n"
        rf"  perceptual_similarity [\d.]+\.(?=\n)",
        aligned_replacement,
    )

for mode in modes:
    result = mode_lightdark[mode]
    readme = sub_once(
        readme,
        rf"^- {mode}:\s+\d+/\d+ pixels differ$",
        f"- {mode + ':':<5} {result['differing_pixels']}/{result['total_pixels']} pixels differ",
    )

for key, result in mode_reference_results.items():
    readme = sub_once(
        readme,
        rf"^- {key}: \d+/\d+ pixels differ \([\d.]+%\), layout_similarity [\d.]+,\n"
        rf"  perceptual_similarity [\d.]+\.$",
        (
            f"- {key}: {result['differing_pixels']}/{result['total_pixels']} pixels differ "
            f"({result['difference_fraction'] * 100:.2f}%), "
            f"layout_similarity {round(result['layout_similarity'], 3):.3f},\n"
            f"  perceptual_similarity {round(result['perceptual_similarity'], 3):.3f}."
        ),
    )
readme_path.write_text(readme)
print("evidence hashes/metrics and README hashes/metrics updated")
PY
    echo "reference captures updated under docs/reference/captures"
fi

regression_compare() {
    local label="$1"
    local capture="$2"
    local reference="$3"
    if [[ ! -f "$reference" ]]; then
        echo "pixel regression reference missing for $label: $reference (run just visual-reference)" >&2
        exit 1
    fi
    local comparison
    comparison="$(
        craft-anything-cli --allow-run \
            --project "$root/target/craft-project" \
            web-pixels-compare \
            --before "{\"path\":\"$capture\"}" \
            --after "{\"path\":\"$reference\"}" \
            --tolerance 0 \
            --output-format json
    )"
    python3 - "$label" "$reference" "$comparison" <<'PY'
import json
import sys

label, reference, raw = sys.argv[1:4]
report = json.loads(raw)
if "result" not in report:
    raise SystemExit(f"pixel regression compare failed [{label}]: {report}")
result = report["result"]
assert result["comparable"], result
assert result["width"] == 360 and result["height"] == 540, result
assert result["identical"], (
    f"pixel regression failed [{label}]: "
    f"{result['differing_pixels']}/{result['total_pixels']} pixels differ "
    f"from {reference}; run `just visual-reference` to refresh deterministic captures and evidence"
)
assert result["differing_pixels"] == 0, result
assert result["max_channel_delta"] == 0, result
print(
    f"pixel regression OK [{label}]: identical to committed deterministic capture "
    f"({result['total_pixels']} pixels)"
)
PY
}

for mode in "${modes[@]}"; do
    for theme in light dark; do
        regression_compare \
            "$mode-$theme" \
            "$(capture_path "$mode" "$theme")" \
            "$(committed_mode_path "$mode" "$theme")"
    done
done
for theme in light dark; do
    regression_compare \
        "standard-capture-$theme" \
        "$(capture_path std "$theme")" \
        "$(committed_standard_path "$theme")"
done
