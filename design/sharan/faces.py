"""Variations of "Face to Face". uv run faces.py writes face-*.svg and faces.html."""

from pathlib import Path

from make import APPS, BACKFIN, BODY, HEAD, scales, svg

HERE = Path(__file__).parent
MOUTH = "M70 284C84 290 98 291 110 287"
WHISKERS = "M88 298C78 318 80 340 98 356M112 312C108 332 116 348 134 358"
LONG = "M86 296C58 318 44 352 62 384C72 402 92 402 98 388M110 310C92 338 92 372 118 396C138 412 160 404 160 388"


def face(
    body,
    head,
    fin,
    scale,
    edge,
    eye,
    r=33,
    place="translate(-84 -262) scale(1.94)",
    whiskers=WHISKERS,
    wide=3,
    line=None,
    width=9,
    gill=None,
    iris=None,
    extra="",
):
    line = line or edge
    return (
        f'<g transform="{place}"><path d="{BACKFIN}" fill="{fin}"/><path d="{BODY}" fill="{body}"/>{scales(r, scale, edge, wide=wide)}'
        f'<path d="{HEAD}" fill="{head}"/>'
        + (
            f'<path d="M246 138C196 190 196 262 186 300C178 330 158 352 132 346" fill="none" stroke="{gill}" stroke-width="7" stroke-linecap="round"/>'
            if gill
            else ""
        )
        + f'<path d="{whiskers}" fill="none" stroke="{fin}" stroke-width="{width}" stroke-linecap="round"/><path d="{MOUTH}" fill="none" stroke="{line}" stroke-width="5" stroke-linecap="round"/>'
        + (f'<circle cx="140" cy="244" r="23" fill="{iris}"/>' if iris else "")
        + f'<circle cx="140" cy="244" r="17" fill="{eye[0]}"/><circle cx="134" cy="238" r="6" fill="{eye[1]}"/>{extra}</g>'
    )


def glow(inside):
    return f'<circle cx="250" cy="270" r="250" fill="url(#g)"/>{inside}'


GLOW = '<radialGradient id="g"><stop stop-color="#7DCFFF" stop-opacity=".5"/><stop offset="1" stop-color="#7DCFFF" stop-opacity="0"/></radialGradient>'
NIGHT, INK = ("#4A5490", "#232842"), ("#1B2036", "#ffffff")
blue = lambda i, j: ["#7AA2F7", "#6A8FE6", "#8FB2FA"][(i + 2 * j) % 3]
apps = lambda i, j: APPS[(i * 3 + j * 5) % 8]

faces = {
    "night": (
        "Night",
        "The one you liked, closer and cleaner: a mouth, a gill line and stronger whiskers.",
        svg(face("#2C3354", "#C0CAF5", "#7AA2F7", blue, "#2B3A6B", INK, gill="#97A5DC"), NIGHT),
    ),
    "apps": (
        "App Scales",
        "The scales are your apps, in the colors of Tokyo Night.",
        svg(face("#2C3354", "#D5DCFA", "#97A5DC", apps, "#262C4A", INK, r=36, wide=4, gill="#A7B3E6"), NIGHT),
    ),
    "gold": (
        "Gold",
        "A golden carp in deep blue water.",
        svg(
            face(
                "#B9772F",
                "#F6CB78",
                "#E0913F",
                lambda i, j: ["#F0B95C", "#E5A548", "#D9953C"][(i + j) % 3],
                "#A9682A",
                ("#2A2238", "#ffffff"),
                gill="#DDA04C",
            ),
            ("#4A70CF", "#172A5C"),
        ),
    ),
    "dunes": (
        "Dunes",
        "Rose and violet, made to sit on your Dunes wallpaper.",
        svg(
            face(
                "#6C4A7E",
                "#F7D3CF",
                "#E58A9B",
                lambda i, j: ["#C58BC9", "#B079BE", "#D59CC6"][(i + 2 * j) % 3],
                "#7A548C",
                ("#33233F", "#ffffff"),
                gill="#E3AFB2",
            ),
            ("#3E3A6E", "#1F1D3A"),
        ),
    ),
    "clear": (
        "Clear",
        "White on blue. Few details, so it stays sharp when small.",
        svg(
            face(
                "#ffffff",
                "#ffffff",
                "#ffffff",
                lambda i, j: "#ffffff",
                "#8FB0F8",
                ("#3F63CF", "#ffffff"),
                r=42,
                wide=6,
                line="#8FB0F8",
                gill="#8FB0F8",
                width=11,
            ),
            ("#86ABFA", "#3F63CF"),
        ),
    ),
    "spirit": (
        "Spirit",
        "An old, wise carp: long whiskers and a glow of its own.",
        svg(
            glow(
                face(
                    "#16324F",
                    "#BFF3FF",
                    "#7DDFF5",
                    lambda i, j: ["#3FA3C9", "#2F8DB6", "#58BBDB"][(i + 2 * j) % 3],
                    "#1C5475",
                    ("#0D2436", "#ffffff"),
                    whiskers=LONG,
                    width=8,
                    gill="#83D6EA",
                    place="translate(-52 -250) scale(1.82)",
                )
            ),
            ("#17324F", "#0B1626"),
            GLOW,
        ),
    ),
    "closer": (
        "Closer",
        "Only the eye, the gill and a few huge scales.",
        svg(
            face(
                "#2C3354",
                "#C0CAF5",
                "#7AA2F7",
                blue,
                "#2B3A6B",
                INK,
                r=40,
                wide=4,
                place="translate(-168 -424) scale(2.75)",
                gill="#97A5DC",
                iris="#E0AF68",
            ),
            NIGHT,
        ),
    ),
}

if __name__ == "__main__":
    cards = ""
    for key, (name, why, text) in faces.items():
        f = f"face-{key}.svg"
        (HERE / f).write_text(text, encoding="utf-8", newline="\n")
        cards += f'<article><img class="big" src="{f}" alt=""><div class="small"><img src="{f}" width="62" alt=""><img src="{f}" width="40" alt=""><img src="{f}" width="24" alt=""></div><h2>{name}</h2><p>{why}</p></article>'
    page = (HERE / "index.html").read_text(encoding="utf-8")
    style = page[page.index("<style>") : page.index("</style>")]
    (HERE / "faces.html").write_text(
        f"""<!doctype html><html lang="en-US"><meta charset="utf-8"><meta name="viewport" content="width=device-width"><title>Sharan: Face to Face</title>
{style}</style><h1>Face to Face</h1><p>Seven variations, each large, at home screen size and smaller. <a style="color:#7AA2F7" href="./">All icon ideas</a></p><main style="grid-template-columns:repeat(auto-fill,minmax(250px,1fr))">{cards}</main></html>""",
        encoding="utf-8",
        newline="\n",
    )
