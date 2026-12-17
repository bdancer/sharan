# /// script
# dependencies = ["resvg-py", "pillow"]
# ///
"""The line icons of our own screens, drawn from the Tabler set (MIT, the license lies beside them in tabler/).

uv run iconset.py                        draws build/icons: cc-* for the buttons, icon-* for the status bar and volume, sky-* for the weather
uv run iconset.py <Tabler's icons>       first copies the drawings in use to tabler/
Only our screens use them, out of our own folder: the system's icons stay untouched, so undo has nothing to put back.
"""

import io
import re
import shutil
import sys
from math import cos, pi, sin
from pathlib import Path

import resvg_py
from PIL import Image, ImageChops, ImageFilter

HERE = Path(__file__).parent
SVG, OUT = HERE / "tabler", HERE / "build/icons"
# The system calls one icon by the name of the phone's maker. Programs ask for it under that name; our drawing, a phone, has
# its own: RENAMED in signs.js
RENAMED = {"jolla": "this-phone"}
# name: drawing, "+" is the filled one
BUTTONS = dict(
    p.split()
    for p in """
flight plane|mobile arrows-down-up|wlan wifi|bt bluetooth|silent bell-off|dnd moon|bri brightness-up|vol volume|loc map-pin|hot broadcast|vpn shield-lock
save leaf|shot screenshot|set settings|amb photo|lock lock|camera camera|previous +player-skip-back|next +player-skip-forward|play +player-play|pause +player-pause
""".strip()
    .replace("\n", "|")
    .split("|")
)
STATUS = dict(
    p.split()
    for p in """
alarm +alarm|bluetooth bluetooth|bluetooth-connected bluetooth-connected|wlan-available wifi|wlan-no-signal wifi-off|data-traffic arrows-down-up|data-upload arrow-up|data-download arrow-down
data-no-traffic arrows-down-up|data-share broadcast|do-not-disturb +moon|airplane-mode +plane|gps +map-pin|silent bell-off|vpn +shield-lock|vpn-failure shield-x
charge +bolt|charge-cable +bolt|battery-warning battery-1|powersave +leaf|battery battery-3|no-cellular antenna-bars-off|no-sim device-sim|sim-locked +lock
""".strip()
    .replace("\n", "|")
    .split("|")
)
SYSTEM = {
    "volume": "volume",
    "volume-mute": "volume-off",
    "ringtone": "bell",
    "ringtone-mute": "bell-off",
    "warning": "+alert-triangle",
    "resources": "cpu",
}
# the white signs on coloured tiles: the list in Settings, what the phone itself reports, the empty picture
TILES = dict(
    p.split()
    for p in """
about info-circle|airplane-mode plane|alarm alarm|ambience palette|backup cloud-up|battery battery-3|battery-saver leaf|bluetooth bluetooth|bluetooth-device bluetooth-connected|browser world|browser-camera screenshot
camera camera|clock clock|cloud-download cloud-down|developer-mode terminal-2|device-lock lock|display brightness-up|do-not-disturb moon|events bell|font-size text-size|gesture hand-finger|global-proxy server-2
health heartbeat|image photo|incognito spy|jolla device-mobile|keyboard keyboard|levels layout-grid|link link|location map-pin|message message-circle|nfc nfc|people address-book|phone phone|pin password|question help
region language|reset restore|sailfish sailboat|screenlock device-mobile-off|sd-card device-sd-card|search search|setting settings|silent bell-off|sim-2 device-sim|sounds volume|speaker volume|speaker-mute volume-off
storage database|top-menu layout-navbar|transfer arrows-left-right|usb usb|users users|vpn shield-lock|warning alert-triangle|wlan wifi|wlan-hotspot broadcast|data-traffic arrows-down-up
video video|music music|document file-text|downloads download|file-folder folder|mic microphone|android brand-android|qr qrcode|gps current-location|wizard wand|device-upload upload|other dots|add plus
call phone|cancel x|accept check|backspace-keypad backspace|reload refresh|refresh refresh|clear x|dismiss x|acknowledge check|dialpad dialpad|mic-mute microphone-off|redirect arrow-forward-up
backspace backspace|asterisk asterisk|contact user|person user|user user|telephony-contact-avatar user|right chevron-right|down chevron-down|send send|attach paperclip|reboot rotate-clockwise
mobile-network antenna-bars-5|like thumb-up|delete trash|file-other file|clipboard clipboard|charging bolt|computer device-desktop|diagnostic stethoscope|pause +player-pause|call-recording-on +player-record|call-recording-off player-record
device-portrait device-mobile|device-landscape device-mobile-rotated|presence user-check|change-type chevron-down|input-remove x|data-sim-1 device-sim-1|data-sim-2 device-sim-2|wlan-no-signal wifi-off
arrow-left-green chevron-left|arrow-right-green chevron-right|arrow-up-red chevron-up
mail mail|note note|notes notes|sync refresh|crash-reporter bug|edit pencil|headset headphones|accessory-speaker device-speaker|car car|mouse mouse|game-controller device-gamepad-2
toy lego|watch device-watch|tablet device-tablet|imaging printer|share share-2|share-bluetooth bluetooth|share-mms message-circle|share-nfc nfc|share-qr qrcode|service-generic-email mail|date calendar
answer phone|back arrow-left|close x|page-up corner-left-up|select-all select-all|device device-mobile|device-download download|file-apk package|file-rpm package|file-archive-folder archive|file-compressed file-zip
file-audio music|file-video video|file-image photo|file-vcard id|file-document file-text|file-formatted file-text|file-note note|file-pdf file-type-pdf|file-presentation presentation|file-spreadsheet table|month-view calendar-week
week-view calendar-month|day-view calendar-event|calendar-cancelled calendar-x|favorite star|favorite-selected +star|remove circle-minus|website world|company building|message-reply arrow-back-up|message-reply-all arrow-back-up-double|message-forward arrow-forward-up
mail-open mail-opened|activity-messaging message-circle|voicemail record-mail|time clock|media-songs music|media-albums vinyl|media-artists microphone-2|media-playlists playlist|media-rewind +player-track-prev|media-forward +player-track-next|play +player-play
previous +player-skip-back|next +player-skip-forward|stop +player-stop|shuffle arrows-shuffle|repeat repeat|repeat-single repeat-once|annotation message-2|annotation-selected +message-2|edit-selected +pencil|left chevron-left|back-tab corner-up-left
forward arrow-right|menu menu-2|home home|history history|keys key|night moon|add-to-grid layout-grid-add|tabs square|tab-new square-plus|tab-close square-x|tab-return arrow-left
incognito-new spy|incognito-selected +square|search-on-page file-search|file-download-as-pdf file-type-pdf|browser-permissions shield-check|browser-location map-pin|browser-popup app-window|browser-cookies cookie|browser-microphone microphone
rotate-right rotate-clockwise|rotate-left rotate|light-contrast contrast|crop crop|10s-back rewind-backward-10|10s-forward rewind-forward-10
""".strip()
    .replace("\n", "|")
    .split("|")
)
# the same in the system's other sizes: beside a line of text, large in a system dialog, in a text field
SMALL = dict(
    p.split()
    for p in """
warning alert-triangle|secure lock|missed-call phone-x|incoming-call phone-incoming|outgoing-call phone-outgoing|edit pencil|cloud-download cloud-down|alarm alarm|time clock|duration hourglass|blocked ban
sim1 device-sim-1|sim2 device-sim-2|down chevron-down|checkmark check|installed check|update refresh|chat message-circle|group-chat messages|favorite +star|like thumb-up|setting settings|developer terminal-2|arrow chevron-down|unfocused-down chevron-down|disabled-phone phone-off
certificates certificate|cloud-upload cloud-up|sync refresh|accept check|decline x|maybe help|activity-missed-call phone-x|activity-incoming-call phone-incoming|activity-outgoing-call phone-outgoing|sim-1 device-sim-1|sim-2 device-sim-2
attach paperclip|date calendar|calendar-cancelled calendar-x|message-reply arrow-back-up|message-forward arrow-forward-up|message-reply-forward arrows-left-right|high-importance alert-circle|low-importance arrow-down|new sparkles|android brand-android|sailfish sailboat
outline-secure lock|filled-warning +alert-triangle|clear-opaque-cross x
""".strip()
    .replace("\n", "|")
    .split("|")
)
LARGE = dict(
    p.split()
    for p in [
        "dismiss x",
        "acknowledge check",
        "snooze zzz",
        "dialer dialpad",
        "message message-circle",
        "image photo",
        "storage database",
        "usb usb",
        "reboot rotate-clockwise",
        "mobile-network antenna-bars-5",
        "diagnostic stethoscope",
        "computer device-desktop",
        "clock clock",
        "charging bolt",
        "developer-mode terminal-2",
        "battery battery-3",
        "attention alert-triangle",
        "alarm alarm",
        "timer hourglass",
        "date calendar",
        "answer phone",
        "nfc nfc",
        "mastodon brand-mastodon",
        "add plus",
        "play +player-play",
        "pause +player-pause",
        "clear x",
        "calendar-cancelled calendar-x",
    ]
)
FIELD = dict(
    p.split()
    for p in [
        "show-password eye",
        "hide-password eye-off",
        "cancel x",
        "delete trash",
        "error alert-circle",
        "clear x",
        "remove circle-minus",
        "cloud-download cloud-down",
    ]
)
KEPT = {"rot", "torch"}  # Tabler has no flashlight and no locked rotation: ours, drawn in the same way (assets.py)
# strength: all of the sign faint, the part that counts on top
WIFI = [
    "M12 18l.01 0",
    "M9.172 15.172a4 4 0 0 1 5.656 0",
    "M6.343 12.343a8 8 0 0 1 11.314 0",
    "M3.515 9.515c4.686 -4.687 12.284 -4.687 17 0",
]
BARS = [f"M{3 + i * 4.5:g} 19v-{3 + i * 3}" for i in range(5)]
# above the short bars: which SIM card it is, or R abroad
MARKS = {
    "sim1": "M2.4 4.4l2.4 -1.8v8",
    "sim2": "M2 5a2.2 2.2 0 1 1 3.9 1.4l-3.9 4.2h4.4",
    "roaming": "M2.2 10.6v-8h2.2a2.2 2.2 0 0 1 0 4.5h-2.2m2.3 0l2 3.5",
}


