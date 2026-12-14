# /// script
# dependencies = ["pillow", "numpy"]
# ///
"""uv run compare.py <folder> [name ...]     the pictures of "uv run check.py today" beside those of the same names in this folder: how much of
the screen is different, and where. The notch and the round corners of the glass don't count. Differences go to build/pictures/today/diff."""

import sys
from pathlib import Path

import numpy as np
from PIL import Image

OURS = Path(__file__).resolve().parent / "build/pictures/today"
CELL = 43  # 24 x 53 cells


def main():
    theirs = Path(sys.argv[1])
    (OURS / "diff").mkdir(exist_ok=True)
    for file in sorted(OURS.glob("*.png")):
        if sys.argv[2:] and file.stem not in sys.argv[2:] or not (theirs / file.name).exists():
            continue
        a, b = (np.asarray(Image.open(f).convert("RGB"), np.int16) for f in (theirs / file.name, file))
        d = np.abs(a - b).max(2)
        d[:70, 264:768] = 0  # the notch with its shoulders
        for y, x in (
            (slice(0, 40), slice(0, 40)),
            (slice(0, 40), slice(-40, None)),
            (slice(-40, None), slice(0, 40)),
            (slice(-40, None), slice(-40, None)),
        ):
            d[y, x] = 0
        Image.fromarray(np.clip(d * 4, 0, 255).astype(np.uint8)).save(OURS / "diff" / file.name)
        cells = {}
        for y in range(0, d.shape[0], CELL):
            for x in range(0, d.shape[1], CELL):
                cells[x, y] = float((d[y : y + CELL, x : x + CELL] > 12).mean())
        worst = sorted((c for c in cells.items() if c[1] > 0.02), key=lambda c: -c[1])
        print(
            f"{file.stem}: mean {d.mean():.2f}, {100 * (d > 12).mean():.2f} % of the pixels, {len(worst)} places; worst "
            + " ".join(f"{x},{y}:{100 * v:.0f}%" for (x, y), v in worst[:8])
        )


if __name__ == "__main__":
    main()
