# /// script
# dependencies = ["pillow", "numpy"]
# ///
"""Draws home/icons/shadow-card.png and shadow-dock.png for home/Shadow.qml: uv run shadow.py
The shadow is made here once, so the phone only lays a small picture around a panel instead of blurring it in every frame."""

from pathlib import Path

import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter

K = 1032 / 387  # pixels of the phone's screen for one unit
OUT, DOWN, BLUR = (
    20,
    5,
    7,
)  # how far the picture goes beyond the panel, how far the shadow lies below it, how soft it is
for name, r in (
    ("card", 60 / K),
    ("dock", 40 / K + 17),
):  # their round corners: r24 in home/Look.qml (cards and the weather), r16 + curve(tile)
    edge = round((OUT + r + 14) * K)  # this much at each side is drawn as it is, the single pixel between is stretched
    size, big = 2 * edge + 1, 4

    def panel(down, r=r, size=size, big=big):
        m = Image.new("L", (size * big, size * big))
        o = round(OUT * K) * big
        ImageDraw.Draw(m).rounded_rectangle(
            (o, o + down * K * big, size * big - o - 1, size * big - o - 1 + down * K * big), r * K * big, fill=255
        )
        return m.resize((size, size), Image.LANCZOS)

    soft = panel(DOWN).filter(ImageFilter.GaussianBlur(BLUR * K))
    alpha = ImageChops.multiply(soft, ImageChops.invert(panel(0)))  # nothing under the panel: the dock is translucent
    a = np.asarray(alpha)
    assert a[0].max() <= 2 and a[:, 0].max() <= 2 and a[edge, edge] == 0, "the shadow is cut off at the picture's edge"
    out = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    out.putalpha(alpha)
    out.save(Path(__file__).parent / f"home/icons/shadow-{name}.png", optimize=True)
    print(name, size, edge)
