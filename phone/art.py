# /// script
# dependencies = ["pillow", "resvg-py"]
# ///
"""The icon sets as pictures: the plain one from home/icons, the drawn ones from design/apps.   uv run art.py   -> build/art/<set>/<icon>.png"""

import io
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).parent
OUT, DRAWINGS = HERE / "build/art", HERE.parent / "design/apps"
SIZE = 186  # the largest on the home screen is 62 units


def names(what):
    """A list of home/icons.js"""
    js = (HERE / "home/icons.js").read_text(encoding="utf-8").replace(".pragma library", "")
    return json.loads(
        subprocess.run(
            ["node", "-e", f"{js};console.log(JSON.stringify({what}))"], capture_output=True, text=True, check=True
        ).stdout
    )


def build():
    """Draws them again only when a drawing, the list or this file has changed."""
    sources = [
        Path(__file__),
        HERE / "home/icons.js",
        DRAWINGS / "make.py",
        DRAWINGS / "more.py",
        *(HERE / "home/icons").glob("[!i]*.png"),
    ]
    done = OUT / "done"
    if done.exists() and done.stat().st_mtime > max(f.stat().st_mtime for f in sources):
        return OUT
    import resvg_py
    from PIL import Image

    sys.path.insert(0, str(DRAWINGS))
    import make
    import more

    for n, _, group in more.GROUPS:
        make.A.update({f"{n}-{k}": v for k, v in group.items()})
    (OUT / "classic").mkdir(parents=True, exist_ok=True)
    for a in names("CLASSIC"):
        shutil.copy(HERE / f"home/icons/{a}.png", OUT / "classic")
    fonts = [str(HERE / "home/fonts/Semibold.ttf")]
    for look in make.LOOKS:
        (OUT / look).mkdir(exist_ok=True)
        for a in names("all()"):
            svg = make.svg(a, look).replace("Inter,Home Inter Semibold,", "Home Inter Semibold,")
            if a == "calendar":
                svg = re.sub(r"<text.*?</text>", "", svg)  # the phone writes today's number
            png = bytes(resvg_py.svg_to_bytes(svg_string=svg, width=4 * SIZE, height=4 * SIZE, font_files=fonts))
            Image.open(io.BytesIO(png)).convert("RGBA").resize((SIZE, SIZE), Image.LANCZOS).save(
                OUT / look / f"{a}.png", optimize=True
            )
    done.write_text("")
    return OUT


if __name__ == "__main__":
    for d in sorted(build().glob("*/")):
        print(d.name, len(list(d.glob("*.png"))), sum(f.stat().st_size for f in d.glob("*.png")) // 1024, "KB")
