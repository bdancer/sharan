"""The same scene as in the pictures of Sharan 0.1, which are taken on a phone with "sample.js": the same apps, folder, dock, notifications,
weather and time. "uv run compare.py <folder of those pictures>" then says where the two are different. Run by: uv run check.py today"""

import json
import time
from datetime import UTC, datetime, timedelta

import dbus

import phone as virtual

AT = "/usr/share/applications/{}.desktop"
DAY = datetime(2026, 12, 13)
APPS = """voicecall-ui Phone|jolla-messages Messages|sailfish-browser Browser|jolla-camera Camera|sharan-camera Camera jolla-camera|jolla-gallery Gallery|sharan-gallery Gallery jolla-gallery
jolla-settings Settings|jolla-clock Clock|jolla-calendar Calendar|jolla-email Email|jolla-notes Notes|jolla-mediaplayer Media|jolla-contacts People|jolla-calculator Calculator|store-client Store
sharan-harbor-browser Harbor sailfish-browser|sailfish-office Documents|jolla-audiorecorder Audio_Recorder|fingerterm Terminal|jolla-weather Weather""".replace(
    "\n", "|"
)
ids = lambda names: [AT.format(n) for n in names.split()]
LAYOUT = {
    "pages": [[*ids("jolla-contacts jolla-gallery jolla-settings store-client"), "f1"]],
    "dock": ids("voicecall-ui jolla-messages sailfish-browser jolla-camera"),
    "folders": {"f1": {"name": "Tools", "apps": ids("jolla-clock fingerterm jolla-calculator")}},
    "known": [AT.format(a.split(" ")[0]) for a in APPS.split("|")],
}
CODES = {
    "clear": 0,
    "night": 0,
    "partly": 2,
    "partlynight": 2,
    "cloudy": 3,
    "fog": 45,
    "drizzle": 51,
    "rain": 61,
    "snow": 71,
    "storm": 95,
}
# now, feels like, wind, from, humidity, mm, UV, temperatures, chances of rain, kinds, days of kind, rain, lowest, highest
SKIES = {
    "rain": (
        7,
        3,
        18,
        225,
        87,
        3,
        1,
        (7, 7, 6, 6, 6, 5, 5, 5, 4, 4, 5, 5, 5, 4, 4, 4, 5, 5, 6, 8, 9, 10, 11, 11),
        (70, 80, 60, 40, 10, *[0] * 13, 10, 20, 40, 55, 30, 10),
        "2rain 2drizzle 3cloudy 3partlynight 7night 2partly 2rain 3cloudy",
        "rain80/4/9 cloudy20/2/8 snow60/0/3 clear0/-6/3 partly10/-2/6 drizzle40/3/10 clear0/4/13",
    ),
    "snow": (
        -3,
        -8,
        14,
        0,
        92,
        6,
        0,
        (-3, -3, -2, -2, -1, -1, -1, -2, -3, -4, -5, -6, -7, -8, -9, -10, -11, -12, -12, -12, -11, -10, -9, -7),
        (70, 75, 80, 80, 70, 50, 30, 10, *[0] * 16),
        "6snow 2cloudy 2partlynight 12night 2clear",
        "snow80/-12/-1 clear0/-14/-5 fog0/-9/-2 cloudy20/-4/1 drizzle50/0/4 cloudy20/1/5 partly10/0/6",
    ),
    "night": (
        9,
        8,
        6,
        315,
        74,
        0,
        3,
        (9, 8, 8, 7, 7, 6, 6, 6, 7, 8, 10, 12, 14, 15, 16, 17, 17, 16, 15, 13, 12, 11, 10, 9),
        (*[0] * 12, 10, 10, 10, *[0] * 9),
        "8night 5clear 5partly 2cloudy 4partlynight",
        "clear0/6/17 partly10/6/17 cloudy30/8/15 rain80/7/12 drizzle40/5/11 partly10/4/13 clear0/4/15",
    ),
    "frost": (
        0,
        -3,
        6,
        315,
        74,
        0,
        1,
        (*[0] * 12, *[1] * 12),
        [0] * 24,
        "24night",
        "clear0/-3/2 " + " ".join(["clear0/-3/2"] * 6),
    ),
}
PLACES = [
    ("Sofia", "Bulgaria", "42.70,23.32"),
    ("New York", "United States", "40.71,-74.01"),
    ("Tokyo", "Japan", "35.69,139.69"),
]


