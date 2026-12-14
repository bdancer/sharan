"""Icons for every app in the style of Sharan's carp. uv run --no-project make.py writes <look>/<app>.svg and index.html."""

import re
import shutil
from pathlib import Path

HERE = Path(__file__).parent
mix = lambda a, b, t: (
    "#" + "".join(f"{round(int(a[i : i + 2], 16) * (1 - t) + int(b[i : i + 2], 16) * t):02X}" for i in (1, 3, 5))
)
RED, ORANGE, YELLOW, GREEN, TEAL, BLUE, PURPLE, PINK, GREY = (
    "#F77B93",
    "#FF9E64",
    "#E0AF68",
    "#9ECE6A",
    "#73DACA",
    "#7AA2F7",
    "#BB9AF7",
    "#F58FC4",
    "#A7AED2",
)


def look(kind, hue):
    "The colors of one icon. l, s: the pale body and its shadow; a, b, c: the scales; e: edges; k: ink; t, u: the tile from top to bottom."
    if kind == "night":
        hue = BLUE
    p = {
        "l": "#C0CAF5",
        "s": "#97A5DC",
        "a": hue,
        "b": mix(hue, "#2B3A6B", 0.22),
        "c": mix(hue, "#ffffff", 0.18),
        "e": mix(hue, "#1B2450", 0.72),
        "k": "#1B2036",
        "w": "#ffffff",
        "t": "#4A5490",
        "u": "#232842",
        "g": "#2C3354",
    }
    if kind == "water":
        p.update(
            l="#E9EDFF",
            s="#B9C3EA",
            t=mix(hue, "#2B3568", 0.38),
            u=mix(hue, "#1A2046", 0.74),
            g=mix(hue, "#151A38", 0.8),
            a=mix(hue, "#ffffff", 0.12),
            c=mix(hue, "#ffffff", 0.34),
            b=mix(hue, "#2B3A6B", 0.12),
        )
    return p


def scales(shape, x0, y0, x1, y1, r=44):
    "The carp's scales, in rows over each other, cut out by a shape."
    out, i, x = "", 0, x1
    while x > x0 - r:
        y, j = y0 + (i % 2) * r * 0.92, 0
        while y < y1 + r:
            out += f'<circle cx="{x:.0f}" cy="{y:.0f}" r="{r}" fill="{["{a}", "{b}", "{c}"][(i + 2 * j) % 3]}" stroke="{{e}}" stroke-width="5"/>'
            y += r * 1.84
            j += 1
        x -= r * 1.5
        i += 1
    return f'<clipPath id="c">{shape}</clipPath><g clip-path="url(#c)">{out}</g>'


def line(d, color, width):
    return f'<path d="{d}" fill="none" stroke="{color}" stroke-width="{width}" stroke-linecap="round" stroke-linejoin="round"/>'


def eye(x, y, r):
    return f'<circle cx="{x}" cy="{y}" r="{r}" fill="{{k}}"/><circle cx="{x - r * 0.35:.0f}" cy="{y - r * 0.35:.0f}" r="{r * 0.35:.0f}" fill="{{w}}"/>'


def box(x, y, w, h, r, fill, more=""):
    return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}" fill="{fill}" {more}/>'


def path(d, fill):
    return f'<path d="{d}" fill="{fill}"/>'


HANDSET = "M165 108l48 3c10 1 19 8 23 17l20 54c4 10 1 21-7 28l-27 26c17 41 48 72 89 91l26-27c7-8 18-11 28-7l55 20c10 4 16 13 17 23l3 46c-4 33-30 52-62 50C236 424 116 304 109 168c-1-33 23-60 56-60z"
BUBBLE = (
    "M214 176c-82 0-146 52-146 118 0 38 21 72 55 93l-12 57 68-34c11 2 23 3 35 3 82 0 146-53 146-119s-64-118-146-118z"
)
BACK = "M318 84c-82 0-146 50-146 114s64 114 146 114c12 0 24-1 35-3l66 32-12-55c34-21 55-53 55-88 0-64-62-114-144-114z"
BAG = "M122 190h268l22 222c2 18-12 34-30 34H130c-18 0-32-16-30-34z"
CLOUD = "M166 408c-52 0-92-38-92-86 0-46 35-82 81-85 17-49 62-83 115-83 63 0 115 46 123 106 40 6 69 38 69 74 0 42-34 74-76 74z"
GEAR = (
    "".join(
        f'<rect x="222" y="72" width="68" height="368" rx="26" fill="{{l}}" transform="rotate({a} 256 256)"/>'
        for a in (0, 45, 90, 135)
    )
    + '<circle cx="256" cy="256" r="142" fill="{l}"/>'
)
PAGE = "M150 76h142l92 92v234c0 19-15 34-34 34H150c-19 0-34-15-34-34V110c0-19 15-34 34-34z"
NOTE = "M196 366V154l208-46v210"

