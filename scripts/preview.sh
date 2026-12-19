#!/bin/bash
# Keep the recording cursor out of the interactive app.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v ffmpeg >/dev/null || { echo "Install FFmpeg to record previews." >&2; exit 1; }
python3 -c 'import PIL.ImageFont' || { echo "Install Pillow for the video cursor." >&2; exit 1; }
cargo build --locked
out=${CARGO_TARGET_DIR:-target}
stage=$(mktemp -d "$out/.preview.XXXXXX")
trap 'rm -rf "$stage"' EXIT

fps=60
"$out/debug/rune-smudge" --scene fresh --script scripts/demo.json \
    --video "$stage/label.mp4" --fps "$fps" --scale 2 --duration auto --crf 12

# Use the same timeline for the pointer, pressed ring and Shift indicator.
python3 scripts/cursor.py "$fps" | ffmpeg -v error -i "$stage/label.mp4" \
    -f rawvideo -pix_fmt rgba -s 1520x1840 -r "$fps" -i pipe:0 \
    -filter_complex 'overlay=shortest=1' -c:v libx264 -crf 16 -pix_fmt yuv420p \
    -movflags +faststart "$stage/smudge.mp4"

ffmpeg -v error -i "$stage/smudge.mp4" -filter_complex \
    "fps=15,scale=532:-2:flags=lanczos,split[a][b];[a]palettegen=max_colors=192[p];[b][p]paletteuse=dither=none:diff_mode=rectangle" \
    -loop 0 "$stage/hero.gif"
mkdir -p demo
ffmpeg -v error -ss 3.1 -i "$stage/smudge.mp4" -frames:v 1 -q:v 3 "$stage/preview.jpg"
mv "$stage/smudge.mp4" "$stage/hero.gif" "$stage/preview.jpg" demo/
