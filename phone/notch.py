# /// script
# dependencies = ["pillow"]
# ///
"""What stands too close to the notch in a picture of the screen: anything but a smooth background within 16 units under it or 8 beside it.

uv run notch.py <pictures>      one line for each that has something there
"""

import sys
from pathlib import Path

import outline
from PIL import Image, ImageChops, ImageFilter

U = outline.W / 387
UNDER, BESIDE = round(16 * U), round(8 * U)


def zone():
    """Mask of the places which stay free."""
    seen = outline.visible()
    hole = Image.new("L", seen.size)
    hole.paste(seen.crop((200, 0, 832, outline.DEEP + 2)).point(lambda v: 255 if v < 128 else 0), (200, 0))
    wide = hole.filter(
        ImageFilter.MaxFilter(2 * BESIDE - 1)
    )  # ponytail: a square, so a little more at the shoulders' slopes
    low = Image.new("L", seen.size)
    for y in range(0, UNDER, 8):
        low = ImageChops.lighter(low, ImageChops.offset(hole, 0, y))
    low = ImageChops.lighter(low, ImageChops.offset(hole, 0, UNDER - 1))
    inside = seen.point(lambda v: 255 if v == 255 else 0).filter(ImageFilter.MinFilter(5))
    out = ImageChops.multiply(ImageChops.lighter(wide, low), inside)
    out.paste(0, (0, outline.DEEP + UNDER, *out.size))
    out.paste(0, (0, 0, out.width, 3))
    return out


ZONE = zone()


def near(im):
    """(left, top, right, bottom) of what is there, or None."""
    im = im.convert("RGB")
    if im.size != (outline.W, outline.H):
        return None
    edges = Image.new("L", im.size)
    for x, y in ((2, 0), (0, 2)):
        for band in ImageChops.difference(im, ImageChops.offset(im, x, y)).split():
            edges = ImageChops.lighter(edges, band)
    return ImageChops.multiply(edges.point(lambda v: 255 if v > 12 else 0), ZONE).getbbox()


def line(name, im):
    box = near(im)
    if not box:
        return ""
    under = box[3] > outline.DEEP + 2
    return f"NEAR {name}: something {f'from {(box[1] - outline.DEEP) / U:.0f} under' if under and box[1] >= outline.DEEP else 'beside'} the notch, at {box}"


if __name__ == "__main__":
    plain = Image.new("RGB", (outline.W, outline.H), "#222436")
    assert near(plain) is None
    for box, hit in (
        ((400, 80, 440, 100), 1),
        ((400, 112, 440, 130), 0),
        ((280, 45, 300, 60), 1),
        ((200, 20, 240, 60), 0),
    ):
        im = plain.copy()
        im.paste("white", box)
        assert bool(near(im)) == bool(hit), (box, near(im))
    for f in sys.argv[1:]:
        if t := line(Path(f).stem, Image.open(f)):
            print(t)