# the battery's outline (Tabler's), and how full it is inside in tenths
BATTERY = "M6 7h11a2 2 0 0 1 2 2v.5a.5 .5 0 0 0 .5 .5a.5 .5 0 0 1 .5 .5v3a.5 .5 0 0 1 -.5 .5a.5 .5 0 0 0 -.5 .5v.5a2 2 0 0 1 -2 2h-11a2 2 0 0 1 -2 -2v-6a2 2 0 0 1 2 -2"

BOLT = "M12.6 7.6l-4 5.2h2.6l-.9 3.6l4.1 -5.2h-2.6z"


def battery(n):
    full = f'<rect x="6.5" y="9.5" width="{10 * n / 10:g}" height="5" rx="1" fill="white" stroke="none"/>' if n else ""
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="white" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="{BATTERY}"/>{full}</svg>'


def strength(parts, n, width, mark=""):
    body = "".join(f'<path d="{d}" opacity="{1 if i < n else 0.35}"/>' for i, d in enumerate(parts))
    body += f'<path d="{mark}" stroke-width="1.9"/>' if mark else ""
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="white" stroke-width="{width}" stroke-linecap="round" stroke-linejoin="round">{body}</svg>'


def file(d):
    return Path(f"filled/{d[1:]}.svg" if d[0] == "+" else f"outline/{d}.svg")


