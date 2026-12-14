# /// script
# dependencies = ["pillow", "numpy"]
# ///
"""Calm wallpapers in the colours of each theme.   uv run wallpapers.py   -> build/wallpapers/<style>-<theme>.jpg"""

import json
import re
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).parent
OUT = HERE / "build/wallpapers"
W, H = 1032, 2272
X, Y = np.meshgrid(np.linspace(0, 1, W), np.linspace(0, H / W, H))  # the same unit both ways; Y goes to 2.2
NOISE = np.random.default_rng(7).uniform(-1, 1, (H, W, 1))  # hides the steps in slow gradients
WHITE = np.ones(3)


def rgb(h):
    return np.array([int(h[-6:][i : i + 2], 16) / 255 for i in (0, 2, 4)])


def mix(a, b, t):
    return a + (b - a) * t


def lay(img, colour, alpha):
    return img + (colour - img) * alpha[..., None]


def step(a, b, v):
    t = np.clip((v - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def glow(x, y, r):
    return np.exp(-((X - x) ** 2 + (Y - y) ** 2) / (2 * r * r))


def luminance(c):
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4) @ np.array([0.2126, 0.7152, 0.0722])


def colours(t):
    """Dark, middle and bright tone. Names under the icons are white, so light themes get a soft middle tone."""
    if t["id"] == "glass":
        return rgb("#10161f"), rgb("#2b3a4d"), rgb("#7f9ab8")
    if t["light"]:
        lo = mix(rgb(t["sub"]), rgb(t["accent"]), 0.35) * 0.78
        return lo, mix(lo, rgb(t["page"]), 0.16), mix(lo, rgb(t["page"]), 0.42)
    return rgb(t["page"]), mix(rgb(t["line"]), rgb(t["accent"]), 0.12), mix(rgb(t["line"]), rgb(t["accent"]), 0.62)


def mist(lo, mid, hi):
    img = np.broadcast_to(lo, (H, W, 3)).copy()
    for c, a, g in (
        (mid, 0.95, glow(0.95, 0.25, 0.55)),
        (hi, 0.42, glow(0, 1.75, 0.5)),
        (mid, 0.7, glow(0.8, 2.2, 0.5)),
    ):
        img = lay(img, c, a * g)
    return img


def dunes(lo, mid, hi):
    img = lay(np.broadcast_to(mix(lo, mid, 0.35), (H, W, 3)), mix(mid, hi, 0.55), 0.85 * glow(0.72, 0.95, 0.42))
    for i in range(6):
        f = i / 5
        ridge = 0.98 + 0.2 * i + 0.075 * np.sin(X * (2.6 + 0.5 * i) + 1.9 * i + 0.4) + 0.03 * np.sin(X * 6.1 + 2.7 * i)
        body = mix(mix(mid, hi, 0.3), lo * 0.9, f**0.75)
        img = lay(img, body, step(0, 0.003, Y - ridge))
        img = lay(
            img,
            mix(body, hi, 0.35),
            0.55 * step(0, 0.003, Y - ridge) * np.exp(-np.clip(Y - ridge, 0, 9) / 0.07) * (1 - 0.7 * f),
        )
    return img


def silk(lo, mid, hi):
    d = 0.83 * Y + 0.55 * X
    v = d + 0.22 * np.sin(1.7 * Y - 2.1 * X + 0.6) + 0.10 * np.sin(3.1 * X + 1.3 * Y + 2)
    fold = 0.5 + 0.5 * np.sin(v * 5.2 + 0.8 * np.sin(v * 2.1 + X))
    img = lay(np.broadcast_to(lo, (H, W, 3)), mid, 0.95 * fold**1.6)
    return lay(img, hi, 0.5 * fold**9 * (0.35 + 0.65 * glow(0.7, 1.1, 0.8)))


def horizon(lo, mid, hi):
    r = np.hypot(X - 0.5, Y - 3.15) - 1.7  # a very large disc rising from below
    img = lay(np.broadcast_to(lo, (H, W, 3)), mid, 0.9 * np.exp(-np.clip(r, 0, 9) / 0.42))
    img = lay(img, hi, 0.6 * np.exp(-np.clip(r, 0, 9) / 0.10) * (0.35 + 0.65 * np.exp(-(((X - 0.62) / 0.33) ** 2))))
    inside = mix(lo, mid, 0.25) * 0.85
    return lay(img, inside, step(0.002, -0.004, r))


STYLES = {"mist": mist, "dunes": dunes, "silk": silk, "horizon": horizon}


def themes():
    js = (HERE / "home/themes.js").read_text(encoding="utf-8")
    return [dict(re.findall(r'(\w+): "([^"]*)"', line)) for line in js.splitlines() if line.startswith("    { id")]


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    worst = {}
    for t in themes():
        for name, draw in STYLES.items():
            img = np.clip(draw(*colours(t)) + NOISE * 0.9 / 255, 0, 1)
            contrast = 1.05 / (np.percentile(luminance(img[::8, ::8]), 99) + 0.05)  # white names on the brightest part
            worst[name] = min(worst.get(name, (99, "")), (round(float(contrast), 1), t["id"]))
            Image.fromarray((img * 255 + 0.5).astype("uint8")).save(
                OUT / f"{name}-{t['id']}.jpg", quality=95, subsampling=0
            )
    print("least contrast of white text:", json.dumps(worst))
    assert min(worst.values())[0] >= 3, "too bright under the white names"
