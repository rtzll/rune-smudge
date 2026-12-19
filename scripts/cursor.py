"""Draw the recording cursor from the same gestures Rune replays."""

import json
import math
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parents[1]
SCALE = 2
SCREEN = (760 * SCALE, 920 * SCALE)
HOTSPOT = (40 * SCALE, 40 * SCALE)


def sprite(pressed, shift):
    # Draw once per state at twice the video resolution for smooth edges.
    scale = SCALE * 2
    canvas = Image.new("RGBA", (160 * scale, 120 * scale))
    draw = ImageDraw.Draw(canvas)
    if pressed:
        accent = "#227CD7" if shift else "#FA8518"
        box = (13 * scale, 13 * scale, 67 * scale, 67 * scale)
        draw.ellipse(box, fill=accent + "42", outline="white", width=4 * scale)
        draw.ellipse(box, outline=accent, width=2 * scale)

    ink = Image.new("RGBA", canvas.size)
    pen = ImageDraw.Draw(ink)
    size = scale * (0.90 if pressed else 1.0)
    arrow = [(0, 0), (0, 34), (9, 26), (16, 41), (23, 38), (16, 23), (29, 23), (0, 0)]
    points = [(40 * scale + x * size, 40 * scale + y * size) for x, y in arrow]
    pen.polygon(points, fill="#131B2B")
    pen.line(points, fill="white", width=2 * scale, joint="curve")
    if shift:
        font = ImageFont.truetype(ROOT / "assets/fonts/Inter-SemiBold.ttf", 17 * scale)
        pen.rounded_rectangle(
            (70 * scale, 69 * scale, 151 * scale, 101 * scale),
            radius=8 * scale,
            fill="#152E60",
            outline="white",
            width=scale,
        )
        pen.text(
            (110 * scale, 85 * scale), "⇧ Shift", font=font, anchor="mm", fill="white"
        )

    shadow = Image.new("RGBA", ink.size, (0, 0, 0, 0))
    shadow.putalpha(
        ink.getchannel("A")
        .filter(ImageFilter.GaussianBlur(2 * scale))
        .point(lambda a: a * 0.36)
    )
    canvas.alpha_composite(shadow, (0, 2 * scale))
    canvas.alpha_composite(ink)
    return canvas.resize((160 * SCALE, 120 * SCALE), Image.Resampling.LANCZOS)


def ease(t):
    t = min(1, max(0, t))
    return t * t * (3 - 2 * t)


def pointer(t, actions):
    released = 0.0
    last_x, last_y = actions[0]["x"], actions[0]["y"]
    for action in actions:
        start = action["t"]
        x, y = action["x"], action["y"]
        if t < start:
            # Travel between strokes only while the button is up.
            gap = start - released
            travel = min(0.58, gap * 0.78)
            f = ease((t - start + travel + 0.08 * gap) / travel)
            return last_x + (x - last_x) * f, last_y + (y - last_y) * f, False

        if action["type"] == "drag":
            # Rune samples each eased drag at 120 Hz, releasing 20 ms later.
            duration = action["dur"]
            steps = math.ceil(duration * 120)
            f = ease(math.floor((t - start) * steps / duration + 1e-7) / steps)
            x += action["dx"] * f
            y += action["dy"] * f
            released = start + duration + 0.02
        else:
            released = start + action.get("hold", 0)
        if t < released:
            return x, y, True
        last_x, last_y = x, y
    return last_x, last_y, False


def main():
    events = json.loads((ROOT / "scripts/demo.json").read_text())
    actions = [e for e in events if "x" in e]
    modifiers = [e for e in events if isinstance(e.get("hold"), str)]
    sprites = {(p, s): sprite(p, s) for p in (False, True) for s in (False, True)}
    fps = int(sys.argv[1])
    for frame in range(round(events[-1]["t"] * fps)):
        t = frame / fps
        x, y, pressed = pointer(t, actions)
        shift = next(
            (e["hold"] == "shift" for e in reversed(modifiers) if e["t"] <= t), False
        )
        canvas = Image.new("RGBA", SCREEN)
        canvas.paste(
            sprites[pressed, shift],
            (round(x * SCALE) - HOTSPOT[0], round(y * SCALE) - HOTSPOT[1]),
        )
        sys.stdout.buffer.write(canvas.tobytes())


if __name__ == "__main__":
    main()