# app: name, color, drawing
A = {
    "phone": (
        "Phone",
        GREEN,
        path(HANDSET, "{l}")
        + f'<clipPath id="h">{path(HANDSET, "#000")}</clipPath><g clip-path="url(#h)"><path d="M90 250L262 222 300 90H90zM262 430l28-128 140-60v200z" fill="{{a}}"/>'
        + line("M100 238C170 250 232 222 262 170M256 420C262 350 292 300 352 270", "{e}", 6)
        + "</g>"
        + line("M308 132c44 8 72 38 78 78M312 70c74 8 126 60 134 136", "{c}", 22),
    ),
    "messaging": (
        "Messages",
        TEAL,
        scales(path(BACK, "#000"), 170, 100, 470, 340, 42)
        + f'<path d="{BUBBLE}" fill="{{l}}" stroke="{{g}}" stroke-width="12"/>'
        + eye(150, 296, 20)
        + eye(214, 296, 20)
        + eye(278, 296, 20),
    ),
    "browser": (
        "Browser",
        BLUE,
        scales('<circle cx="256" cy="256" r="176"/>', 60, 80, 450, 440, 46)
        + line("M256 80C176 140 176 372 256 432M256 80C336 140 336 372 256 432M92 196H420M92 316H420", "{l}", 15)
        + '<circle cx="256" cy="256" r="176" fill="none" stroke="{l}" stroke-width="26"/>',
    ),
    "camera": (
        "Camera",
        GREY,
        path(
            "M186 118h140l30 46h54c25 0 44 19 44 44v168c0 25-19 44-44 44H102c-25 0-44-19-44-44V208c0-25 19-44 44-44h54z",
            "{l}",
        )
        + path("M58 250h396v126c0 25-19 44-44 44H102c-25 0-44-19-44-44z", "{s}")
        + '<circle cx="256" cy="284" r="106" fill="{e}"/><circle cx="256" cy="284" r="84" fill="{a}"/>'
        + eye(256, 284, 56)
        + '<circle cx="396" cy="210" r="15" fill="{a}"/>',
    ),
    "people": (
        "People",
        RED,
        '<circle cx="340" cy="178" r="66" fill="{a}"/>'
        + scales('<path d="M216 420c0-96 46-152 124-152s124 56 124 152z"/>', 210, 270, 470, 420, 42)
        + '<circle cx="200" cy="196" r="78" fill="{l}" stroke="{g}" stroke-width="12"/><path d="M48 436c0-104 56-158 152-158s152 54 152 158z" fill="{l}" stroke="{g}" stroke-width="12"/>'
        + eye(178, 190, 10)
        + eye(226, 190, 10)
        + line("M184 222c10 9 24 9 34 0", "{e}", 7),
    ),
    "store": (
        "Store",
        PURPLE,
        line("M178 226v-56c0-46 34-82 78-82s78 36 78 82v56", "{l}", 26)
        + scales(path(BAG, "#000"), 100, 200, 412, 450, 44)
        + path("M122 190h268l5 52H117z", "{l}")
        + '<circle cx="178" cy="216" r="11" fill="{e}"/><circle cx="334" cy="216" r="11" fill="{e}"/>',
    ),
    "gallery": (
        "Gallery",
        ORANGE,
        box(62, 102, 388, 308, 48, "{l}")
        + '<clipPath id="f"><rect x="90" y="130" width="332" height="252" rx="26"/></clipPath><g clip-path="url(#f)"><rect x="90" y="130" width="332" height="252" fill="{g}"/><circle cx="170" cy="202" r="34" fill="{y}"/><path d="M60 400l128-120 92 100z" fill="{s}"/></g>'
        + scales('<path d="M188 382l112-146c10-13 28-13 38 0l84 108v12c0 14-12 26-26 26z"/>', 180, 240, 430, 390, 36),
    ),
    "settings": (
        "Settings",
        GREY,
        GEAR
        + '<circle cx="256" cy="256" r="98" fill="{e}"/>'
        + scales('<circle cx="256" cy="256" r="86"/>', 180, 180, 340, 340, 34)
        + '<circle cx="256" cy="256" r="40" fill="{k}"/><circle cx="242" cy="242" r="13" fill="{w}"/>',
    ),
    "clock": (
        "Clock",
        BLUE,
        '<circle cx="256" cy="256" r="184" fill="{a}"/><circle cx="256" cy="256" r="156" fill="{l}"/>'
        + "".join(
            f'<rect x="250" y="116" width="12" height="{30 if a % 90 == 0 else 16}" rx="6" fill="{{s}}" transform="rotate({a} 256 256)"/>'
            for a in range(0, 360, 30)
        )
        + line("M256 256V160M256 256l70 42", "{k}", 20)
        + line("M256 290V296", "{a}", 0)
        + eye(256, 256, 20),
    ),
    "email": (
        "Mail",
        BLUE,
        box(58, 122, 396, 276, 44, "{l}")
        + scales(
            '<path d="M66 140C76 128 88 122 102 122H410C424 122 436 128 446 140L284 284C268 298 244 298 228 284Z"/>',
            60,
            120,
            450,
            300,
            40,
        )
        + line("M66 140L228 284C244 298 268 298 284 284L446 140", "{g}", 12)
        + line("M84 378l96-92M428 378l-96-92", "{s}", 12),
    ),
    "calendar": (
        "Calendar",
        RED,
        box(84, 92, 344, 346, 52, "{l}")
        + scales('<path d="M84 190v-46c0-29 23-52 52-52h240c29 0 52 23 52 52v46z"/>', 80, 100, 430, 190, 38)
        + line("M172 64v56M340 64v56", "{l}", 24)
        + '<text x="256" y="388" text-anchor="middle" font-family="Inter,Home Inter Semibold,Segoe UI,sans-serif" font-weight="600" font-size="190" letter-spacing="-8" fill="{k}">13</text>',
    ),
    "notes": (
        "Notes",
        YELLOW,
        box(92, 80, 300, 356, 46, "{l}")
        + line("M148 168h188M148 236h188M148 304h96", "{s}", 18)
        + '<g transform="rotate(42 356 330)"><rect x="322" y="150" width="68" height="214" fill="{a}" stroke="{g}" stroke-width="10"/><path d="M322 364h68l-34 70z" fill="{w}" stroke="{g}" stroke-width="10" stroke-linejoin="round"/><path d="M345 412h22l-11 22z" fill="{k}"/><rect x="322" y="120" width="68" height="44" rx="14" fill="{c}" stroke="{g}" stroke-width="10"/><path d="M356 168v192" stroke="{e}" stroke-width="5"/></g>',
    ),
    "calculator": (
        "Calculator",
        ORANGE,
        box(108, 66, 296, 380, 52, "{l}")
        + box(142, 100, 228, 86, 22, "{k}")
        + line("M288 143h46M311 120v46", "{c}", 12)
        + "".join(
            box(142 + 82 * c, 214 + 70 * r, 64, 52, 18, "{a}" if c == 2 else "{s}") for r in range(3) for c in range(3)
        ),
    ),
    "mediaplayer": (
        "Media",
        PINK,
        line(NOTE, "{l}", 34)
        + path("M179 154l242-54v70l-242 54z", "{l}")
        + scales(
            '<ellipse cx="148" cy="372" rx="72" ry="58" transform="rotate(-14 148 372)"/><ellipse cx="354" cy="326" rx="72" ry="58" transform="rotate(-14 354 326)"/>',
            70,
            270,
            430,
            440,
            34,
        ),
    ),
    "office": (
        "Documents",
        BLUE,
        '<g transform="rotate(9 300 260)">'
        + box(150, 96, 260, 330, 40, "{b}")
        + "</g>"
        + f'<path d="{PAGE}" fill="{{l}}" stroke="{{g}}" stroke-width="12"/>'
        + path("M292 76l92 92h-64c-15 0-28-13-28-28z", "{a}")
        + line("M170 232h160M170 292h160M170 352h92", "{s}", 18),
    ),
    "file-manager": (
        "Files",
        TEAL,
        path("M64 148c0-24 18-42 42-42h96c14 0 26 6 34 17l20 27h150c24 0 42 18 42 42v60H64z", "{b}")
        + box(108, 182, 296, 150, 22, "{l}")
        + scales('<path d="M64 236h384v136c0 24-18 42-42 42H106c-24 0-42-18-42-42z"/>', 60, 250, 450, 420, 46)
        + line("M64 236h384", "{e}", 6),
    ),
    "audiorecorder": (
        "Audio Recorder",
        RED,
        line("M134 250c0 70 52 122 122 122s122-52 122-122M256 372v64M186 440h140", "{a}", 26)
        + box(176, 64, 160, 256, 80, "{l}")
        + line("M214 152h84M214 196h84M214 240h84", "{s}", 16),
    ),
    "todo": (
        "Tasks",
        GREEN,
        box(96, 84, 320, 356, 50, "{l}")
        + box(186, 56, 140, 62, 24, "{a}")
        + line("M146 196l24 24 42-46M146 324l24 24 42-46", "{a}", 24)
        + line("M252 200h108M252 328h108", "{s}", 20),
    ),
    "shell": (
        "Terminal",
        GREEN,
        box(58, 92, 396, 328, 48, "{k}")
        + path("M58 162v-22c0-27 21-48 48-48h300c27 0 48 21 48 48v22z", "{l}")
        + "".join(f'<circle cx="{x}" cy="127" r="12" fill="{{{c}}}"/>' for x, c in ((106, "b"), (144, "s"), (182, "s")))
        + line("M122 226l64 56-64 56", "{a}", 28)
        + line("M228 342h106", "{l}", 28),
    ),
    "weather": (
        "Weather",
        "#7DCFFF",
        "".join(
            f'<rect x="325" y="44" width="18" height="40" rx="9" fill="{{y}}" transform="rotate({a} 334 176)"/>'
            for a in range(0, 360, 45)
        )
        + '<circle cx="334" cy="176" r="78" fill="{y}"/>'
        + f'<path d="{CLOUD}" fill="{{l}}" stroke="{{g}}" stroke-width="12"/>'
        + scales(
            '<path d="M74 322c0 48 40 86 92 86h220c42 0 76-32 76-74 0-8-1-15-4-22-60 34-110-18-176 2-70 22-130 34-208 8z"/>',
            70,
            310,
            470,
            420,
            34,
        ),
    ),
    "tutorial": (
        "Tutorial",
        YELLOW,
        '<path d="M256 62c-78 0-138 58-138 132 0 48 24 84 58 110 14 11 20 22 20 40h120c0-18 6-29 20-40 34-26 58-62 58-110 0-74-60-132-138-132z" fill="{l}"/>'
        + line("M214 336v-96l42 34 42-34v96", "{a}", 16)
        + box(192, 356, 128, 34, 17, "{a}")
        + box(208, 402, 96, 34, 17, "{b}"),
    ),
}
ORDER = list(A)
CARP = (HERE.parent / "sharan/face-night.svg").read_text(encoding="utf-8")


