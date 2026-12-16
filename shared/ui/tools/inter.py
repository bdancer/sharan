# /// script
# dependencies = ["fonttools"]
# ///
"""Cuts Inter (OFL) down to the letters of Latin, Greek and Cyrillic: the other scripts come from the phone's own fonts.

uv run ui/tools/inter.py <Inter-4.1.zip from github.com/rsms/inter/releases>      writes ui/assets/Medium.ttf and Semibold.ttf

The weights are those of the home screen (phone/assets.py), so the same letters look the same everywhere.
"""

import io
import sys
import zipfile
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

RANGES = [
    (0x0000, 0x007E),  # Basic Latin
    (0x00A0, 0x024F),  # Latin-1, Latin Extended A and B: Čeština, Latviešu, Lietuvių, Română, Türkçe
    (0x02B0, 0x036F),  # modifier letters and combining marks
    (0x0370, 0x03FF),  # Greek
    (0x0400, 0x052F),  # Cyrillic and its supplement: Български, Українська, Кыргызча, Монгол
    (0x1E00, 0x1EFF),  # Latin Extended Additional: Tiếng Việt
    (0x2000, 0x206F),  # punctuation
    (0x20A0, 0x20CF),  # currencies
    (0x2100, 0x214F),  # letter-like symbols
    (0x2190, 0x21FF),  # arrows
    (0x2200, 0x22FF),  # mathematical operators
    (0xFEFF, 0xFEFF),
]
FEATURES = ["calt", "ccmp", "dnom", "frac", "locl", "numr", "pnum", "tnum", "kern", "mark", "mkmk"]

ui = Path(__file__).parent.parent
source = zipfile.ZipFile(sys.argv[1]).read("InterVariable.ttf")
for name, weight in (("Medium", 540), ("Semibold", 650)):
    font = TTFont(io.BytesIO(source))
    axes = {a.axisTag: a.defaultValue for a in font["fvar"].axes}
    axes["wght"] = weight
    font = instantiateVariableFont(font, axes)
    for r in font["name"].names:
        if r.nameID in (1, 4, 6, 16):
            r.string = ("HomeInter" + name) if r.nameID == 6 else "Home Inter " + name
        elif r.nameID in (2, 17):
            r.string = "Regular"
    cut = subset.Subsetter(subset.Options(layout_features=FEATURES, name_IDs=["*"], notdef_outline=True))
    cut.populate(unicodes=[c for a, b in RANGES for c in range(a, b + 1)])
    cut.subset(font)
    font.flavor = None
    font.save(ui / "assets" / f"{name}.ttf")
    print(name, len(font.getBestCmap()), "letters,", (ui / "assets" / f"{name}.ttf").stat().st_size // 1024, "KB")
