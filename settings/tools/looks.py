# /// script
# dependencies = ["pillow"]
# ///
"""Small pictures of Sharan's own wallpapers and icon styles for the page Theme and Wallpaper, into src/looks/: uv run tools/looks.py

<theme>.jpg has the four wallpapers of a theme beside each other, icons.png the four styles. The sources are in this repository:
design/wallpapers, and phone/build/art, which phone/art.py draws."""

from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
SHARAN, OUT = ROOT.parent, ROOT / "src/looks"
PAPERS, SETS = ("dunes", "mist", "horizon", "silk"), ("classic", "night", "color", "water")
W, H = 170, 230  # 63.75 x 86 units, see looks.rs
IW, IH, ICON = 218, 128, 85  # 81.75 x 48 units
folder = SHARAN / "design/wallpapers"
for theme in sorted(f.stem.removeprefix("dunes-") for f in folder.glob("dunes-*.jpg")):
    sheet = Image.new("RGB", (4 * W, H))
    for n, paper in enumerate(PAPERS):
        p = Image.open(folder / f"{paper}-{theme}.jpg")
        tall = p.width * H // W  # the middle of it
        top = (p.height - tall) // 2
        sheet.paste(p.crop((0, top, p.width, top + tall)).resize((W, H), Image.LANCZOS), (n * W, 0))
    sheet.save(OUT / f"{theme}.jpg", quality=80, optimize=True)
sheet = Image.new("RGBA", (4 * IW, IH))
for n, style in enumerate(SETS):
    for i, app in enumerate(("phone", "gallery")):
        p = (
            Image.open(SHARAN / f"phone/build/art/{style}/{app}.png")
            .convert("RGBA")
            .resize((ICON, ICON), Image.LANCZOS)
        )
        sheet.paste(p, (n * IW + (IW - 2 * ICON - 10) // 2 + i * (ICON + 10), (IH - ICON) // 2))
sheet.save(OUT / "icons.png", optimize=True)
print(sum(f.stat().st_size for f in OUT.iterdir()) // 1024, "KB in", OUT)