quoted = lambda value: "'" + value.replace("'", "\\'") + "'"


def here():
    """The weather of the story: in a city that does not exist"""
    return {k: quoted(v) for k, v in weather("rain", 0, [("Larkhaven", "Nordland", "61.20,-3.40")]).items()}


def weather(kind, offset, places=PLACES):
    """Four minutes old, so that nothing is asked"""
    then = time.time() - 240

    def made(w, off):
        hour = lambda n, hours: datetime.fromtimestamp(then + off + n * (3600 if hours else 86400), UTC).isoformat()[
            : 13 if hours else 10
        ]
        kinds = [
            k.lstrip("0123456789") for k in w[9].split() for _ in range(int(k[: len(k) - len(k.lstrip("0123456789"))]))
        ]
        days = []
        for n, d in enumerate(w[10].split()):
            name = d.rstrip("0123456789/-")
            rain, low, high = d[len(name) :].split("/")
            days.append(
                {
                    "d": hour(n, False),
                    "code": CODES[name],
                    "rain": int(rain),
                    "lo": int(low),
                    "hi": int(high),
                    "mm": 0 if n else w[5],
                    "uv": w[6],
                    "gusts": 20,
                }
            )
        night = lambda k: "night" in k
        return {
            "off": off,
            "now": dict(
                t=w[0], feels=w[1], code=CODES[kinds[0]], day=not night(kinds[0]), wind=w[2], wet=w[4], **{"from": w[3]}
            ),
            "hours": [
                {
                    "h": hour(n, True),
                    "t": t,
                    "feels": t,
                    "rain": w[8][n],
                    "code": CODES[kinds[n]],
                    "day": not night(kinds[n]),
                }
                for n, t in enumerate(w[7])
            ],
            "days": days,
        }

    say = {
        at: made(SKIES[k], off)
        for (_, _, at), k, off in zip(places, (kind, "snow", "night"), (offset // 60 * 60, -18000, 32400))
    }
    choice = {
        "own": False,
        "f": False,
        "wind": "km/h",
        "home": True,
        "lock": True,
        "main": places[0][2],
        "list": [{"name": n, "region": r, "at": at} for n, r, at in places],
    }
    return {
        "/apps/phone-home/weather-last": json.dumps({"time": int(then * 1000), "say": say}),
        "/apps/phone-home/weather": json.dumps(choice),
    }


FIND = "(function () { var find = function (i, k) { if (i[k] !== undefined) return i; var c = i.children || []; for (var n = 0; n < c.length; n++) { var r = find(c[n], k); if (r) return r } }; return %s })()"
PAGER = FIND % "find(home, 'snapMode').currentIndex = %s"
SET = "icon-set"
# when the picture was taken, its weather, and what is done before each picture
LOOKS = [
    ("17:37", "rain", [("home", []), ("weather", ["home.showWeather()"])]),
    (
        "17:06",
        "frost",
        [
            ("home-tokyo-night", []),
            ("home-github-light", [("theme", "github-light")]),
            *((f"home-{t}", [("theme", t)]) for t in ("nord", "gruvbox-dark", "catppuccin-mocha")),
            ("themes", [("theme", "tokyo-night"), "home.theming = true"]),
        ],
    ),
    (
        "15:20",
        "rain",
        [
            ("search", ["home.searching = true"]),
            ("all-apps", ["home.searching = false", PAGER % "home.pageCount"]),
            ("all-apps-original", [FIND % f"find(home, 'fullHeight').open = '{AT.format('sharan-camera')}'"]),
        ],
    ),
    (
        "13:48",
        "rain",
        [
            ("icons-night", [(SET, "night")]),
            ("icons-water", [(SET, "water")]),
            ("icons-color", [(SET, "color")]),
            ("icons-folder", ["home.openFolder = Object.keys(home.layout.folders)[0]"]),
        ],
    ),
    (
        "13:10",
        "rain",
        [
            ("folder", ["home.openFolder = Object.keys(home.layout.folders)[0]"]),
            ("edit", ["home.openFolder = ''", "home.editing = true"]),
            ("menu", ["home.stopEditing()", f"home.showMenu('{AT.format('sharan-gallery')}', home)"]),
            ("volume", ["home.closeMenu()", "volumeControl.windowVisible = true"]),
            ("controls", ["volumeControl.windowVisible = false", "shade.show(0)"]),
            ("quick-controls", ["shade.show(1)"]),
            ("lock", ["shade.hide(true)", "LipstickSettings.lockscreenVisible = true"]),
            ("lock-weather", [FIND % "find(lock, 'mayChange').show()"]),
        ],
    ),
]


def tell(out, say, finding):
    out.mkdir(exist_ok=True)
    for clock, sky, looks in LOOKS:
        at = DAY + timedelta(hours=int(clock[:2]), minutes=int(clock[3:]), seconds=1)
        offset = round((at - datetime.now(UTC).replace(tzinfo=None)).total_seconds())
        if abs(offset) >= 86400:
            at += timedelta(
                days=-(offset // 86400) - (offset < 0)
            )  # the pictures' day is too far away: the date will be another one
            offset = round((at - datetime.now(UTC).replace(tzinfo=None)).total_seconds())
        zone = f"TST{'-' if offset >= 0 else ''}{abs(offset) // 3600}:{abs(offset) // 60 % 60:02}:{abs(offset) % 60:02}"
        keys = {
            "/test/alone": "true",
            "/apps/phone-home/layout": quoted(json.dumps(LAYOUT)),
            **{k: quoted(v) for k, v in weather(sky, offset).items()},
        }
        phone = virtual.Phone("test", more=keys, apps=APPS, fake=["alone"], zone=zone)
        try:
            now = time.time()
            seven = now + (at.replace(hour=7, minute=0, second=0) - at).total_seconds()
            said = lambda t, at=at, now=now: (at + timedelta(seconds=t - now)).strftime("%H:%M")
            for app, title, text, t, sign, kind in (
                ("Clock", "Missed Alarm", "07:00, Wake Up", seven, "icon-lock-alarm", ""),
                (
                    "Calendar",
                    "Team Breakfast",
                    "Tomorrow at 09:30, River Café",
                    now - 38 * 60,
                    "icon-lock-calendar",
                    "",
                ),
                (
                    "Phone",
                    "Missed Call",
                    f"Leo, {said(now - 14 * 60)}",
                    now - 14 * 60,
                    "icon-lock-missed-call",
                    "x-nemo.call.missed",
                ),
                (
                    "Messages",
                    "Maya",
                    "Dinner at 8? I booked the corner table",
                    now - 2 * 60,
                    "icon-lock-sms",
                    "x-nemo.messaging.sms",
                ),
            ):
                phone.notify(
                    app,
                    title,
                    text,
                    icon=sign,
                    category=kind,
                    urgency=dbus.Byte(0),
                    x_nemo_timestamp=datetime.fromtimestamp(t, UTC).strftime("%Y-%m-%dT%H:%M:%SZ"),
                )
            time.sleep(3)
            for name, steps in looks:
                for step in steps:
                    if isinstance(step, tuple):
                        phone.set("/apps/phone-home/" + step[0], f"'{step[1]}'")
                    elif (got := phone.ask(step)).startswith("error"):
                        finding("today", f"{name}: {got}")
                time.sleep(1 if name == "volume" else 1.6)  # its bar goes after 1.5 s
                if not phone.test.shot(str(out / f"{name}.png"), timeout=60):
                    finding("today", f"no picture {name}")
        finally:
            (out / f"log-{clock[:2]}{clock[3:]}.txt").write_text(phone.said())
            phone.end()
