# Smudge

Drag a fingertip across the back of a sun milk bottle. The letters slip, turn and pile up at the end of each stroke. Hold **Shift** and trace a gap to call the missing letters back. Built for the browser and macOS in Rust with [Rune](https://github.com/anomalyco/rune).

[![An orange ring follows the cursor as it scatters blue letters. With Shift held, the cursor retraces all three strokes in reverse and the letters spring back into place.](demo/hero.gif)](https://smudge.christianrotzoll.com/smudge.mp4)

[Try Smudge](https://smudge.christianrotzoll.com/) · [Watch at 60 fps](https://smudge.christianrotzoll.com/smudge.mp4) · [Build on macOS](#build-on-macos) · [Development](docs/development.md)

In a WebGPU browser, drag with your mouse or a finger. Tap the orange cap to restore the print on a touchscreen. Browsers without WebGPU show the video instead.

## Build on macOS

You’ll need Rust 1.99.1 or later and the Xcode Command Line Tools. From this directory, build and open the locally signed app.

```sh
./scripts/bundle.sh
open "target/Smudge.app"
```

To run directly from the terminal, use `cargo run --locked --release`. The first build fetches the pinned Rune revision and its dependencies.

## Play with the print

The instructions are printed on the bottle. You can smudge them, too.

| Gesture | What happens |
| --- | --- |
| Tap or drag | Loosen the ink. Some letters take a few passes. |
| Hold **Shift** and drag | Mend the print by brushing the loose letters or the spaces they left. |
| Click the orange cap or press **R** | Restore the whole label. |
| Press **W** | Bring back the original wear pattern. |

Changes last until you close the window. With Reduce Motion enabled, letters stop when you let go and return immediately when mended.

## How it works

The [typesetter](src/label.rs) gives each letter a home on the label. The [ink simulation](src/ink.rs) varies the grip of each letter and applies friction as it slides. A damped spring brings it home.

Rune draws the letters into an [ink mask](src/ink.wgsl). The [bottle shader](src/bottle.wgsl) bends that mask around the plastic and refracts it through water droplets. The bottle, sand and fictional packaging are drawn in code.

See the [development guide](docs/development.md) to build for the web, run tests, change the label or record the demo.

## License

[MIT](LICENSE). The bundled [Inter SemiBold](assets/fonts/Inter-LICENSE.txt) fallback uses the SIL Open Font License 1.1.