def svg(app, kind):
    p = look(kind, A[app][1])
    p["y"] = "#F0C987" if kind != "night" else "#C0CAF5"
    if kind == "night" and app == "weather":
        p["y"] = "#8FB2FA"
    body = A[app][2]
    for k, v in p.items():
        body = body.replace("{" + k + "}", v)
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512"><defs><linearGradient id="t" x1="0" y1="0" x2="0" y2="1"><stop stop-color="{p["t"]}"/><stop offset="1" stop-color="{p["u"]}"/></linearGradient></defs>'
        f'<rect width="512" height="512" rx="116" fill="url(#t)"/><rect x="3" y="3" width="506" height="506" rx="113" fill="none" stroke="#fff" stroke-opacity=".14" stroke-width="6"/>{body}</svg>'
    )


LOOKS = {"night": "Night", "color": "Night With Color", "water": "Colored Water"}
if __name__ == "__main__":
    import sys

    sys.modules["make"] = sys.modules["__main__"]
    from more import GROUPS

    own = list(A)
    for n, _, g in GROUPS:
        A.update({f"{n}-{k}": v for k, v in g.items()})
    for k in LOOKS:
        (HERE / k).mkdir(exist_ok=True)
        for a in A:
            (HERE / k / f"{a}.svg").write_text(svg(a, k), encoding="utf-8", newline="\n")
    (HERE / "now").mkdir(exist_ok=True)  # copies: the local page server only sees design/
    for a in A:
        if (f := HERE.parent.parent / f"phone/home/icons/{a}.png").exists():
            shutil.copy(f, HERE / "now")
    old = lambda a: f"now/{a}.png" if (HERE / f"now/{a}.png").exists() else ""
    pages = [
        [
            "calendar",
            "clock",
            "gallery",
            "email",
            "notes",
            "calculator",
            "mediaplayer",
            "office",
            "people",
            "store",
            "settings",
            "weather",
            "audiorecorder",
            "shell",
            "file-manager",
            "todo",
            "tutorial",
        ],
        ["phone", "messaging", "browser", "camera"],
    ]

    def icon(a, kind):
        if a == "microg":
            return f'<i class="{"white" if kind == "now" else "dark"}"><img src="other/microg.png" alt=""></i>'
        if kind != "now":
            return f'<i><img src="{kind}/{a}.svg" alt=""></i>'
        day = '<b class="day"><small>Sun</small>13</b>' if a == "calendar" else ""
        return f'<i><img src="{old(a)}" alt="">{day}</i>' if old(a) else '<i class="none">No icon yet</i>'

    def phone(kind, name, why):
        cell = lambda a: f"<div>{icon(a, kind)}<span>{'microG' if a == 'microg' else A[a][0]}</span></div>"
        return f'<figure><div class="phone"><div class="top"><b>13:30</b><em></em></div><div class="grid">{"".join(map(cell, pages[0] + ["microg"]))}</div><div class="dock">{"".join(icon(a, kind) for a in pages[1])}</div></div><figcaption><h2>{name}</h2><p>{why}</p></figcaption></figure>'

    row = lambda a, name="": (
        f'<li><img data-a="{a}" src="color/{a}.svg" alt=""><span>{name or A[a][0]}</span><u>›</u></li>'
    )
    group = lambda title, names, p: (
        (f"<h4>{title}</h4>" if title else "") + "<ul>" + "".join(row(p + n) for n in names.split()) + "</ul>"
    )
    listed = lambda title, inside: (
        f'<div class="phone list"><div class="top"><em></em></div><h3>{title}</h3>{inside}</div>'
    )
    settings = listed(
        "Settings",
        group("", "applications accounts", "settings-")
        + group("Look and Feel", "looks ambiences display sounds gestures", "settings-")
        + group("Connectivity", "wlan multisim vpn flight gps_and_location", "settings-"),
    )
    storage = listed(
        "Storage",
        group("", "file-image file-video file-audio file-document downloads file-folder", "files-")
        + group("Files", "file-pdf file-spreadsheet file-presentation file-compressed file-apk file-other", "files-"),
    )
    more = [
        "whatsapp",
        "telegram",
        "signal",
        "youtube",
        "spotify",
        "maps",
        "instagram",
        "bank",
        "transit",
        "wallet",
        "games",
        "translate",
        "news",
        "books",
        "authenticator",
        "assistant",
        "shopping",
        "food",
        "fitness",
        "compass",
    ]
    home = phone("color", "Home Screen", "Sharan's own apps and Jolla's.").replace("<figcaption>", "<figcaption>")
    other = (
        '<figure><div class="phone"><div class="top"><b>13:30</b><em></em></div><div class="grid">'
        + "".join(f"<div>{icon('known-' + a, 'color')}<span>{A['known-' + a][0]}</span></div>" for a in more)
        + '</div><div class="dock">'
        + "".join(icon(a, "color") for a in pages[1])
        + "</div></div><figcaption><h2>Other Apps</h2><p>Known apps get a drawing. An app nobody has drawn keeps its own picture on the dark background.</p></figcaption></figure>"
    )
    wrap = lambda s, name, why: f"<figure>{s}<figcaption><h2>{name}</h2><p>{why}</p></figcaption></figure>"
    today = phone("now", "Today", "Your home screen now, to compare.")
    screens = (
        home
        + other
        + wrap(settings, "Settings", "The same small size as on the phone.")
        + wrap(storage, "Files and Storage", "Every kind of file has its sign.")
        + today
    )
    screens = re.sub(
        r'src="color/([^"]+)\.svg"',
        lambda m: f'data-a="{m[1]}" src="color/{m[1]}.svg"',
        re.sub(r'data-a="[^"]+" ', "", screens),
    )
    sheet = lambda names: (
        '<div class="big">'
        + "".join(f'<section><img data-a="{a}" src="color/{a}.svg" alt=""><p>{A[a][0]}</p></section>' for a in names)
        + "</div>"
    )
    all_of = f"<h2>Sharan and Jolla</h2>{sheet(own)}" + "".join(
        f"<h2>{title}</h2>{sheet([n + '-' + k for k in g])}" for n, title, g in GROUPS
    )
    (HERE / "index.html").write_text(
        f"""<!doctype html><html lang="en-US"><meta charset="utf-8"><meta name="viewport" content="width=device-width"><title>Sharan: Icon Set</title><style>
@font-face{{font-family:Inter;src:url(../assets/inter.woff2);font-weight:100 900}}*{{box-sizing:border-box}}body{{margin:0;padding:40px 48px 80px;background:#101219;color:#D5DCFA;font:500 16px/1.5 Inter}}
h1{{font-size:32px;margin:0 0 4px}}h2{{font-size:20px;margin:0}}body>h2{{margin:56px 0 16px}}p{{margin:4px 0;color:#A7AED2;max-width:68ch}}header{{display:flex;gap:24px;align-items:center;margin-bottom:24px}}header img{{width:96px}}
nav{{display:flex;gap:8px;position:sticky;top:0;z-index:2;background:#101219;padding:12px 0;margin-bottom:24px}}button{{font:600 16px Inter;color:#D5DCFA;background:#292D41;border:0;border-radius:12px;padding:12px 20px;cursor:pointer}}button[aria-pressed=true]{{background:#7AA2F7;color:#16161E}}button:focus-visible{{outline:3px solid #D5DCFA}}
main{{display:flex;flex-wrap:wrap;gap:40px}}figure{{margin:0;width:387px}}figcaption{{padding:16px 4px}}
.phone{{width:387px;height:852px;border-radius:44px;overflow:hidden;position:relative;background:radial-gradient(120% 60% at 80% 100%,#5b6ea8,transparent),linear-gradient(180deg,#46527f,#36406a 55%,#2b3357);outline:8px solid #05060a}}
.top{{display:flex;height:26px;padding:4px 18px;font-size:14px}}.top em{{position:absolute;left:116px;top:0;width:155px;height:25px;background:#000;border-radius:0 0 12px 12px}}
.grid{{display:grid;grid-template-columns:repeat(4,1fr);padding:34px 12px 0;row-gap:17px;justify-items:center}}.grid div{{display:flex;flex-direction:column;align-items:center;width:86px}}.grid span{{font-size:12px;margin-top:5px;white-space:nowrap;color:#fff}}
i{{display:block;position:relative;width:64px;height:64px;font-style:normal}}i img{{width:64px;height:64px;display:block}}.day{{position:absolute;inset:0;display:flex;flex-direction:column;align-items:center;justify-content:center;color:#15181d;font:500 32px/30px Inter}}.day small{{font:650 11px/12px Inter;color:#1677e0}}
.white,.dark{{border-radius:14.5px;display:grid;place-items:center}}.white{{background:#f5f6f8}}.dark{{background:linear-gradient(#4A5490,#232842)}}.white img,.dark img{{width:46px;height:46px}}.none{{border:1.5px dashed #A7AED2;border-radius:14.5px;font-size:11px;line-height:13px;text-align:center;padding-top:18px;color:#D5DCFA}}
.dock{{position:absolute;left:11px;right:11px;bottom:12px;height:92px;border-radius:30px;background:#1f202dd9;display:flex;justify-content:space-around;align-items:center;padding:0 8px}}
.list{{background:#16161E;padding:0 18px}}h3{{font-size:28px;margin:20px 0 8px}}h4{{font-size:15px;color:#A7AED2;margin:16px 18px 6px}}ul{{list-style:none;margin:0;padding:0;background:#323851;border-radius:16px}}li{{display:flex;align-items:center;height:54px;padding:0 18px;gap:12px}}li img{{width:32px;height:32px}}li span{{flex:1}}li u{{color:#A7AED2;text-decoration:none;font-size:20px}}
.big{{display:grid;grid-template-columns:repeat(auto-fill,minmax(112px,1fr));gap:24px 20px}}section img{{width:100%;display:block}}section p{{font-size:14px;text-align:center}}
</style><header><img src="../sharan/face-night.svg" alt="Sharan's icon"><div><h1>Sharan's Icon Set</h1><p>{len(A)} icons drawn like Sharan's carp: pale shapes, dark lines, scales, and the same night background. These are drawings made on the PC, not pictures of the phone.</p></div></header>
<nav>{"".join(f'<button data-k="{k}" aria-pressed="{str(k == "color").lower()}">{v}</button>' for k, v in LOOKS.items())}</nav>
<main>{screens}</main>{all_of}
<script>document.querySelectorAll("button").forEach(b=>b.onclick=()=>{{document.querySelectorAll("button").forEach(x=>x.setAttribute("aria-pressed",x===b));document.querySelectorAll("[data-a]").forEach(i=>i.src=b.dataset.k+"/"+i.dataset.a+".svg")}})</script></html>""",
        encoding="utf-8",
        newline="\n",
    )
    print("ok,", len(A), "apps in", len(LOOKS), "looks")
