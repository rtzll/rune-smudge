#!/bin/sh
# Produce a self-contained static site. Keep wasm-bindgen matched to the lockfile.
set -eu
cd "$(dirname "$0")/.."
export PATH="$PWD/target/tools/bin:$PATH"
version=$(awk '/^name = "wasm-bindgen"$/ {getline; gsub(/"/,"",$3); print $3; exit}' Cargo.lock)
if [ "$(wasm-bindgen --version 2>/dev/null || true)" != "wasm-bindgen $version" ]; then
    echo "Install the local CLI with cargo install wasm-bindgen-cli --version $version --locked --root target/tools" >&2
    exit 1
fi
# Keep local home directories out of embedded Rust diagnostics.
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=~"
cargo build --lib --locked --profile web --target wasm32-unknown-unknown --target-dir target/wasm
out=$(mktemp -d target/.site.XXXXXX)
trap 'rm -rf "$out"' EXIT
wasm-bindgen --target web --no-typescript --remove-name-section --out-dir "$out" --out-name smudge \
    target/wasm/wasm32-unknown-unknown/web/rune_smudge.wasm
# Ship the module compressed to fit static hosts with a per-file size limit.
gzip -nf -9 "$out/smudge_bg.wasm"
cp web/index.html web/social.jpg assets/AppIcon.png demo/preview.jpg demo/smudge.mp4 "$out/"
# Rune requests its extended character sets after drawing the first frame.
fonts=$(cargo metadata --locked --format-version 1 --filter-platform wasm32-unknown-unknown | python3 -c '
import json,sys,pathlib
print(next(pathlib.Path(p["manifest_path"]).parent / "assets"
           for p in json.load(sys.stdin)["packages"] if p["name"]=="rune-text-fonts"))')
cp "$fonts"/web/Inter-*.ttf "$fonts"/*-LICENSE.txt "$out/"
if [ "$(wc -c < "$out/smudge_bg.wasm.gz")" -gt 26214400 ]; then
    echo "Compressed WebAssembly exceeds the 25 MiB asset limit." >&2
    exit 1
fi
if [ -d target/site ]; then
    mv target/site "$out.previous"
fi
mv "$out" target/site
if [ -d "$out.previous" ]; then
    rm -rf "$out.previous"
fi
echo "Serve target/site on localhost or HTTPS"
