#!/usr/bin/env bash
# X11 smoke test in an isolated data directory. Run inside Xvfb with Openbox.
set -euo pipefail

binary="$(realpath "${1:?Pass the path to the release binary}")"
work="$(mktemp -d)"
app_pid=
wm_pid=
finish() {
    if [[ -n "$app_pid" ]]; then kill "$app_pid" 2>/dev/null || true; wait "$app_pid" 2>/dev/null || true; fi
    if [[ -n "$wm_pid" ]]; then kill "$wm_pid" 2>/dev/null || true; wait "$wm_pid" 2>/dev/null || true; fi
    rm -rf -- "$work"
}
trap finish EXIT
export XDG_DATA_HOME="$work/data"
export XDG_CONFIG_HOME="$work/config"
export XDG_CACHE_HOME="$work/cache"
export LIBGL_ALWAYS_SOFTWARE=1
unset WAYLAND_DISPLAY WAYLAND_SOCKET DBUS_SESSION_BUS_ADDRESS
export XDG_SESSION_TYPE=x11
mkdir -p "$XDG_DATA_HOME" "$XDG_CONFIG_HOME" "$XDG_CACHE_HOME"

openbox >"$work/wm.log" 2>&1 &
wm_pid=$!
# Wait until the window manager is ready.
for _ in $(seq 1 50); do
    if xprop -root _NET_SUPPORTING_WM_CHECK | grep -q 'window id'; then break; fi
    sleep 0.2
done
xprop -root _NET_SUPPORTING_WM_CHECK | grep -q 'window id'

"$binary" >"$work/app.log" 2>&1 &
app_pid=$!
window_pattern='^RMRP-helper 0\.4\.0'
visible() { xdotool search --onlyvisible --name "$window_pattern" >/dev/null 2>&1; }
wait_state() {
    local expected="$1"
    for _ in $(seq 1 100); do
        if ! kill -0 "$app_pid" 2>/dev/null; then cat "$work/app.log"; return 1; fi
        if [[ "$expected" == visible ]] && visible; then return 0; fi
        if [[ "$expected" == hidden ]] && ! visible; then return 0; fi
        sleep 0.2
    done
    cat "$work/app.log"
    echo "Expected window state: $expected" >&2
    return 1
}
wait_state visible
sleep .5
xdotool key F10
wait_state hidden
# Normal repeated launch must show the existing window.
timeout 5 "$binary"
wait_state visible
sleep .5
xdotool key F10
wait_state hidden
sleep .5
xdotool key F10
wait_state visible
sleep .5
# Verify actual minimize/restore using the same CLI GNOME users can bind.
"$binary" --toggle-window
wait_state hidden
"$binary" --toggle-window
wait_state visible
kill -0 "$app_pid"
echo "X11 smoke passed: window shown, minimized, and restored."

# Use the actual keyboard shortcuts and X selection in a narrow viewport.
window="$(xdotool search --onlyvisible --name "$window_pattern" | head -n1)"
xdotool windowactivate --sync "$window"
xdotool windowsize --sync "$window" 360 640
xdotool key --clearmodifiers ctrl+f
sleep 0.4
xdotool type --delay 80 '30.2'
for _ in $(seq 1 12); do
    sleep 0.5
    xdotool key Return
    sleep 0.2
    xdotool key ctrl+shift+n
    sleep 0.2
    if [[ "$(timeout 2 xclip -selection clipboard -o 2>/dev/null || true)" == "30.2" ]]; then
        xdotool key Escape shift+F10
        echo "X11 compact search and clipboard passed."
        exit 0
    fi
    xdotool key ctrl+f
done
echo "Expected article number 30.2 in X11 clipboard" >&2
exit 1
