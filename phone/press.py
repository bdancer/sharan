# /// script
# dependencies = ["pillow", "fonttools"]
# ///
"""Presses the buttons, menus and gestures of the test copy with a real touch on the phone's screen, and looks at what they did.
uv run press.py [part of a name ...]     The test copy is started and ended here."""

import json
import re
import sys

import bench
import looks

# The middle of what can be seen and has this text or property, in mock units
AT = """(function () { var want = %s, best = null, walk = function (i) {
    if (!i.visible || i.opacity < .05) return
    if (want.text !== undefined ? i.text === want.text && i.font : want.key !== undefined ? i.key === want.key && i.held !== undefined : i[want.has] !== undefined) best = i
    for (var n = 0; n < (i.children || []).length; n++) walk(i.children[n]) }
    walk(root.contentItem)
    if (!best) return "NOT THERE"
    var p = best.mapToItem(root.contentItem, best.width / 2, best.height / 2); return [p.x / root.width * 387, p.y / root.width * 387] })()"""
APP = "/usr/share/applications/%s.desktop"
MENU, HOLD = "shell.menuKey", 1100
G, S = APP % "jolla-gallery", APP % "store-client"
# Every card has the picture of its app, not only the name
PICTURED = "(function all(i) { return i.pictured !== undefined ? i.pictured : [].slice.call(i.children || []).every(all) })(shell)"
FRESH = "shell.reset(); shell.editing = false; shell.theming = false; sky('rain'); 1"
# name, code before, steps, what has to be true after. Steps: {text|key|has: ..., hold: ms}, a swipe (x, y, X, Y, ms, hold), or code
LOCKED = "Qt.createQmlObject('import QtQuick 2.6; import org.nemomobile.systemsettings 1.0; DisplaySettings {}', root).orientationLock"
SHOWN = (
    "("
    + AT % json.dumps({"has": "more"})
    + """ !== "NOT THERE" && JSON.stringify((function t(i) { return i.visible ? [i.text || ""].concat([].slice.call(i.children || []).map(t)) : [] })(shell)).indexOf("Jolla's ") > 0)"""
)
PLAYER = 'shell.layout.music = Qt.createQmlObject(\'import Amber.Mpris 1.0; MprisPlayer { serviceName: "sharantest"; identity: "Test"; canControl: true; playbackStatus: Mpris.Stopped }\', root); 1'
HEARD = "(function all(i) { return (i.some !== undefined ? [i.some] : []).concat.apply([], [].slice.call(i.children || []).map(all).concat(i.some !== undefined ? [[i.some]] : [])) })(root.contentItem).join() === '%s'"
DARK = "(function all(i) { return i.form === 'dock' ? i.opacity : [].slice.call(i.children || []).map(all).filter(function (o) { return o !== undefined })[0] })(shell) === %s"
WINDOW = "Qt.createQmlObject('import QtQuick 2.6; import QtQuick.Window 2.1; Item { property var own: Window { visible: true; color: \"%s\" } }', ruler); 1"
WATCH = """shell.layout.watch = Qt.createQmlObject('import QtQuick 2.6; Timer { property var first; Component.onCompleted: first = root.appLayer.window; property real low: 1; property int gone; interval: 10; running: true; repeat: true; '
    + 'onTriggered: { var l = root.appLayer, o = l.window ? l.opacity * l.contentOpacity : 0; low = Math.min(low, o); if (o < .99) gone += 1 } }', root); 1"""
