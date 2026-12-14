"""Puts the Tabler drawings into page.html and writes index.html: uv run --no-project python make.py <Tabler's icons>"""

import re
import sys
from pathlib import Path

HERE, T = Path(__file__).parent, Path(sys.argv[1])


def icon(m):
    s = (T / f"{m[1]}.svg").read_text(encoding="utf-8")
    return (
        '<svg class="i" aria-hidden="true" '
        + re.sub(r'\s(class|width|height)="[^"]*"', "", s[s.index("<svg") + 4 :]).strip()
    )


(HERE / "index.html").write_text(
    re.sub(r"\{\{([\w/-]+)\}\}", icon, (HERE / "page.html").read_text(encoding="utf-8")), encoding="utf-8", newline="\n"
)