WIDE = {
    "battery": (1.43, 84),
    "battery-warning": (1.43, 84),
    "wlan": (1.26, 78),
}  # flat signs: larger, so they look as high as the clock's digits


def draw(name, svg, size, scale, wide=0):
    """White on clear; smaller when the drawing would touch the edge."""
    wide = wide or size
    if wide > size:  # lines as thick as the others'
        svg = re.sub(r'stroke-width="([\d.]+)"', lambda m: f'stroke-width="{float(m[1]) * 1.18 / scale:.3g}"', svg)
    svg = re.sub(r'\s(?:width|height)="24"', "", svg).replace("currentColor", "white")
    while True:
        side = 24 / scale
        at, left = (24 - side) / 2, (24 - side * wide / size) / 2
        png = resvg_py.svg_to_bytes(
            svg_string=svg.replace('viewBox="0 0 24 24"', f'viewBox="{left:g} {at:g} {side * wide / size:g} {side:g}"'),
            width=wide * 4,
            height=size * 4,
        )
        im = Image.open(io.BytesIO(bytes(png))).convert("RGBA")
        box = im.getchannel("A").getbbox()
        assert box, name
        if min(box[0], box[1], im.width - box[2], im.height - box[3]) >= 2:
            break
        scale -= 0.02
    im.resize((wide, size), Image.LANCZOS).save(OUT / f"{name}.png", optimize=True)