SWITCHED = "(function (w) { var ok = root.appLayer.window !== w.first && w.low > .99; console.log('SEEN THROUGH', w.low, w.gone); w.stop(); w.destroy(); delete shell.layout.watch; return ok })(shell.layout.watch)"
TESTS = [
    ("menu-opens", FRESH, [{"key": G, "hold": HOLD}], f"shell.menuKey === '{G}'"),
    ("menu-edit", FRESH, [{"key": G, "hold": HOLD}, {"text": "Edit Home Screen"}], "shell.editing && !shell.menuKey"),
    ("edit-done", "1", [{"text": "Done"}], "!shell.editing"),
    (
        "menu-remove",
        FRESH,
        [{"key": G, "hold": HOLD}, {"text": "Remove from Home"}],
        f"JSON.stringify(shell.layout.pages).indexOf('{G}') < 0",
    ),
    (
        "menu-in-search",
        FRESH + "; shell.searching = true",
        [{"text": "Clock", "hold": HOLD}, {"text": "Remove from Home"}],
        "JSON.stringify(shell.layout.folders).indexOf('clock') < 0",
    ),
    (
        "menu-add-back",
        FRESH + "; shell.searching = true",
        [{"text": "Clock", "hold": HOLD}, {"text": "Add to Home"}],
        "JSON.stringify(shell.layout.pages).indexOf('clock') > 0",
    ),
    (
        "edit-minus",
        FRESH + "; shell.editing = true",
        ["minus"],
        f"JSON.stringify(shell.layout.pages).indexOf('{S}') < 0",
    ),
    ("edit-themes", FRESH + "; shell.editing = true", [{"text": "Themes"}], "shell.theming"),
    ("search", FRESH, [{"text": "Search"}], "shell.searching"),
    ("pull-nothing", FRESH, [(190, 250, 190, 480, 200, 30), "wait 400"], "!shell.searching && !shell.editing"),
    ("folder", FRESH, [{"key": "f1"}], "shell.openFolder === 'f1'"),
    ("weather", FRESH, [{"has": "worded"}], "shell.weatherOpen"),
    ("weather-no-city", FRESH + "; sky('')", [{"has": "worded"}], "shell.weatherOpen"),
    ("pages", FRESH, [(330, 300, 60, 300, 150, 30)], "shell.page === 1"),
    # a row of two: the arrow shows Jolla's app below ours, and puts it away
    (
        "original-opens",
        looks.FIND + FRESH + "; find(shell, 'snapMode').currentIndex = shell.pageCount; 1",
        [{"has": "more"}, "wait 400"],
        SHOWN,
    ),
    ("original-closes", "1", [{"has": "more"}, "wait 400"], "!" + SHOWN),
    # the music of the lock screen and of the quick controls: only while there is some
    ("music-stopped", FRESH + "; lock(); " + PLAYER, ["wait 1200"], HEARD % "false,false"),
    ("music-paused", "shell.layout.music.playbackStatus = 2; 1", ["wait 1200"], HEARD % "true,true"),
    ("music-gone", "shell.layout.music.destroy(); delete shell.layout.music; 1", ["wait 1200"], HEARD % "false,false"),
    *[
        ("shadows-" + v, FRESH + f"; look.shadows.value = '{v}'; 1", ["wait 300"], DARK % o)
        for v, o in (("off", 0), ("strong", 0.9), ("slight", 0.5))
    ],
    # on and off again: the first touch may find either
    (
        "rotation-lock",
        FRESH + "; root.topMenuLayer.show(); root.pullRight = true; shell.layout.was = " + LOCKED,
        ["wait 900", (57, 360, 57, 360, 0, 60), "wait 600"],
        f"shell.layout.was !== {LOCKED}",
    ),
    (
        "rotation-lock-back",
        "shell.layout.was = " + LOCKED,
        ["wait 300", (57, 360, 57, 360, 0, 60), "wait 600"],
        f"shell.layout.was !== {LOCKED} && (delete shell.layout.was, root.topMenuLayer.hide(), true)",
    ),
    ("app-starts", FRESH, ["app"], "!root.homeActive"),
    # an app with several windows (private tabs): one takes the place of the other, the home screen must not show in between
    ("second-window", WATCH, ["in app: " + WINDOW % "teal", "wait 2000"], SWITCHED),
    ("third-window", WATCH, ["in app: " + WINDOW % "navy", "wait 2000"], SWITCHED),
    (
        "second-window-back",
        WATCH,
        ["in app: ruler.children[ruler.children.length - 2].own.raise(); 1", "wait 2000"],
        SWITCHED,
    ),
    # the calculator ends with its extra windows
    (
        "windows-gone",
        "1",
        [
            "in app: ruler.children[ruler.children.length - 1].destroy(); ruler.children[ruler.children.length - 2].destroy(); 1",
            "wait 2500",
            "app",
        ],
        "!root.homeActive",
    ),
    # short, quick, slanted and begun higher than the very edge, as a thumb does it
    ("app-swipe-home", "1", [(190, 815, 225, 763, 80, 0), "wait 1200"], "root.homeActive && !shell.cardsOpen"),
    ("home-swipe", FRESH, [(190, 822, 190, 600, 150, 30), "wait 600"], "shell.cardsOpen"),
    ("app-again", "1", [(190, 430, 190, 430, 0, 60), "wait 1500"], "!root.homeActive"),
    (
        "app-swipe-cards",
        "1",
        [(190, 822, 190, 520, 350, 450), "wait 1200"],
        "root.homeActive && shell.cardsOpen && " + PICTURED,
    ),
    ("card-opens", "1", [(190, 430, 190, 430, 0, 60), "wait 1500"], "!root.homeActive"),
    (
        "home-swipe-cards",
        "1",
        [(190, 822, 190, 420, 200, 30), "wait 1200", (190, 822, 190, 600, 150, 30), "wait 600"],
        "shell.cardsOpen && " + PICTURED,
    ),
    ("card-closes", "1", [(190, 430, 190, 120, 150, 30), "wait 2500"], "shell.switcher.count === 0"),
]


