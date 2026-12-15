# /// script
# dependencies = ["pillow"]
# ///
"""Pictures for the READMEs of all Sharan repositories and for the site: three screens in the phone's real outline (phone/outline.py)
on a dark blue stage. uv run make.py [folder for the site's .webp [only these names]]      The other repositories lie beside this one.

The home screen is drawn by the program itself on a computer ("uv run check.py today" in home), the rest is from the phone."""

import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

sys.path.insert(0, str(Path(__file__).parents[2] / "phone"))
from outline import phone

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
BROWSER, CAMERA, GALLERY = (REPO.parent / f"sharan_{n}" for n in ("browser", "camera", "gallery"))
RAW = HERE.parent / "progress/readme"  # the single screens of the browser and of Settings
SCREENS = {
    **{
        n: REPO / f"home/build/pictures/today/{n}.png"
        for n in (
            "lock",
            "home",
            "weather",
            "search",
            "controls",
            "themes",
            "icons-water",
            *(f"home-{t}" for t in ("tokyo-night", "nord", "gruvbox-dark", "catppuccin-mocha", "github-light")),
        )
    },
    "switches": REPO / "home/build/pictures/controls.png",  # of "check.py look": with networks
    **{
        n: RAW / f"{n}.png"
        for n in ("tabs", "website", "shield", "youtube", "settings", "settings-looks", "settings-battery")
    },
    **{
        n: RAW / f"{n}.png"
        for n in (
            "video",
            "photo",
            "pro",
            "photos",
            "viewer",
            "albums",
            "keyboard-search",
            "keyboard-typed",
            "keyboard-bulgarian",
        )
    },
}


def stage(phones, size, words=()):
    """(screen, height, x of its middle, y of its middle)"""
    w, h = size
    back = Image.linear_gradient("L").resize((w, h))
    im = Image.composite(Image.new("RGB", size, "#191C30"), Image.new("RGB", size, "#434D8A"), back).convert("RGBA")
    for pic, high, x, y in phones:
        p = phone(Image.open(SCREENS[pic]), high)
        at = (round(x - p.width / 2), round(y - p.height / 2))
        shade = Image.new("RGBA", size)
        shade.paste("#000000A0", (at[0], at[1] + 18), p.getchannel("A"))
        im.alpha_composite(shade.filter(ImageFilter.GaussianBlur(26)))
        im.alpha_composite(p, at)
    font = ImageFont.truetype(str(REPO / "phone/home/fonts/Semibold.ttf"), 34)
    for text, x, y in words:
        ImageDraw.Draw(im).text((x, y), text, "#D5DCFA", font, "mm")
    round_ = Image.new("L", (w * 2, h * 2))
    ImageDraw.Draw(round_).rounded_rectangle((0, 0, w * 2 - 1, h * 2 - 1), 72, 255)
    im.putalpha(round_.resize(size, Image.LANCZOS))
    return im


def three(left, middle, right):
    return stage([(left, 780, 350, 520), (right, 780, 1250, 520), (middle, 880, 800, 520)], (1600, 1040))


THEMES = {
    "tokyo-night": "Tokyo Night",
    "nord": "Nord",
    "gruvbox-dark": "Gruvbox Dark",
    "catppuccin-mocha": "Mocha",
    "github-light": "GitHub Light",
}
ALL = {
    "hero": (three("home", "lock", "switches"), HERE),
    "more": (three("weather", "search", "controls"), HERE),
    "themes": (three("home-gruvbox-dark", "themes", "icons-water"), HERE),
    "five": (
        stage(
            [(f"home-{t}", 560, 220 + i * 290, 385) for i, t in enumerate(THEMES)],
            (1600, 720),
            [(t, 220 + i * 290, 52) for i, t in enumerate(THEMES.values())],
        ),
        HERE,
    ),
    "settings": (three("settings-battery", "settings", "settings-looks"), HERE),
    "keyboard": (three("keyboard-search", "keyboard-typed", "keyboard-bulgarian"), HERE),
    "browser": (three("tabs", "website", "youtube"), HERE, BROWSER / "docs"),
    "camera": (three("video", "photo", "pro"), HERE, CAMERA / "docs"),
    "gallery": (three("photos", "viewer", "albums"), HERE, GALLERY / "docs"),
    "apps": (three("photos", "website", "photo"), HERE),
}
for name, (im, *folders) in ALL.items():
    if sys.argv[2:] and name not in sys.argv[2:]:
        continue
    for folder in folders:
        if folder.is_dir():
            im.save(folder / f"{name}.png", optimize=True)
    if sys.argv[1:]:
        im.save(Path(sys.argv[1]) / f"{name}.webp", quality=88, method=6)
