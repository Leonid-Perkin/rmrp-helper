#!/usr/bin/env bash
# Produce a native, ad-hoc signed macOS disk image for testing, not notarized.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
[[ "$(uname -s)" == Darwin ]] || { echo 'macOS is required.' >&2; exit 1; }
arch="$(uname -m)"
case "$arch" in
    x86_64|arm64) ;;
    *) echo "Unsupported architecture: $arch" >&2; exit 1 ;;
esac
output="${1:-$root/dist/RMRP-helper-macos-$arch.dmg}"
[[ "$output" = /* ]] || output="$PWD/$output"
mkdir -p "$(dirname "$output")"
if [[ -e "$output" || -e "$output.sha256" ]]; then
    echo "Refusing to overwrite $output or its checksum" >&2
    exit 1
fi

cargo build --release --locked -p rmrp-ui
binary="${CARGO_TARGET_DIR:-$root/target}/release/rmrp-ui"
version_line="$("$binary" --version)"
version="${version_line##* }"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || {
    echo 'Expected a numeric bundle version.' >&2
    exit 1
}

work="$(mktemp -d)"
trap 'rm -rf -- "$work"' EXIT
stage="$work/staging"
app="$stage/RMRP-helper.app"
mkdir -p "$app/Contents/MacOS"
install -m 755 "$binary" "$app/Contents/MacOS/rmrp-helper"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleExecutable</key><string>rmrp-helper</string>
  <key>CFBundleIdentifier</key><string>io.github.Leonid-Perkin.rmrp-helper</string>
  <key>CFBundleName</key><string>RMRP-helper</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
plutil -lint "$app/Contents/Info.plist"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
"$app/Contents/MacOS/rmrp-helper" --self-check
ln -s /Applications "$stage/Applications"
hdiutil create -volname RMRP-helper -srcfolder "$stage" -format UDZO "$output"
hdiutil verify "$output"
(
    cd "$(dirname "$output")"
    shasum -a 256 "$(basename "$output")" > "$(basename "$output").sha256"
    shasum -a 256 -c "$(basename "$output").sha256"
)
printf 'Test DMG (not notarized): %s\n' "$output"
