"""Sharan's icon, a few ways. uv run make.py writes the svg files and the page to choose from."""

import math
from pathlib import Path

HERE = Path(__file__).parent
BODY = "M66 282C92 214 158 140 246 138C322 137 362 206 408 238L408 280C360 310 316 372 236 372C150 372 96 338 66 282Z"
BACKFIN = "M196 152C204 112 226 84 252 88C300 98 352 146 378 214C330 168 262 140 196 152Z"
TAIL = "M398 240C424 222 446 172 486 150C478 200 468 230 446 259C468 288 478 318 486 368C446 346 424 296 398 278Z"
BELLYFINS = (
    "M206 366C204 398 218 424 244 436C256 410 262 390 258 368ZM318 344C322 372 336 392 360 400C366 372 362 346 350 318Z"
)
BARBELS = "M84 300C80 322 86 340 100 352M104 318C104 334 112 346 126 354"
HEAD = "M246 138C196 139 158 160 128 190C100 218 80 248 66 282C80 308 102 330 132 346C158 352 178 330 186 300C196 262 196 190 246 138Z"
APPS = ["#7AA2F7", "#BB9AF7", "#9ECE6A", "#E0AF68", "#F7768E", "#7DCFFF", "#73DACA", "#FF9E64"]


def svg(inside, back, defs=""):
    return f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512"><defs><linearGradient id="b" x1="0" y1="0" x2="0" y2="1"><stop stop-color="{back[0]}"/><stop offset="1" stop-color="{back[1]}"/></linearGradient>
