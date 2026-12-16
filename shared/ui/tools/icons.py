# /// script
# dependencies = ["fonttools"]
# ///
"""Cuts the icons we use out of Tabler's icon fonts (MIT) and names them for Rust.

uv run ui/tools/icons.py <unpacked @tabler/icons-webfont package>      writes ui/assets/icons*.ttf and ui/src/icon.rs
"""

import sys
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont

OUTLINE = [
    "adjustments",
    "alert-triangle",
    "arrows-maximize",
    "aspect-ratio",
    "bolt",
    "bolt-off",
    "camera-off",
    "check",
    "chevron-left",
    "folder-plus",
    "grid-3x3",
    "heart",
    "info-circle",
    "library-photo",
    "map-pin",
    "photo",
    "photo-off",
    "plus",
    "qrcode",
    "refresh",
    "settings",
    "share-2",
    "stopwatch",
    "trash",
    "volume",
    "volume-off",
    "wifi",
    "x",
    "access-point",
    "accessible",
    "alarm-average",
    "apps",
    "arrow-up-right",
    "battery-2",
    "bell",
    "bluetooth",
    "chevron-right",
    "clock",
    "cloud-rain",
    "copy",
    "database",
    "device-mobile",
    "device-sim",
    "download",
    "eye",
    "eye-off",
    "file-certificate",
    "fingerprint",
    "hand-finger",
    "headphones",
    "id-badge-2",
    "key",
    "keyboard",
    "language",
    "lock",
    "map-pin-2",
    "moon",
    "nfc",
    "palette",
    "phone",
    "plane",
    "power",
    "restore",
    "rotate-clockwise",
    "search",
    "server-2",
    "shield-lock",
    "terminal-2",
    "usb",
    "user-circle",
    "users",
    "device-mobile-vibration",
    "wifi-1",
    "wifi-2",
    "world",
    "file-text",
    "mail",
    "message",
    "messages",
    "music",
    "phone-off",
    "video",
    "tool",
    "crop",
    "filters",
    "arrow-back-up",
    "arrow-forward-up",
    "wand",
    "brightness-half",
    "contrast",
    "sun-high",
    "shadow",
    "droplet",
    "temperature",
    "color-filter",
    "vignette",
    "flip-horizontal",
]
FILLED = ["battery-3", "heart", "player-pause", "player-play", "sun"]
ui, fonts = Path(__file__).parent.parent, Path(sys.argv[1]) / "dist/fonts"

rows = []
for names, source, out, suffix in (
    (OUTLINE, "tabler-icons.ttf", "icons.ttf", ""),
    (FILLED, "tabler-icons-filled.ttf", "icons-filled.ttf", "_FILLED"),
):
    font = TTFont(fonts / source)
    glyphs = {}
    for code, glyph in font.getBestCmap().items():
        glyphs.setdefault(glyph, code)
    codes = [glyphs[name] for name in names]
    cut = subset.Subsetter(subset.Options(hinting=False, layout_features=[], name_IDs=[0, 1, 13, 14]))
    cut.populate(unicodes=codes)
    cut.subset(font)
    for name, (width, _) in font[
        "hmtx"
    ].metrics.items():  # the source says 0 for every left edge, which moves the drawing
        glyph = font["glyf"][name]
        glyph.recalcBounds(font["glyf"])  # they are wrong in the source as well
        font["hmtx"][name] = (width, glyph.xMin if glyph.numberOfContours else 0)
    font.save(ui / "assets" / out)
    filled = "true" if suffix else "false"
    rows += [
        f"pub const {name.upper().replace('-', '_')}{suffix}: Icon = Icon('\\u{{{code:x}}}', {filled});"
        for name, code in zip(names, codes)
    ]
(ui / "src/icon.rs").write_text(
    """//! Tabler icons (MIT), written by tools/icons.py.

/// The letter in the icon font, and whether it is in the filled one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Icon(pub char, pub bool);
"""
    + "\n".join(rows)
    + "\n",
    encoding="utf-8",
    newline="\n",
)
