# /// script
# dependencies = ["pillow"]
# ///
"""The phone's real outline, for pictures: the notch with its round shoulders, the screen's corners, the body around it.

The notch's rectangle and the corners are the phone's own settings (desktop/sailfish/silica: cutouts, rounded_corners).
Its curves, the camera and the body are measured in photos and in the maker's picture of the phone; 1 unit = 1 screen pixel.
"""

from PIL import Image, ImageDraw

W, H = 1032, 2272
LEFT, RIGHT, DEEP = 310, 724, 66  # the notch
SHOULDER, CHIN = 38, 28  # its curve into the screen's top edge, and its own lower corners: together its depth
ABOVE, BELOW = 35, 40  # the screen's corners
SIDE, TOP, FOOT, METAL, BODY = (
    48,
    62,
    118,
    22,
    24,
)  # from the screen to the body's edges, the metal rim, the body's corners
SS = 4


def visible(size=(W, H)):
    """Mask of what can be seen of the screen: 255, and 0 behind the notch and the corners."""
    k = size[0] / W * SS
    m = Image.new("L", (size[0] * SS, size[1] * SS), 0)
    d = ImageDraw.Draw(m)
    box = lambda x0, y0, x1, y1: [round(v * k) for v in (x0, y0, x1, y1)]
    d.rounded_rectangle((0, 0, m.width - 1, m.height // 2), round(ABOVE * k), 255)
    d.rounded_rectangle((0, m.height // 4, m.width - 1, m.height - 1), round(BELOW * k), 255)
    d.rounded_rectangle(box(LEFT, -DEEP, RIGHT, DEEP), round(CHIN * k), 0)
    for edge, way in ((LEFT, -1), (RIGHT, 1)):
        x = sorted((edge, edge + way * (SHOULDER - 1)))
        d.rectangle(box(x[0], 0, x[1], SHOULDER), 0)
        c = edge + way * SHOULDER
        d.pieslice(box(c - SHOULDER, 0, c + SHOULDER, 2 * SHOULDER), *((270, 360) if way < 0 else (180, 270)), 255)
    return m.resize(size, Image.LANCZOS)


def screen(im):
    """The picture of the screen with black where nothing can be seen."""
    im = im.convert("RGB")
    return Image.composite(im, Image.new("RGB", im.size, "black"), visible(im.size))


def phone(im, h):
    """The screen, h high, in the phone's body."""
    k = h / H
    big = lambda v: round(v * k * SS)
    w = round(W * k)
    size = (w + 2 * round(SIDE * k), h + round(TOP * k) + round(FOOT * k))
    out = Image.new("RGBA", (size[0] * SS, size[1] * SS))
    d = ImageDraw.Draw(out)
    edge = (0, 0, out.width - 1, out.height - 1)
    d.rounded_rectangle(edge, big(BODY), "#2B2D33", "#5A5E69", max(SS, big(4)))
    d.rounded_rectangle((big(METAL), big(METAL), edge[2] - big(METAL), edge[3] - big(METAL)), big(BODY - 8), "black")
    out = out.resize(size, Image.LANCZOS)
    at = (round(SIDE * k), round(TOP * k))
    out.paste(screen(im.convert("RGB").resize((w, h), Image.LANCZOS)), at, rounded(w, h, k))
    lens = Image.new("RGBA", size)
    big_lens = Image.new("RGBA", (big(44), big(44)))
    ImageDraw.Draw(big_lens).ellipse(
        (0, 0, big_lens.width - 1, big_lens.height - 1), "#0B0D12", "#23262E", max(1, big(5))
    )
    ImageDraw.Draw(big_lens).ellipse([round(v * big_lens.width) for v in (0.36, 0.36, 0.64, 0.64)], "#1B2740")
    big_lens = big_lens.resize((max(1, round(44 * k)),) * 2, Image.LANCZOS)
    lens.paste(
        big_lens,
        (round(at[0] + (LEFT + RIGHT) / 2 * k - big_lens.width / 2), round(at[1] + 20 * k - big_lens.height / 2)),
    )
    out.alpha_composite(lens)
    return out


def rounded(w, h, k):
    """The screen's corners alone, so that the body's black shows around them."""
    m = Image.new("L", (w * SS, h * SS))
    ImageDraw.Draw(m).rounded_rectangle((0, 0, m.width - 1, m.height - 1), round(ABOVE * k * SS), 255)
    return m.resize((w, h), Image.LANCZOS)


if __name__ == "__main__":
    m = visible()
    at = m.getpixel
    assert at((516, 60)) == 0 and at((516, 70)) == 255  # behind the notch, under it
    assert at((305, 3)) == 0 and at((268, 3)) == 255  # the shoulder reaches past the rectangle
    assert at((312, 64)) == 255 and at((2, 2)) == 0 and at((40, 2)) == 255
    print("ok")
