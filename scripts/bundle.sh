#!/bin/sh
# Build the app in staging. Don't replace a working build until signing succeeds.
set -eu
cd "$(dirname "$0")/.."
cargo build --locked --release
out=${CARGO_TARGET_DIR:-target}
bundle="$out/Smudge.app"
stage=$(mktemp -d "$out/.smudge.XXXXXX")
trap 'rm -rf "$stage"' EXIT
candidate="$stage/Smudge.app"
contents="$candidate/Contents"
icons="$stage/Smudge.iconset"
mkdir -p "$contents/MacOS" "$contents/Resources" "$icons"
cp "$out/release/rune-smudge" "$contents/MacOS/"
cp assets/Info.plist "$contents/"
cp LICENSE assets/fonts/Inter-LICENSE.txt "$contents/Resources/"
for size in 16 32 128 256 512; do
    double=$((size * 2))
    sips -z "$size" "$size" assets/AppIcon.png --out "$icons/icon_${size}x${size}.png" >/dev/null
    sips -z "$double" "$double" assets/AppIcon.png --out "$icons/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$icons" -o "$contents/Resources/Smudge.icns"
plutil -lint "$contents/Info.plist"
codesign --force --sign "${RUNE_SMUDGE_SIGN_IDENTITY:--}" "$candidate"
codesign --verify --strict "$candidate"

if [ -d "$bundle" ]; then
    mv "$bundle" "$stage/previous.app"
fi
if ! mv "$candidate" "$bundle"; then
    if [ -d "$stage/previous.app" ]; then
        mv "$stage/previous.app" "$bundle"
    fi
    exit 1
fi
echo "Built $bundle"