<clipPath id="body"><path d="{BODY}"/></clipPath><clipPath id="icon"><rect width="512" height="512" rx="116"/></clipPath>{defs}</defs>
<rect width="512" height="512" rx="116" fill="url(#b)"/><g clip-path="url(#icon)">{inside}</g></svg>
'''


def scales(r, colour, edge, left=196, wide=3):
    """Rows of round scales, each lying over the one behind it, like a roof."""
    out, step, row = [], r * 1.5, r * 0.92
    n = 0
    for i in reversed(range(9)):
        for j in range(-5, 6):
            x, y = left + i * step, 256 + j * row * 2 + (row if i % 2 else 0)
            if 130 < y < 385 and x < 420:
                out.append(
                    f'<circle cx="{x:.0f}" cy="{y:.0f}" r="{r}" fill="{colour(i, j)}" stroke="{edge}" stroke-width="{wide}"/>'
                )
                n += 1
    return f'<g clip-path="url(#body)">{"".join(out)}</g>'


def carp(body, head, fin, scale, edge, eye, r=30):
    return (
        f'<path d="{BACKFIN}{TAIL}{BELLYFINS}" fill="{fin}"/><path d="{BODY}" fill="{body}"/>{scales(r, scale, edge)}'
        f'<path d="{HEAD}" fill="{head}"/><path d="{BARBELS}" fill="none" stroke="{fin}" stroke-width="9" stroke-linecap="round"/>'
        f'<circle cx="136" cy="248" r="17" fill="{eye[0]}"/><circle cx="133" cy="247" r="9" fill="{eye[1]}"/>'
    )


def s_carp(light, dark, fin, eye):
    """A carp from above which swims as an S."""
    r, pts = 74, []
    for k in range(61):  # upper bow: from the right over the top to the middle
        a = math.radians(-2 - 268 * k / 60)
        pts.append((256 + r * math.cos(a), 182 + r * math.sin(a)))
    for k in range(1, 61):  # lower bow: on to the left end
        a = math.radians(-90 + 235 * k / 60)
        pts.append((256 + r * math.cos(a), 330 + r * math.sin(a)))
    n = len(pts) - 1

    def side(i, w):
        a, b = pts[max(0, i - 1)], pts[min(n, i + 1)]
        dx, dy = b[0] - a[0], b[1] - a[1]
        d = math.hypot(dx, dy)
        return pts[i][0] - dy / d * w, pts[i][1] + dx / d * w

    def width(t):
        return (
            46
            * math.sin(math.pi / 2 * min(1, (t + 0.022) / 0.27)) ** 0.55
            * (1 - max(0, (t - 0.3) / 0.7) ** 1.35 * 0.82)
        )

    def line(points):
        return "M" + "L".join(f"{x:.1f} {y:.1f}" for x, y in points)

    body = (
        line([side(i, width(i / n)) for i in range(n + 1)] + [side(i, -width(i / n)) for i in range(n, -1, -1)]) + "Z"
    )
    back = line([pts[i] for i in range(int(n * 0.3), int(n * 0.72))])

    def at(i, along, across):
        a, b = pts[max(0, i - 1)], pts[min(n, i + 1)]
        dx, dy = b[0] - a[0], b[1] - a[1]
        d = math.hypot(dx, dy)
        return f"{pts[i][0] + dx / d * along - dy / d * across:.1f} {pts[i][1] + dy / d * along + dx / d * across:.1f}"

    fins = "".join(
        f'<path d="M{at(27, 0, s * 30)}Q{at(27, 14, s * 84)} {at(27, 52, s * 78)}Q{at(27, 50, s * 46)} {at(27, 34, s * 30)}Z" fill="{fin}"/>'
        for s in (1, -1)
    )
    tail = f'<path d="M{at(n, -8, 7)}Q{at(n, 26, 14)} {at(n, 66, 46)}Q{at(n, 50, 10)} {at(n, 44, 0)}Q{at(n, 50, -10)} {at(n, 66, -46)}Q{at(n, 26, -14)} {at(n, -8, -7)}Z" fill="{fin}"/>'
    eyes = "".join(
        f'<circle cx="{at(9, 0, s * 19).split()[0]}" cy="{at(9, 0, s * 19).split()[1]}" r="6" fill="{eye}"/>'
        for s in (1, -1)
    )
    barbels = "".join(
        f'<path d="M{at(0, 0, s * 12)}Q{at(0, -22, s * 16)} {at(0, -30, s * 32)}" fill="none" stroke="{fin}" stroke-width="7" stroke-linecap="round"/>'
        for s in (1, -1)
    )
    return (
        f'<g transform="translate(256 256) scale(1.17) translate(-256 -256)">{fins}{tail}{barbels}<path d="{body}" fill="{light}"/>'
        f'<path d="{back}" fill="none" stroke="{dark}" stroke-width="13" stroke-linecap="round"/>{eyes}</g>'
    )


icons = {
    "apps": (
        "Mirror Carp",
        "The mirror carp has a few very large scales. Here they are your apps.",
        svg(
            carp(
                "#2C3354",
                "#C0CAF5",
                "#7C8ACB",
                lambda i, j: APPS[(i * 3 + j * 5) % 8],
                "#1B2036",
                ("#1B2036", "#ffffff"),
                33,
            ),
            ("#4A5490", "#232842"),
        ),
    ),
    "golden": (
        "Golden Carp",
        "The wild one: bronze and gold, in deep blue water.",
        svg(
            carp(
                "#B9772F",
                "#F2C26B",
                "#D98A3D",
                lambda i, j: ["#F0B95C", "#E5A548", "#D9953C"][(i + j) % 3],
                "#A9682A",
                ("#2A2238", "#ffffff"),
                29,
            ),
            ("#3C5FB8", "#15244F"),
        ),
    ),
    "white": (
        "Clear Shape",
        "One color on the theme's blue: calm, and the easiest to read when small.",
        svg(
            carp(
                "#ffffff", "#ffffff", "#ffffff", lambda i, j: "#ffffff", "#A9C0FA", ("#4467CF", "#4467CF"), 33
            ).replace(HEAD + '" fill="#ffffff"', HEAD + '" fill="#ffffff" stroke="#A9C0FA" stroke-width="5"'),
            ("#86ABFA", "#3F63CF"),
        ),
    ),
    "s": (
        "S for Sharan",
        "A carp seen from above. Its body is the letter S.",
        svg(s_carp("#F3F5FF", "#7AA2F7", "#9DB7F8", "#1B2036"), ("#4A5490", "#232842")),
    ),
    "close": (
        "Face to Face",
        "The same carp from close up: eye, whiskers and big scales.",
        svg(
            '<g transform="translate(-62 -176) scale(1.78)">'
            + carp(
                "#2C3354",
                "#C0CAF5",
                "#7AA2F7",
                lambda i, j: ["#7AA2F7", "#6A8FE6", "#8FB2FA"][(i + 2 * j) % 3],
                "#2B3A6B",
                ("#1B2036", "#ffffff"),
                33,
            )
            + "</g>",
            ("#4A5490", "#232842"),
        ),
    ),
}

if __name__ == "__main__":
    cards = ""
    for key, (name, why, text) in icons.items():
        (HERE / f"{key}.svg").write_text(text, encoding="utf-8", newline="\n")
        cards += (
            f'<article><img class="big" src="{key}.svg" alt=""><div class="small"><img src="{key}.svg" width="62" alt=""><img src="{key}.svg" width="40" alt=""><img src="{key}.svg" width="24" alt=""></div>'
            f'<h2>{name}</h2><p>{why}</p><div class="row"><img src="{key}.svg" width="62" alt=""><div><b>Sharan</b><span>For Sailfish OS 5.2.0.18</span></div></div></article>'
        )
    (HERE / "index.html").write_text(
        f"""<!doctype html><html lang="en-US"><meta charset="utf-8"><meta name="viewport" content="width=device-width"><title>Sharan Icon</title>
<style>body{{margin:0;padding:48px;background:#16161E;color:#D5DCFA;font:16px/1.5 Inter,"Segoe UI",sans-serif}}h1{{margin:0 0 4px;font-size:32px}}p{{margin:0;color:#A7AED2}}main{{display:grid;grid-template-columns:repeat(auto-fill,minmax(270px,1fr));gap:32px;margin-top:32px}}
.big{{width:200px;display:block}}.small{{display:flex;gap:16px;align-items:end;margin:16px 0}}h2{{margin:0 0 4px;font-size:20px}}article>p{{min-height:72px}}.row{{display:flex;gap:16px;align-items:center;background:#323851;border-radius:16px;padding:16px;margin-top:16px}}.row b{{display:block;font-size:20px}}.row span{{color:#A7AED2;font-size:14px}}</style>
<h1>Sharan Icon</h1><p>Each one large, at home screen size and smaller, and on the About page card.</p><main>{cards}</main></html>""",
        encoding="utf-8",
        newline="\n",
    )
