# /// script
# dependencies = ["pillow"]
# ///
"""uv run tile.py out.png a b c   puts build/shots pictures side by side"""

import sys

from PIL import Image

a = [Image.open(f"build/shots/{n}.png").convert("RGB").resize((516, 1136), Image.LANCZOS) for n in sys.argv[2:]]
w, h = a[0].size
im = Image.new("RGB", ((w + 12) * len(a), h), "white")
for i, x in enumerate(a):
    im.paste(x, (i * (w + 12), 0))
im.save(sys.argv[1])