def sky(kind, light):
    """The pictures of the weather, our own: 32 x 32. "light" is the darker set for a light page; on the wallpaper it is always the other one."""
    pale, grey, moon, flake, rain, sun = (
        (("#9AA6B4", "#6E7A88"), ("#7C8794", "#56606B"), "#D9A21B", "#5E6A78", "#1F7AE0", "#F09A00")
        if light
        else (("#fff", "#C9D1DB"), ("#C3CAD3", "#8B95A1"), "#FFE8A3", "#fff", "#4FA3FF", "#FFC53D")
    )

    def cloud(fill, x, y, w):
        s = w / 24
        puffs = "".join(
            f'<circle cx="{x + a * s}" cy="{y + b * s}" r="{r * s}"/>'
            for a, b, r in ((7, 9, 5), (13, 6, 6.5), (19, 10, 4.5), (4.5, 11.8, 2.7))
        )
        return (
            f'<g fill="url(#{fill})">{puffs}<path d="M{x + 2 * s} {y + 9 * s}h{21.5 * s}v{5.5 * s}h{-21.5 * s}z"/></g>'
        )

    def shine(x, y, r):
        rays = "".join(
            f"M{x + cos(a) * r * 1.5} {y + sin(a) * r * 1.5}L{x + cos(a) * r * 2} {y + sin(a) * r * 2}"
            for a in (i * pi / 4 for i in range(8))
        )
        return f'<circle cx="{x}" cy="{y}" r="{r}" fill="{sun}"/><path d="{rays}" stroke="{sun}" stroke-width="{r * 0.42}" stroke-linecap="round"/>'

    def phase(x, y, r):
        """The moon as it is tonight, "-0" new to "-15", "-8" full: the lit part, and the rest of it faintly."""
        p = int(kind.split("-")[1]) / 16
        k = cos(2 * pi * p)  # 1 new, -1 full
        right = p < 0.5  # it grows on the right
        lit = f"M{x} {y - r}A{r} {r} 0 0 {int(right)} {x} {y + r}A{abs(k) * r} {r} 0 0 {int((k > 0) != right)} {x} {y - r}z"
        return f'<circle cx="{x}" cy="{y}" r="{r}" fill="{moon}" opacity=".22"/><path d="{lit}" fill="{moon}"/>'

    def drops(n):
        return f'<path d="{"".join(f"M{6 + i * 6.5} 22.5l-2.5 7" for i in range(n))}" stroke="{rain}" stroke-width="2.6" stroke-linecap="round"/>'

    def flakes():
        d = "".join(
            f"M{x - cos(a) * 2.6} {y - sin(a) * 2.6}L{x + cos(a) * 2.6} {y + sin(a) * 2.6}"
            for x, y in ((7, 25), (14, 27.5), (21, 25))
            for a in (0, pi / 3, 2 * pi / 3)
        )
        return f'<path d="{d}" stroke="{flake}" stroke-width="1.5" stroke-linecap="round"/>'

    body = {
        "clear": lambda: shine(16, 16, 7),
        "night": lambda: phase(16, 16, 11),
        "partly": lambda: shine(12, 11, 5.5) + cloud("c", 6, 10, 25),
        "partlynight": lambda: phase(12, 10, 7.5) + cloud("c", 6, 10, 25),
        "cloudy": lambda: cloud("d", 1, 5, 21) + cloud("c", 5, 10, 26),
        "fog": lambda: (
            cloud("d", 4, 1, 25)
            + f'<path d="M5 22h22M8 27h16" stroke="{grey[0]}" stroke-width="2.4" stroke-linecap="round"/>'
        ),
        "drizzle": lambda: cloud("d", 4, 2, 24) + drops(2),
        "rain": lambda: cloud("c", 4, 2, 24) + drops(3),
        "snow": lambda: cloud("c", 4, 0, 23) + flakes(),
        "storm": lambda: cloud("d", 4, 2, 24) + '<path fill="#FFD23F" d="M12.5 15 5.5 25h5L7.5 32 17 21h-5l3.5-6z"/>',
    }[kind.split("-")[0]]()
    shades = "".join(
        f'<linearGradient id="{n}" gradientUnits="userSpaceOnUse" x1="0" x2="0" y1="4" y2="26"><stop stop-color="{a}"/><stop offset="1" stop-color="{b}"/></linearGradient>'
        for n, (a, b) in (("c", pale), ("d", grey))
    )
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="-1.2 -1.2 34.4 34.4"><defs>{shades}</defs>{body}</svg>'


SKY = ["clear", "partly", "cloudy", "fog", "drizzle", "rain", "snow", "storm"] + [
    f"{n}-{i}" for n in ("night", "partlynight") for i in range(16)
]


