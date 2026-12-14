# /// script
# dependencies = ["playwright", "fonttools", "brotli"]
# ///
"""Draws the icon tiles from the mock's own glyphs and cuts static Inter weights (Qt 5.6 has no variable fonts).

uv run assets.py fonts    only the fonts; the whole Inter lies in build/fonts-src/inter.zip (rsms.me/inter, 4.1)
"""

import io
import sys
import zipfile
from pathlib import Path

from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
from playwright.sync_api import sync_playwright

HERE, DESIGN = Path(__file__).parent, Path(__file__).parent.parent / "design"
SIZE = 186
KEPT = ("rot", "torch")  # the other line drawings come from Tabler, see iconset.py


def tiles(pw):
    b = pw.chromium.launch(channel="chrome")
    p = b.new_page(viewport={"width": 1280, "height": 930})
    p.goto((DESIGN / "index.html").as_uri())
    apps = p.evaluate("Object.entries(A).map(([k,v])=>[k,v[1],k=='calendar'?'':v[2]])")
    controls = p.evaluate("Object.entries(CC).map(([k,v])=>[k,v[1]]).concat(SL.map(v=>[v[0],v[2]]))")
    q = b.new_page(viewport={"width": SIZE, "height": SIZE})

    def draw(name, html):
        q.set_content(
            f"<style>*{{margin:0}}body{{background:transparent}}svg{{display:block;width:{SIZE}px}}</style>{html}"
        )
        q.screenshot(path=str(HERE / "home/icons" / f"{name}.png"), omit_background=True)

    attr = 'fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"'
    for k, colour, glyph in apps:
        draw(
            k,
            f'<svg viewBox="-7 -7 38 38" {attr}><rect x="-7" y="-7" width="38" height="38" rx="10.4" fill="{colour}" stroke="none"/><rect x="-6.75" y="-6.75" width="37.5" height="37.5" rx="10.15" stroke-opacity=".13" stroke-width=".5"/>{glyph}</svg>',
        )
    for k, glyph in controls:
        if k in KEPT:
            draw("cc-" + k, f'<svg viewBox="0 0 24 24" {attr}>{glyph}</svg>')
    b.close()


if sys.argv[1:] != ["fonts"]:
    with sync_playwright() as pw:
        tiles(pw)
src = zipfile.ZipFile(HERE / "build/fonts-src/inter.zip").read("InterVariable.ttf")
for name, w in (("Medium", 540), ("Semibold", 650)):
    f = TTFont(io.BytesIO(src))
    axes = {a.axisTag: a.defaultValue for a in f["fvar"].axes}
    axes["wght"] = w
    f = instantiateVariableFont(f, axes)
    f.flavor = None
    for r in f["name"].names:
        if r.nameID in (1, 4, 6, 16):
            r.string = ("HomeInter" + name) if r.nameID == 6 else "Home Inter " + name
        elif r.nameID in (2, 17):
            r.string = "Regular"
    f.save(HERE / f"home/fonts/{name}.ttf")
# the digits of the clocks and temperatures: Figtree (build/fonts-src/Figtree.ttf, github.com/google/fonts), all equally wide, as thick as Semibold
from fontTools import subset

f = instantiateVariableFont(TTFont(HERE / "build/fonts-src/Figtree.ttf"), {"wght": 650})
wide = next(x.Feature for x in f["GSUB"].table.FeatureList.FeatureRecord if x.FeatureTag == "tnum").LookupListIndex
swap = {
    a: b
    for i in wide
    for t in f["GSUB"].table.LookupList.Lookup[i].SubTable
    for a, b in getattr(t, "ExtSubTable", t).mapping.items()
}
for t in f["cmap"].tables:
    t.cmap = {c: swap.get(g, g) for c, g in t.cmap.items()}
s = subset.Subsetter(subset.Options(layout_features=["kern"], name_IDs=["*"], notdef_outline=True))
s.populate(text="0123456789:., APMapm°−")
s.subset(f)
for r in f["name"].names:
    if r.nameID in (1, 4, 6, 16):
        r.string = "FigtreeClock" if r.nameID == 6 else "Figtree Clock"
    elif r.nameID in (2, 17):
        r.string = "Regular"
f["OS/2"].usWeightClass = 400
f.save(HERE / "home/fonts/Clock.ttf")
