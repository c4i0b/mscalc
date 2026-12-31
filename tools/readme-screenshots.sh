#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

cargo build --quiet
out_dir="$root/docs/assets/screenshots"
mkdir -p "$out_dir"
rm -f "$out_dir"/*.png
config_dir="${TMPDIR:-/tmp}/mscalc-readme-config"
rm -rf "$config_dir"
mkdir -p "$config_dir/mscalc"
cat > "$config_dir/mscalc/settings.conf" <<'CONF'
number_format=system
theme=system
angle_unit=radians
language=en
last_mode=std
last_category=length
CONF

capture() {
    local mode="$1" theme="$2" output="$3" actions="$4"
    local target="$out_dir/$output"
    xvfb-run -a -s "-screen 0 1280x1400x24" bash -c '
        set -euo pipefail
        export XDG_CONFIG_HOME="$1"
        unset GTK_THEME
        mode="$2"
        theme="$3"
        output="$4"
        actions="$5"
        WINIT_X11_SCALE_FACTOR=2 ./target/debug/mscalc --mode "$mode" --theme "$theme" &
        pid=$!
        sleep 1.6
        wid=$(xdotool search --onlyvisible --name Calculator | head -1)
        xdotool windowfocus "$wid"
        xdotool mousemove 1200 1350
        sleep 0.2
        eval "$actions"
        sleep 0.5
        xdotool mousemove 1200 1350
        sleep 0.2
        import -window "$wid" "$output"
        kill "$pid"
        wait "$pid" 2>/dev/null || true
    ' _ "$config_dir" "$mode" "$theme" "$target" "$actions"
    printf 'wrote %s\n' "$output"
}

capture_accent() {
    local output="$1" rgb="$2" actions="$3"
    local target="$out_dir/$output"
    local home="$config_dir/home-${output%.png}"
    mkdir -p "$home/.config/mscalc"
    cat > "$home/.config/mscalc/settings.conf" <<'CONF'
number_format=system
theme=system
angle_unit=radians
language=en
last_mode=std
last_category=length
CONF
    printf '[Colors:Window]\nBackgroundNormal=32,32,32\n[Colors:Selection]\nBackgroundNormal=%s\n' \
        "$rgb" > "$home/.config/kdeglobals"
    xvfb-run -a -s "-screen 0 1280x1400x24" bash -c '
        set -euo pipefail
        export HOME="$1"
        unset XDG_CONFIG_HOME GTK_THEME
        output="$2"
        actions="$3"
        WINIT_X11_SCALE_FACTOR=2 ./target/debug/mscalc --mode std --theme system &
        pid=$!
        sleep 1.6
        wid=$(xdotool search --onlyvisible --name Calculator | head -1)
        xdotool windowfocus "$wid"
        xdotool mousemove 1200 1350
        sleep 0.2
        eval "$actions"
        sleep 0.5
        xdotool mousemove 1200 1350
        sleep 0.2
        import -window "$wid" "$output"
        kill "$pid"
        wait "$pid" 2>/dev/null || true
    ' _ "$home" "$target" "$actions"
    printf 'wrote %s\n' "$output"
}

capture std light standard-light.png "xdotool type --delay 60 '1234+567='"
capture sci dark scientific-dark.png "xdotool type --delay 80 '144@+2^5='"
capture prog dark programmer-dark.png "xdotool type --delay 60 '255'; sleep 0.2; xdotool key F5"
capture std dark menu-dark.png "xdotool mousemove --window \$wid 44 48 click 1; sleep 0.4"
capture std dark menu-dark-bottom.png "xdotool mousemove --window \$wid 44 48 click 1; sleep 0.4; xdotool mousemove --window \$wid 300 600; xdotool click --repeat 25 --delay 20 5; sleep 0.4"
capture std dark settings-dark.png "xdotool key F1; sleep 0.5"
capture date dark date-dark.png "xdotool mousemove --window \$wid 320 260 click 1; sleep 0.2; xdotool key ctrl+a; xdotool type --delay 40 '01/01/2024'; sleep 0.2; xdotool mousemove --window \$wid 320 390 click 1; sleep 0.2; xdotool key ctrl+a; xdotool type --delay 40 '12/31/2026'; sleep 0.2; xdotool mousemove --window \$wid 676 266 click 1; sleep 0.3; xdotool mousemove 1200 1350"
capture unit dark unit-dark.png "xdotool key Escape; sleep 0.2; xdotool type --delay 60 '250'"
capture graph dark graphing-dark.png "xdotool mousemove --window \$wid 300 202 click 1; sleep 0.2; xdotool type --delay 60 'sin(x)'; sleep 0.2; xdotool key Return; sleep 0.3; xdotool mousemove --window \$wid 688 202 click 1; sleep 0.3; xdotool mousemove --window \$wid 300 202 click 1; sleep 0.2; xdotool type --delay 60 'cos(x)'; sleep 0.2; xdotool key Return; sleep 0.5; xdotool mousemove 1200 1350"
capture_accent standard-dark-purple.png "138,92,245" "xdotool type --delay 60 '1234+567='"
capture_accent standard-dark-green.png "34,160,107" "xdotool type --delay 60 '1234+567='"
capture_accent standard-dark-orange.png "230,126,34" "xdotool type --delay 60 '1234+567='"