def main(tabler=None):
    used = {
        file(d)
        for d in [
            *BUTTONS.values(),
            *STATUS.values(),
            *SYSTEM.values(),
            *TILES.values(),
            *SMALL.values(),
            *LARGE.values(),
            *FIELD.values(),
        ]
    }
    if tabler:
        gone = sorted(str(f) for f in used if not (Path(tabler) / f).exists())
        assert not gone, f"not in Tabler: {gone}"
        for f in used:
            (SVG / f).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(Path(tabler) / f, SVG / f)
        shutil.copy(Path(tabler).parent / "LICENSE", SVG)
    OUT.mkdir(parents=True, exist_ok=True)
    read = lambda d: (SVG / file(d)).read_text(encoding="utf-8")
    for n, d in BUTTONS.items():
        draw("cc-" + n, read(d), 186, 1)
    for n, d in STATUS.items():
        draw("icon-status-" + n, read(d), 72, *WIDE.get("wlan" if n == "wlan-available" else n, (1.18,)))
    for i in range(11):
        draw(f"icon-status-battery-{i}", battery(i), 72, *WIDE["battery"])
    # What is left, alone, to be laid in red (low) or green (charging) over the empty battery, and the bolt of the charging one
    # on top: from the same pictures, so they fit
    empty = Image.open(OUT / "icon-status-battery-0.png").getchannel("A")
    draw(
        "icon-status-battery-bolt",
        battery(0).replace("</svg>", f'<path d="{BOLT}" fill="white" stroke="none"/></svg>'),
        72,
        *WIDE["battery"],
    )
    bolt = ImageChops.subtract(Image.open(OUT / "icon-status-battery-bolt.png").getchannel("A"), empty)
    gap = bolt.filter(ImageFilter.MaxFilter(5))  # the fill keeps clear of the bolt
    for name, alone in [
        (f"fill-{i}", ImageChops.subtract(Image.open(OUT / f"icon-status-battery-{i}.png").getchannel("A"), empty))
        for i in range(1, 11)
    ] + [("bolt", bolt)]:
        part = Image.new("RGBA", alone.size, "white")
        part.putalpha(alone)
        part.save(OUT / f"icon-status-battery-{name}.png", optimize=True)
        if name != "bolt":
            part.putalpha(ImageChops.subtract(alone, gap))
            part.save(OUT / f"icon-status-battery-charge-{name}.png", optimize=True)
    for n, d in SYSTEM.items():
        draw("icon-system-" + n, read(d), 72, 1.18)
    for i in range(5):
        draw(f"icon-status-wlan-{i}", strength(WIFI, i, 2.4), 72, *WIDE["wlan"])
        draw(f"icon-status-wlan-connecting-{i}", strength(WIFI, i, 2.4), 72, *WIDE["wlan"])
        draw(f"icon-m-wlan-{i}", strength(WIFI, i, 2), 96, 1)
    for i in range(6):
        draw(f"icon-status-cellular-{i}", strength(BARS, i, 3.2), 72, 1.18)
        for m, d in MARKS.items():
            draw(f"icon-status-cellular-{m}-{i}", strength(BARS, i, 3.2, d), 72, 1.18)
    for n, d in TILES.items():
        draw("icon-m-" + RENAMED.get(n, n), read(d), 96, 1)
    for kind, size, names in (("s", 48, SMALL), ("l", 144, LARGE), ("splus", 72, FIELD)):
        for n, d in names.items():
            draw(f"icon-{kind}-{n}", read(d), size, 1)
    for n in SKY:
        for light in ("", "-light"):
            png = resvg_py.svg_to_bytes(svg_string=sky(n, light), width=640, height=640)
            Image.open(io.BytesIO(bytes(png))).convert("RGBA").resize((160, 160), Image.LANCZOS).save(
                OUT / f"sky-{n}{light}.png", optimize=True
            )
    for n, d in {"flashlight": "torch", "orientation-lock": "rot"}.items():
        Image.open(HERE / f"home/icons/cc-{d}.png").resize((96, 96), Image.LANCZOS).save(
            OUT / f"icon-m-{n}.png", optimize=True
        )
    have = {p.stem[3:] for p in (HERE / "home/icons").glob("cc-*.png")}
    assert have == set(BUTTONS) | KEPT, have ^ set(BUTTONS) ^ KEPT  # a button without a drawing, or the other way round
    print("ok,", len(list(OUT.glob("*.png"))), "icons")


if __name__ == "__main__":
    main(*sys.argv[1:])
