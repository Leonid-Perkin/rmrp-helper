#!/usr/bin/env bash
# Package the native Linux executable; leave display drivers to the host.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
[[ "$(uname -s)" == Linux && "$(uname -m)" == x86_64 ]] || {
    echo 'Only Linux x86_64 is supported by this packaging script.' >&2
    exit 1
}
tool="${APPIMAGETOOL:?Set APPIMAGETOOL to the absolute path of a verified appimagetool AppImage}"
[[ "$tool" = /* && -x "$tool" ]] || {
    echo 'APPIMAGETOOL must be an absolute path to an executable.' >&2
    exit 1
}
output="${1:-$root/dist/RMRP-helper-linux-x86_64.AppImage}"
[[ "$output" = /* ]] || output="$PWD/$output"
mkdir -p "$(dirname "$output")"
if [[ -e "$output" ]]; then
    echo "Refusing to overwrite $output" >&2
    exit 1
fi

work="$(mktemp -d)"
trap 'rm -rf -- "$work"' EXIT
appdir="$work/RMRP-helper.AppDir"

cargo build --release --locked -p rmrp-ui
binary="${CARGO_TARGET_DIR:-$root/target}/release/rmrp-ui"
install -Dm755 "$binary" "$appdir/usr/bin/rmrp-helper"
ldd "$appdir/usr/bin/rmrp-helper" | tee "$work/ldd.txt"
if grep -q 'not found' "$work/ldd.txt"; then
    echo 'Missing runtime dependencies.' >&2
    exit 1
fi
"$appdir/usr/bin/rmrp-helper" --self-check

cat > "$appdir/AppRun" <<'APP_RUN'
#!/bin/sh
set -eu
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/bin/rmrp-helper" "$@"
APP_RUN
chmod 755 "$appdir/AppRun"

cat > "$appdir/rmrp-helper.desktop" <<'DESKTOP'
[Desktop Entry]
Type=Application
Name=RMRP-helper
Comment=Offline reference for RMRP
Comment[ru]=Автономный справочник для RMRP
Exec=rmrp-helper
Icon=rmrp-helper
Terminal=false
Categories=Utility;
DESKTOP
desktop-file-validate "$appdir/rmrp-helper.desktop"
convert 'app.ico[0]' -resize 256x256 "$appdir/rmrp-helper.png"
install -Dm644 "$appdir/rmrp-helper.desktop" "$appdir/usr/share/applications/rmrp-helper.desktop"
install -Dm644 "$appdir/rmrp-helper.png" "$appdir/usr/share/icons/hicolor/256x256/apps/rmrp-helper.png"
ln -s rmrp-helper.png "$appdir/.DirIcon"

ARCH=x86_64 "$tool" --appimage-extract-and-run "$appdir" "$output"
chmod 755 "$output"
"$output" --appimage-extract-and-run --version
"$output" --appimage-extract-and-run --self-check
(
    cd "$(dirname "$output")"
    sha256sum "$(basename "$output")" > "$(basename "$output").sha256"
)
printf 'AppImage: %s\n' "$output"
