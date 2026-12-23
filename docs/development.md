# Developing Smudge

Run these commands from the directory containing `Cargo.toml`. The tested setup is macOS with Metal, Rust 1.99.1 or later and the Xcode Command Line Tools. The manifest pins the Rune revision.

## Check a change

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

The tests exercise the Rune input handlers and the simulation without opening a window. On macOS they also render a frame offscreen and check for the blue lettering and orange cap. After editing a shader, run `MTL_DEBUG_LAYER=1 cargo test --locked metal_renders` to validate the bindings, then inspect both starting states and a swipe.

```sh
cargo run --locked -- --snap target/worn.png --scale 1
cargo run --locked -- --scene fresh --snap target/fresh.png --scale 2
cargo run --locked -- --scene fresh --script scripts/demo.json --at 2.5 --snap target/swipe.png
```

Try a diagonal drag across the text, then Shift-drag over a gap. Drag across the cap to check that the letters stay disturbed. Click the cap to reset. Repeat in a tall window to check the cap and brush alignment.

## Run in a browser

Install Rust, Python 3 and gzip. From the project root, run the following commands. The CLI version matches the wasm-bindgen crate in `Cargo.lock`.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked --root target/tools
./scripts/web.sh
python3 -m http.server 8080 --bind 127.0.0.1 --directory target/site
```

Open [localhost](http://127.0.0.1:8080) in a browser with WebGPU. The page decompresses the gzip archive while WebAssembly compiles. If WebGPU is unavailable, the page offers the demo video. To check the fallback, open the site with GPU acceleration disabled.

The [Rust entry point](../src/lib.rs) mounts the same app on a canvas or in a native window. The [web page](../web/index.html) loads the module and handles the fallback. The web build uses the bundled Inter font, so letter widths can differ slightly from the Mac app.

## Record the demo

The preview uses FFmpeg with libx264 and Python 3 with Pillow. From the project directory, run `./scripts/preview.sh`. With [uv](https://github.com/astral-sh/uv), you can also run `uv run --with pillow ./scripts/preview.sh` to supply Pillow for this command.

Rune replays [the gestures](../scripts/demo.json) at 760 × 920 points and 2× scale. [The recording cursor](../scripts/cursor.py) uses the same event times and drag easing. The ring marks a held click, and a Shift keycap appears during repairs. Between gestures the cursor glides to its next starting point. These cues appear only in the recording.

The script updates the [video poster](../demo/preview.jpg), [the video](../demo/smudge.mp4) and [the README loop](../demo/hero.gif) after rendering. To close the loop, three Shift-drags retrace the original strokes in reverse order. The cursor leaves the frame as the last letters settle.

Open Graph and X use a separate [1200 × 630 image](../web/social.jpg). Keep the bottle and lettering inside the central 1200 × 600 area for wide previews.

Debug builds include Rune’s recording tools. For an optimized recording build, use `cargo build --locked --release --features record`.

## Change the artwork

- Edit the text in [label.rs](../src/label.rs). Each line fits a given width and capital height. Asterisks switch print weights. The seed for each letter comes from its position in print order, so changing a line can also change the wear pattern below it.
- Tune the brush radii, grip and spring in [ink.rs](../src/ink.rs). [lib.rs](../src/lib.rs) keeps the gesture chosen on pointer down until release or cancellation.
- [geometry.rs](../src/geometry.rs) maps window points to a 600 × 920 canvas. The origin is at the top center. [render.rs](../src/render.rs) sends the same tilt and scale to the GPU. Keep the cap seam and label curvature in sync with [bottle.wgsl](../src/bottle.wgsl) if you change the bottle shape.
- [ink.wgsl](../src/ink.wgsl) draws one quad per letter into a mask at twice the canvas resolution. Its vertex attributes match the Rust `Glyph` layout. The second pass reads the mask and shades the surface.

The Mac build prefers DIN Alternate Bold and Arial Black from the system. The loader also checks for DejaVu Sans Bold on Linux and Arial Bold and Arial Black on Windows. Those platforms are untested. Missing faces fall back to [Inter SemiBold](../assets/fonts/Inter-SemiBold.ttf), copied unchanged from [Rune’s font assets](https://github.com/anomalyco/rune/tree/14a50e516de01e6f0f5dc48a7d6e145e65578919/crates/rune-text-fonts/assets) with its [font license](../assets/fonts/Inter-LICENSE.txt).

## Package the Mac app

[The bundle script](../scripts/bundle.sh) builds in release mode, stages the icon and licenses, and checks the signature before replacing the previous app. The default signature is ad hoc. To sign locally with a certificate from your keychain, set `RUNE_SMUDGE_SIGN_IDENTITY` to its name. If `CARGO_TARGET_DIR` is set, the app goes there instead of `target/`.

The build uses the checked-in icon. Only when editing [icon.svg](../assets/icon.svg) do you need librsvg to regenerate it.

```sh
rsvg-convert -w 1024 assets/icon.svg -o assets/AppIcon.png
./scripts/bundle.sh
```

## Publish with Cloudflare

[Workers Builds](https://developers.cloudflare.com/workers/ci-cd/builds/) watches the production branch `main`. The build command is `./scripts/build-cloudflare.sh` and the deploy command is `npm run deploy`. The [Linux build script](../scripts/build-cloudflare.sh) installs Rust and a checksum-verified wasm-bindgen CLI. Update the CLI version and checksum together when the lockfile changes.

For a fork, change the Worker name and domain in [cloudflare.config.ts](../cloudflare.config.ts) and update the page and image URLs in [web/index.html](../web/index.html). Use the Node version from `.node-version`. After building the site, check the deployment locally with the pinned Cloudflare CLI.

```sh
npm ci
npm run deploy -- --dry-run
```

Only `target/site` is published. To deploy manually, sign in with `npx cf auth login`, confirm the account with `npx cf auth whoami`, then run `npm run deploy`.