def ask(code):
    out = re.findall(r"REMOTE (.*)", bench.js([code], quiet=True))
    return json.loads(out[-1]) if out else None


def step(s):
    if s == "minus":
        x, y = ask(AT % json.dumps({"key": S}))
        return bench.run([f"tap {x - 31} {y - 37}"])  # the sign on the picture's corner
    if s == "app":
        return bench.main(["app", "jolla-calculator"])
    if isinstance(s, str) and s.startswith("in app: "):
        return bench.app_js("jolla-calculator", s[8:])
    if isinstance(s, str):
        return bench.js([s], quiet=True)
    if isinstance(s, tuple):
        return bench.run(["swipe " + " ".join(map(str, s))])
    at = ask(AT % json.dumps(s))
    if not isinstance(at, list):
        raise LookupError(f"{s}: {at}")  # noqa: TRY004    the answer says what was not found
    bench.run([f"tap {at[0]} {at[1]} {s.get('hold', 60)}"])


def main(only):
    bench.main(["start"])
    for n in range(25):  # it takes a while after the start until touches arrive
        ask(FRESH)
        step({"text": "Search"})
        if ask("shell.searching"):
            break
    print("touches arrive after", n + 1, "tries")
    bad = 0
    for name, before, steps, want in TESTS:
        if only and not any(o in name for o in only):
            continue
        try:
            ask(before)
            bench.js(["wait 900"], quiet=True)
            for s in steps:
                step(s)
                bench.js(["wait 350"], quiet=True)
            ok = ask(f"!!({want})") is True
            said = (
                "ok"
                if ok
                else "WRONG: "
                + json.dumps(
                    ask(
                        "[shell.menuKey, shell.editing, shell.searching, shell.theming, shell.openFolder, shell.cardsOpen, shell.weatherOpen, shell.page, shell.switcher.count, root.homeActive]"
                    )
                )
            )
        except LookupError as e:
            ok, said = False, f"WRONG: {e}"
        bad += not ok
        print(f"{name}: {said}", flush=True)
    print(
        bench.ssh(
            f"grep -E 'SEEN THROUGH|TypeError|ReferenceError|Unable to assign' {bench.R}/log | sort | uniq -c | sort -rn | head -12 | cut -c1-220"
        )
    )
    bench.main(["stop"])
    sys.exit(bool(bad))


if __name__ == "__main__":
    main(sys.argv[1:])
