"""Sharan's keyboard, tap by tap, in the window of the test's home screen: the open keyboard program (Maliit) with a home folder of its
own, whose settings name our keyboard, and the test program with a field to type in. On the phone without a phone (inside.py keyboard)
and on a real one (real.py keys). Where a key is, engine.js says, asked through node. What is typed is made up; what is asked of one
layout is asked of all of them."""

import json
import os
import re
import shutil
import statistics
import subprocess
import time
from pathlib import Path

HOME = Path(__file__).resolve().parent.parent
BOARD = HOME / "keyboard"
W, H, U = 1032, 2272, 1032 / 387
NOTCH = 66  # as deep as the cutout that the tests' settings name
SET = "/apps/phone-keyboard/"
LAYOUTS = "/sailfish/text_input/"

# engine.js, layouts.js, emojis.js and words.js as the keyboard has them, for one question each
NODE = r"""
const fs = require("fs"), vm = require("vm"), [dir, what, ...rest] = process.argv.slice(1)
const load = (name, more) => { const c = vm.createContext(Object.assign({}, more)); vm.runInContext(fs.readFileSync(dir + "/" + name, "utf8").replace(/^\.(pragma|import).*$/gm, ""), c); return c }
const E = load("engine.js"), L = load("layouts.js").all, D = load("emojis.js")
const board = (code, o) => E.keys(L[code], Object.assign({ w: 387, page: "letters" }, o))
if (what === "keys") console.log(JSON.stringify(board(rest[0], JSON.parse(rest[1]))))
if (what === "layouts") console.log(JSON.stringify(L))
if (what === "emoji") console.log(JSON.stringify({ groups: D.groups.map(g => g.list.split(" ")), skin: D.skin.split(" ") }))
if (what === "enabled") console.log(JSON.stringify(E.enabled(JSON.parse(rest[0]), L, rest[1])))
if (what === "wrong") {         // a word of the list and the same with one letter's neighbor in its place, which the list's layout corrects
    const out = [], found = [], [code, lists] = rest, keys = board(code, {}).keys
    const context = load("words.js", { WorkerScript: { sendMessage: m => out.push(m) },
        XMLHttpRequest: function () { this.open = (_, n) => { this.n = n }; this.send = () => { this.responseText = fs.readFileSync(n(this.n), "utf8") } } })
    const n = name => name.indexOf("fold") >= 0 ? dir + "/" + name : lists + "/" + name.split("/").pop()
    const ask = m => { out.length = 0; context.WorkerScript.onMessage(m); return out[0] }
    ask({ load: [L[code].words], own: [], keys: E.places(keys) })
    const row = L[code].rows[1], words = fs.readFileSync(dir + "/words/" + L[code].words + ".txt", "utf8").split("\n").slice(1, 4000).map(l => l.split(" ")[0])
    for (const w of words) {
        const at = w.split("").findIndex((c, i) => i > 1 && row.indexOf(c) >= 0 && row.indexOf(c) < row.length - 1)
        if (w.length < 7 || at < 0 || w !== w.toLowerCase() || !w.split("").every(c => [].concat(...L[code].rows).indexOf(c) >= 0)) continue
        const wrong = w.slice(0, at) + row[row.indexOf(w[at]) + 1] + w.slice(at + 1)
        if (ask({ word: wrong, before: [], question: 1 }).fix !== w || !ask({ word: "", before: [w], question: 1 }).words.length) continue
        found.push({ word: w, wrong, begins: ask({ word: w.slice(0, 4), before: [], question: 2 }).words.map(x => x.text) })
        if (found.length > 1) break
    }
    console.log(JSON.stringify(Object.assign(found[0], { other: found[1].wrong })))     // a word that was typed once counts as meant
}
"""


def node(*words):
    return json.loads(
        subprocess.run(
            ["node", "-e", NODE, str(BOARD), *map(str, words)], check=True, stdout=subprocess.PIPE, text=True
        ).stdout
    )


class Keys:
    """What the keyboard shows now, as far as the places of its keys depend on it, and a finger for them"""

    def __init__(self, p, out, finding, say):
        self.p, self.out, self.finding, self.say = p, out, finding, say
        self.code, self.codes, self.page, self.type, self.wide, self.secret = "en", ["en"], "letters", 0, False, False
        self.numbers, self.comma, self.app, self.seen, self.boards, self.checks = False, True, None, 0, {}, 0
        self.landscape = "full"  # Settings, In Landscape: full, split, float
        self.all = node("layouts")

    # ---------- where things are ----------

    def board(self):
        o = {
            "w": (H if self.wide else W) / U,
            "wide": self.wide,
            "page": self.page,
            "type": self.type,
            "numbers": self.numbers,
            "comma": self.comma,
            "globe": len(self.codes) > 1,
            "emoji": not self.secret,
            "pad": NOTCH / U if self.wide else 0,
            # the test turns the app by 90: the cutout at its left
            "split": [NOTCH / U + 13, 13] if self.split() else None,
        }
        key = self.code + json.dumps(o)
        if key not in self.boards:
            self.boards[key] = node("keys", self.code, json.dumps(o))
        return self.boards[key]

    def bar(self):
        return 0 if self.type in (1, 2) else round((46 if self.wide else 44) * U)

    def split(self):
        return self.wide and self.type not in (1, 2) and self.landscape != "full"

    def top(self):
        """Where the keys begin: below the words, or inside the halves' cards"""
        return round((16 if self.landscape == "float" else 6) * U) if self.split() else self.bar()

    def lifted(self):
        """How far the floating halves are above the edge, as long as nobody moved them"""
        return round(60 * U) if self.split() and self.landscape == "float" else 0

    def high(self):
        under = round(6 * U) + self.lifted() if self.lifted() else round((4 if self.wide else 38) * U)
        return self.top() + round(self.board()["height"] * U) + under

    def screen(self, x, y):
        """A place of the keyboard, in units from the upper left corner of its keys, as a part of the screen"""
        x, y = x * U, (W if self.wide else H) - self.high() + self.top() + y * U
        return ((W - y) / W, x / H) if self.wide else (x / W, y / H)

    def key(self, what):
        """By its letter, by what it is (shift, back, space, enter, globe, emoji), or by the page it leads to"""
        for k in self.board()["keys"]:
            if what in ((k["kind"] == "char" and k["text"]), (k["kind"] != "char" and k["kind"]), k.get("to")):
                return k
        raise LookupError(f"no key {what!r} on {self.code} {self.page}")

    def at(self, what, dx=0.0):
        k = self.key(what) if isinstance(what, str) else what
        return self.screen(k["fx"] + k["fw"] / 2 + dx, k["y"] + k["h"] / 2)

    # ---------- the finger ----------

    def tap(self, what, wait=0.12, **more):
        self.p.tap(*self.at(what), wait_for=wait, **more)
        k = self.key(what) if isinstance(what, str) else what
        if k.get("to"):
            self.page = k["to"]

    def taps(self, keys, wait=0.12):
        for key in keys:
            self.tap(key, wait)
        time.sleep(0.3)

    def listed(self, row):
        """A row of the list of layouts that the held globe opens, in units from the globe's middle"""
        rows = len(self.codes)
        high = min(48, (self.bar() / U + self.key("globe")["y"] - 6) / rows)
        return 30 - self.key("globe")["fw"] / 2, -(rows - row - 0.5) * high - 3 - self.key("globe")["h"] / 2

    def typed(self, text, wait=0.12):
        for c in text:
            if c == " ":
                self.tap("space", wait)
                self.page = "letters"
            else:
                self.tap(c, wait)
        time.sleep(0.3)

    def slide(self, what, dx=0.0, dy=0.0, ms=1500, hold=200, start=0.0):
        """From a key so far, in units; slowly, so that a held key opens on the way"""
        k = self.key(what)
        x, y = k["fx"] + k["fw"] / 2 + start, k["y"] + k["h"] / 2
        self.p.swipe(*self.screen(x, y), *self.screen(x + dx, y + dy), ms=ms, hold=hold, wait_for=0.4)

    def offer(self, n, **more):
        x, y = (n + 0.5) / 3 * (H if self.wide else W) / U, -self.bar() / U / 2
        self.p.tap(*self.screen(x, y), wait_for=0.4, **more)

    # ---------- what came of it ----------

    def text(self):
        said = self.p.said()
        at = said.rfind("APP text ", self.seen)
        return json.JSONDecoder().raw_decode(said, at + 9)[0] if at >= 0 else ""

    def shown(self):
        return float(self.p.ask("keyboard"))

    def want(self, what, text, seconds=4.0):
        end = time.time() + seconds
        while (got := self.text()) != text and time.time() < end:
            time.sleep(0.1)
        self.say(f"{what}: {'ok' if got == text else f'NO, {got!r} and not {text!r}'}")
        self.checks += 1
        if got != text:
            self.finding("keyboard", what)
        return got == text

    def true(self, what, fact, seconds=4.0):
        end = time.time() + seconds
        while not (good := fact()) and time.time() < end:
            time.sleep(0.1)
        self.say(f"{what}: {'ok' if good else 'NO'}")
        self.checks += 1
        if not good:
            self.finding("keyboard", what)
        return good

    def shot(self, name):
        time.sleep(0.5)
        if not self.p.test.shot(f"{self.out}/{name}.png", timeout=60):
            self.finding("keyboard", f"no picture {name}")

    # ---------- the field ----------

    def field(self, kind="plain", turned=False, **more):
        """A new test program with a field of this kind in front; the one before ends"""
        self.close()
        self.seen = len(self.p.said())
        self.type = {"number": 1, "phone": 2, "email": 3, "url": 4}.get(kind, 0)
        self.secret, self.wide, self.page = kind == "hidden", turned, "letters"
        title = more.pop("title", "Notes")
        options = {"field": kind, **more}
        self.app = self.p.start(
            [
                self.p.stranger,
                "--title",
                title,
                *(["--turned"] if turned else []),
                *[w for k, v in options.items() for w in ("--" + k, str(v))],
            ],
            nested=True,
        )
        self.true(
            f"a field ({kind}{', turned' if turned else ''}): the keyboard comes, as high as its keys",
            lambda: abs(self.shown() - self.high() + self.lifted()) < 2,
            20,
        )
        time.sleep(0.5)

    def close(self):
        if self.app and self.app.poll() is None:
            self.app.stop() if hasattr(self.app, "stop") else self.app.terminate()
            self.app.wait(10)
            time.sleep(0.8)
        self.app = None

    def set(self, key, value):
        self.p.set(key, value)
        time.sleep(0.4)

    def layouts(self, codes, active=None):
        """As Settings writes them: the list, and after a moment which one is used"""
        self.set(LAYOUTS + "enabled_layouts", "[" + ", ".join(f"'{c}.qml'" for c in codes) + "]")
        time.sleep(0.8)
        self.set(LAYOUTS + "active_layout", f"'{active or codes[0]}.qml'")
        self.codes, self.code = list(codes), active or codes[0]


def run(p, server, out, finding, say, parts=(), lists=None, real=False):
    """server: starts the keyboard program anew, with the settings that its home folder has now"""
    k = Keys(p, out, finding, say)
    began = time.time()
    server()
    say(f"METRIC keyboard program start ms={(time.time() - began) * 1000:.0f}")
    todo = [
        part
        for part in (*PARTS, *ONLY_ON_REQUEST)
        if (part.__name__ in parts if parts else part not in ONLY_ON_REQUEST) and not (real and part in ONLY_VIRTUAL)
    ]
    for part in todo:
        t, before = time.time(), k.checks
        try:
            if part in (fallback, switch):
                part(k, p, server)
            elif part is words:
                part(k, p, lists)
            else:
                part(k, p)
        except Exception as e:  # noqa: BLE001    whatever it was is a finding, and the next part begins anew
            finding("keyboard", f"{part.__name__}: {type(e).__name__}: {e}")
        say(f"{part.__name__}: {k.checks - before} checks, {time.time() - t:.0f} s")
    k.close()
    say(f"keyboard: {k.checks} checks")


def letters(k, p):
    """Letters, Shift, Backspace, Enter, the full stop of two spaces; how long a letter takes"""
    k.layouts(["en"])
    k.field("free")
    k.shot("letters")
    k.typed("blafe")
    k.want("a sentence begins with a capital", "Blafe")
    k.typed(" tumbo")
    k.want("a space and a word", "Blafe tumbo")
    k.tap("back")
    k.tap("back")
    k.want("Backspace twice", "Blafe tum")
    k.tap("shift")
    k.shot("shift")
    k.typed("qz")
    k.want("Shift is for one letter", "Blafe tumQz")
    k.tap("shift", 0)
    k.tap("shift", 0.3)
    k.shot("shift-stays")
    k.typed("ab")
    k.tap("shift")
    k.typed("c")
    k.want("Shift twice stays until the next Shift", "Blafe tumQzABc")
    k.tap("enter")
    k.typed("zo")
    k.want("Enter, and a new line begins with a capital", "Blafe tumQzABc\nZo")
    k.tap("space", 0.05)
    k.tap("space", 0.5)
    k.want("two spaces are a full stop", "Blafe tumQzABc\nZo. ")
    k.typed("m")
    k.want("and the next sentence begins", "Blafe tumQzABc\nZo. M")
    k.tap("back", hold=1600)
    k.true("a held Backspace goes on", lambda: len(k.text()) < 12)
    k.field("plain")
    k.typed("ab")
    k.want("a field without capitals", "ab")
    times, have = [], "ab"
    for c in "qwertyuiopasdfghjklz":  # from the finger going up to the letter standing in the app's field
        p.test.swipe(*k.at(c), *k.at(c), 40, 0)
        while p.test.busy():
            pass
        t, have = time.time(), have + c
        while k.text() != have and time.time() - t < 3:
            pass
        times.append((time.time() - t) * 1000)
    t = time.time()
    k.text()
    k.say(f"METRIC key to text ms={statistics.median(times):.0f}")
    k.say(f"METRIC key to text, longest ms={max(times):.0f}")
    k.say(f"METRIC of which asking ms={(time.time() - t) * 1000:.0f}")
    k.want("twenty letters one after another", have)


def signs(k, p):
    """Both pages of signs, and what a held key offers"""
    k.layouts(["en"])
    k.field("plain")
    k.tap("signs")
    k.shot("signs")
    k.typed("1@")
    k.tap("more")
    k.shot("signs-more")
    k.typed("[=")
    k.tap("signs")
    k.typed("7")
    k.tap("letters")
    k.typed("a")
    k.want("signs of both pages, and back to the letters", "1@[=7a")
    key = next(x for x in k.board()["keys"] if x["kind"] == "char" and len(x["more"]) > 2 and 100 < x["fx"] < 250)
    more, fx, fw = key["more"], key["fx"], key["fw"]
    k.p.tap(*k.at(key), hold=700, wait_for=0.3)
    k.want("a held key, let go where it was: its own letter", "1@[=7a" + key["text"])
    # the row of what it offers stands so that its own letter is above the key, as far as the screen lets it
    left = max(3, min(387 - len(more) * 38 - 9, fx + (fw - 38) / 2 - 3 - more.index(key["text"]) * 38))
    other = more[max(0, min(len(more) - 1, int((fx + fw + 6 - left - 3) // 38)))]
    k.slide(key["text"], fw + 2, start=4 - fw / 2, hold=500)
    k.want(f"slid one further: the next of its letters ({other})", "1@[=7a" + key["text"] + other)
    dot = k.key(k.all[k.code]["dot"][0])
    p.test.swipe(*k.at(dot), *k.at(dot), 40, 2500)
    time.sleep(1.2)
    k.shot("held")
    while p.test.busy():
        time.sleep(0.05)
    k.tap("space", 0.3)
    k.typed("a")
    k.tap("space", 0.05)
    k.tap("space", 0.5)
    k.typed("b")
    k.want("a held full stop shows its signs; no capitals in this field", "1@[=7a" + key["text"] + other + ". a. b")


def pads(k, p):
    """Fields for numbers, phone numbers, addresses, and one that hides what is typed"""
    k.field("number")
    k.shot("number")
    k.typed("12.0")
    k.tap("back")
    k.typed("9")
    k.want("a number", "12.9")
    k.true("a number: sixteen keys", lambda: len(k.board()["keys"]) == 16)
    k.field("phone")
    k.shot("phone")
    k.typed("+358#*0")
    k.want("a phone number", "+358#*0")
    k.field("email")
    k.shot("email")
    k.typed("zo@ba.q")
    k.want("an email address, with its own key", "zo@ba.q")
    k.field("url")
    k.typed("zo.ba/q")
    k.want("a web address, with its own key", "zo.ba/q")
    k.tap("enter")
    k.true("Enter is told to the field", lambda: "APP enter" in p.said()[k.seen :])
    k.field("hidden")
    k.shot("hidden")
    k.typed("ab")
    k.tap("signs")
    k.typed("1")
    k.want("a hidden text: no capitals, no emoji key", "ab1")


def layouts(k, p):
    """The globe, the list on the held globe, and every layout there is: its first and last letters arrive"""
    every = sorted(k.all)
    four = next(c for c in every if len(k.all[c]["rows"]) == 4)
    plain = next(c for c in every if k.all[c].get("upper") is False)
    k.layouts(["en", four, plain])
    k.field("plain")
    k.shot("globe")
    k.tap("globe", 0.6)
    k.code = four
    first = k.all[four]["rows"][0][0]
    k.taps([first])
    k.want("the globe: the next layout", first)
    k.shot("layout-four-rows")
    k.slide("globe", *k.listed(2), ms=1400, hold=300)
    k.code = plain
    k.taps([k.all[plain]["rows"][0][0]])
    k.want("the held globe, slid to a row of its list: that layout", first + k.all[plain]["rows"][0][0])
    k.shot("layout-without-capitals")
    k.p.tap(*k.at("globe"), hold=900, wait_for=0.5)
    k.shot("layout-list")
    globe, (x, y) = k.key("globe"), k.listed(0)
    k.p.tap(*k.screen(globe["fx"] + globe["fw"] / 2 + x, globe["y"] + globe["h"] / 2 + y), wait_for=0.6)
    k.code = "en"
    k.typed("q")
    k.want("held and let go, the list stays: a tap on a row takes it", first + k.all[plain]["rows"][0][0] + "q")
    written = ["en", "nothing-like-this", every[0].upper().replace("-", "_")]
    k.layouts(written)
    k.codes = node("enabled", json.dumps([c + ".qml" for c in written]), "")
    k.true("what there is not is left out", lambda: k.codes == list(dict.fromkeys(["en", every[0]])))
    k.typed("w")
    k.true("and the keyboard still types", lambda: k.text().endswith("qw"))
    k.field("plain")
    have = ""
    for code in every:
        k.layouts([code])
        rows = k.all[code]["rows"]
        k.true(f"{code} ({k.all[code]['name']}): as high as its rows", lambda: abs(k.shown() - k.high()) < 2)
        ends = [x for r in rows for x in (r[0], r[-1])]
        k.taps(ends)
        have += "".join(ends)
        if k.all[code].get("upper") is not False:
            k.tap("shift")
            k.tap(rows[1][1])
            have += (k.all[code].get("upper") or [[x.upper() for x in r] for r in rows])[1][1]
        k.want(f"{code}: the ends of its rows, and a letter with Shift", have)
        k.shot(f"layout-{code}")
    k.layouts(["en"])


def turned(k, p):
    """An app that lies on its side: the keyboard is at its lower edge, which is the left one of the screen, beside the cutout"""
    k.layouts(["en"])
    k.field("free", turned=True)
    k.typed("zo ba")
    k.want("turned: letters and the space bar", "Zo ba")
    k.shot("turned")
    k.tap("signs")
    k.typed("12")
    k.tap("letters")
    k.want("turned: signs", "Zo ba12")
    k.tap("emoji", 1.2)
    k.shot("turned-emoji")
    k.field("number", turned=True)
    k.typed("45")
    k.want("turned: a number", "45")
    k.shot("turned-number")


def landscape(k, p):
    """On its side, Split and Floating Halves (Settings, In Landscape): both halves type, the words sit between them, nothing
    between the halves types but reaches the app, and the emoji take the whole width"""
    k.layouts(["en"])
    for way in ("split", "float"):
        k.set(SET + "landscape", f"'{way}'")
        k.landscape = way
        k.field("free", turned=True)
        k.typed("zo ba")
        right = [x for x in k.board()["keys"] if x["kind"] == "space"][1]
        k.tap(right)
        k.typed("hy")
        # between the halves, above the words and below the field: the app's page, which counts the tap
        b, taps = k.board(), p.said().count("APP tap ")
        p.tap(
            *k.screen((b["halves"][0] + b["half"] + b["halves"][1]) / 2, b["height"] - k.bar() / U - 15), wait_for=0.4
        )
        k.true(
            f"{way}: a tap between the halves reaches the app beneath",
            lambda taps=taps: p.said().count("APP tap ") > taps,
        )
        k.want(f"{way}: the letters of both halves and their space bars, and nothing between them", "Zo ba hy")
        k.shot(f"turned-{way}")
        k.tap("signs")
        k.typed("19")
        k.tap("letters")
        k.want(f"{way}: signs", "Zo ba hy19")
        k.tap("emoji", 1.2)
        k.shot(f"turned-{way}-emoji")
    k.set(SET + "landscape", "'full'")
    k.landscape = "full"
    k.close()


def words(k, p, lists):
    """The bar of words: what completes, what comes next, what was learned and is forgotten again, and the correction on the space bar"""
    k.layouts(["en"])
    made = node("wrong", "en", lists)
    word, wrong = made["word"], made["wrong"]
    k.field("words")
    began = time.time()
    k.typed(word[:4])
    while k.text() == word[:4] and time.time() - began < 30:  # the list is read when the first word is asked for
        k.offer(1)
    k.say(f"METRIC first word after ms={(time.time() - began) * 1000:.0f}")
    k.true(f"an offer completes what is typed ({made['begins'][1:2]})", lambda: k.text() == made["begins"][1] + " ")
    have = k.text()
    k.typed(",")
    k.want("a comma takes the place of the space after an offered word", have[:-1] + ", ")
    k.typed(word[:4])
    k.shot("words")
    k.offer(0)
    k.want("the first offer is what was typed", have[:-1] + ", " + word[:4] + " ")
    k.field("words")
    k.typed(word + " ")
    time.sleep(0.6)
    k.shot("words-next")
    k.offer(0)
    k.true(
        "after a word the bar offers what may come next",
        lambda: len(k.text()) > len(word) + 2 and k.text().endswith(" "),
    )
    k.field("words")
    for _ in range(3):
        k.typed("zorbik ")
    k.typed("zorb")
    k.offer(1)
    k.want("a word typed three times is offered", "zorbik zorbik zorbik zorbik ")
    k.typed("zorb")
    k.offer(1, hold=900)
    k.shot("words-remove")
    k.offer(1)
    time.sleep(0.5)
    k.offer(1)
    k.true("held and tapped again, it is forgotten", lambda: not k.text().endswith("zorbik "))
    k.field("words")
    k.typed(made["other"] + " ")
    k.want("the space bar corrects nothing unless it is switched on", made["other"] + " ")
    k.set(SET + "correct", "true")
    k.field("words")
    k.typed(wrong)
    k.shot("words-correct")
    k.typed(" ")
    k.want(f"switched on, it does ({wrong}: {word})", word + " ")
    k.tap("back")
    k.want("and Backspace takes the correction back", wrong + " ")
    k.typed(word + " zorbik ")
    k.want("a right word and an unknown one stay", wrong + " " + word + " zorbik ")
    k.set(SET + "correct", "false")
    k.field("hidden")
    for _ in range(3):
        k.typed("grufty ")
    k.field("words")
    k.typed("gruf")
    k.offer(1)
    k.true("what was typed into a hidden field is not learned", lambda: "grufty" not in k.text())
    k.field("words")
    k.layouts(["bg", "en"], "bg")  # while the keyboard is shown: its list comes with it
    made = node("wrong", "bg", lists)
    k.typed(made["word"][:4])
    began = time.time()
    while k.text() == made["word"][:4] and time.time() - began < 30:
        k.offer(1)
    k.true(
        f"a layout chosen while typing brings its own list ({made['begins'][1:2]})",
        lambda: k.text() == made["begins"][1] + " ",
    )


def emoji(k, p):
    """The panel, a held emoji's skin colors, the search by name"""
    groups = node("emoji")
    k.layouts(["en"])
    k.field("plain")
    k.typed("a")
    k.tap("emoji", 1.5)
    k.shot("emoji")
    head, cell, across = 35, 46, (387 - 16) // 46
    spot = lambda n, dx=0.0: k.screen(
        8 + (n % across + 0.5) * (387 - 16) / across + dx, -k.bar() / U + head + (n // across + 0.5) * cell
    )
    foot = lambda x: k.screen(x, -k.bar() / U + k.high() / U - 24 - 25)
    tabs, tone = (387 - 8 - 104) / 9, "[\U0001f3fb-\U0001f3ff]"
    first, third = groups["groups"][0][1], groups["groups"][2][0]
    p.tap(*spot(1), wait_for=0.4)
    k.want("nothing used yet: the first group, and a tap types", "a" + first)
    p.tap(*foot(387 - 4 - 26), wait_for=0.4)
    k.want("Backspace in the panel takes a whole emoji", "a")
    p.tap(*foot(4 + 52 + tabs * 3.5), wait_for=1.0)
    k.shot("emoji-group")
    p.tap(*spot(0), wait_for=0.4)
    k.want("another group", "a" + third)
    p.tap(*foot(4 + 52 + tabs * 0.5), wait_for=1.0)
    k.shot("emoji-recent")
    p.tap(*spot(0), wait_for=0.4)
    k.want("Recently Used: the last one first", "a" + third * 2)
    # the search, for one that comes in skin colors
    names = [l.split(" ") for l in (BOARD / "emoji/names-en.txt").read_text(encoding="utf-8").splitlines()[1:]]
    hand = next(l for l in names if l[0].replace("\ufe0f", "") + "\U0001f3fb" in groups["skin"])
    p.tap(*k.screen(387 - 26, -k.bar() / U + head / 2), wait_for=1.0)
    k.typed(" ".join(hand[1:3]))
    k.shot("emoji-search")
    p.tap(*k.screen(11 + 19 + 8 + 130 + 23, -k.bar() / U / 2), wait_for=0.5)
    have = "a" + third * 2 + hand[0]
    k.want(f"the search by name ({' '.join(hand[1:3])})", have)
    p.tap(*k.screen(387 - 26, -k.bar() / U / 2), wait_for=0.6)
    k.typed("b")
    k.want("the search is closed, the letters are for the field again", have + "b")
    k.tap("emoji", 1.2)
    p.swipe(*spot(0), *spot(0, cell), ms=1500, hold=300, wait_for=0.4)
    k.true(
        "a held emoji shows its skin colors: the one under the finger is typed",
        lambda: re.fullmatch(re.escape(have + "b" + hand[0][0]) + tone + ".*", k.text()),
    )
    have = k.text()
    p.test.swipe(*spot(0), *spot(0), 40, 2500)
    time.sleep(1.2)
    k.shot("emoji-skin")
    while p.test.busy():
        time.sleep(0.05)
    time.sleep(0.3)
    k.true(
        "let go where it was: as it is",
        lambda: k.text().startswith(have + hand[0][0]) and not re.search(tone, k.text()[len(have) :]),
    )
    have = k.text()
    p.tap(*foot(4 + 26), wait_for=0.6)
    k.typed("c")
    k.want("ABC goes back to the letters", have + "c")


def cursor(k, p):
    """The space bar moves the cursor; a slide on Backspace takes whole words"""
    k.layouts(["en"])
    k.field("plain")
    k.typed("abcdef")
    k.slide("space", -(9 * 3 + 4), ms=500, hold=100)
    k.typed("x")
    k.want("slid to the left on the space bar: three letters back", "abcxdef")
    k.slide("space", 9 * 2 + 4, ms=500, hold=100)
    k.typed("y")
    k.want("and to the right: two letters on", "abcxdeyf")
    k.field("plain")
    k.typed("blafe tumbo quiff")
    k.slide("back", -(10 + 26 + 13), ms=600, hold=100)
    k.want("slid to the left on Backspace: two words go, the letter that the touch took is back first", "blafe ")
    k.typed("zo")
    k.want("and typing goes on", "blafe zo")


def settings(k, p):
    """What Settings switches: the row of numbers, the comma, the themes"""
    k.layouts(["en"])
    k.set(SET + "numbers", "true")
    k.numbers = True
    k.field("plain")
    k.shot("numbers")
    k.typed("a5b0")
    k.want("a row of numbers above the letters", "a5b0")
    k.tap("signs")
    k.typed("[")
    k.tap("letters")
    k.want("then the signs' first row is the other signs", "a5b0[")
    k.set(SET + "numbers", "false")
    k.numbers = False
    k.set(SET + "comma", "false")
    k.comma = False
    k.field("plain")
    k.shot("no-comma")
    k.typed("a.b c")
    k.want("without the comma key", "a.b c")
    k.set(SET + "comma", "true")
    k.comma = True
    k.field("free")
    k.typed("zo")
    for theme in ("github-light", "glass", "gruvbox-dark", "tokyo-night"):
        k.set("/apps/phone-home/theme", f"'{theme}'")
        k.shot(f"theme-{theme}")
    k.want("the home screen's themes", "Zo")


def close(k, p):
    """Away with a swipe down, back with a tap on the field, away with its app"""
    k.layouts(["en"])
    k.field("plain")
    top = k.key("t")
    p.swipe(*k.at(top), *k.screen(top["fx"] + 20, top["y"] + 130), ms=150, wait_for=1.0)
    k.true("a swipe down over the keys: the keyboard goes", lambda: k.shown() == 0)
    k.shot("closed")
    times = []
    for _ in range(3):
        t = time.time()
        p.test.swipe(0.5, 0.125, 0.5, 0.125, 40, 0)
        while k.shown() == 0 and time.time() - t < 5:
            pass
        times.append((time.time() - t) * 1000)
        k.true("a tap on the field: it is back", lambda: abs(k.shown() - k.high()) < 2)
        time.sleep(0.6)
        p.swipe(*k.at(top), *k.screen(top["fx"] + 20, top["y"] + 130), ms=150, wait_for=1.0)
        k.true("and away again", lambda: k.shown() == 0)
    k.say(f"METRIC keyboard opens ms={statistics.median(times):.0f}")
    p.tap(0.5, 0.125, wait_for=1.0)
    k.typed("ab")
    k.want("it still types", "ab")
    p.home()
    k.true("at home there is no keyboard", lambda: k.shown() == 0)


def paste(k, p):
    """The key that pastes: the app does it, the keyboard never sees what was copied"""
    k.layouts(["en"])
    k.field("plain", copied="Made Up 42")
    time.sleep(1)
    k.shot("paste")
    p.tap(*k.screen(23, -k.bar() / U / 2), wait_for=0.5)
    k.want("what was copied is pasted", "Made Up 42")


def switch(k, p, server):
    """The command that switches the keyboard, as the phone's user with a home folder of its own: what it writes into the keyboard
    program's settings is what that program ran with in all the parts before, and off leaves nothing of it"""
    home = Path("/tmp/switch")
    shutil.rmtree(home, ignore_errors=True)
    home.mkdir()
    os.chown(home, 1000, 1000)
    conf, ran = home / ".config/maliit.org/server.conf", (p.run / "home/.config/maliit.org/server.conf").read_text()
    command = lambda *words: subprocess.run(
        [
            "chroot",
            "--userspec=1000:1000",
            "/sdk/i486",
            f"/w/home/build/i486-{p.kind}/bin/sharan-home",
            "keyboard",
            *words,
        ],
        check=False,
        env={"HOME": str(home), "PATH": "/usr/bin:/bin"},
        stdout=subprocess.PIPE,
        text=True,
    )
    k.true("status says off", lambda: command("status").stdout.strip() == "off")
    k.true("on", lambda: command("on").returncode == 0)
    k.true(
        "on: the folder, the one keyboard in it, and that it is the one",
        lambda: sorted(conf.read_text().split()) == sorted(ran.split()),
    )
    k.true("status says on", lambda: command("status").stdout.strip() == "on")
    conf.write_text(conf.read_text() + "\n[other]\nkept=1\n")
    k.true("off", lambda: command("off").returncode == 0)
    k.true(
        "off: nothing of it is left, and what else stood there stays",
        lambda: "paths" not in (left := conf.read_text()) and "onscreen" not in left and "kept=1" in left,
    )
    said = lambda: (home / ".config/maliit.org/sharan-keyboard-off").exists()  # "on" for the home screen asks this
    k.true("off is remembered, and on forgets it", lambda: said() and command("on").returncode == 0 and not said())
    whole = subprocess.run(
        command("status").args[:-2] + ["status"],
        check=False,
        env={"HOME": str(home)},
        stdout=subprocess.PIPE,
        text=True,
    )
    k.true(
        "the home screen's status names the keyboard's too",
        lambda: whole.stdout.split("\n")[:2] == ["off", "keyboard on"],
    )
    command("off")
    k.true("a word that is no command: an error", lambda: command("sideways").returncode == 2)
    k.true(
        "as root: no",
        lambda: (
            subprocess.run(
                ["chroot", "/sdk/i486", f"/w/home/build/i486-{p.kind}/bin/sharan-home", "keyboard", "on"],
                check=False,
                env={"HOME": str(home)},
            ).returncode
            == 1
        ),
    )


def fallback(k, p, server):
    """Our keyboard cannot be made: the keyboard that lies where the phone's own one lies is there instead. Here that is a made-up one."""
    conf = p.run / "home/.config/maliit.org/server.conf"
    text = conf.read_text()
    broken, own = p.run / "broken", Path("/sdk/i486/usr/lib64/maliit/plugins")
    alone = lambda: [f.name for f in (BOARD / "plugin").iterdir()] == ["sharan-keyboard.qml"]
    k.true("our keyboard is alone in its folder: the keyboard program makes a keyboard of every file there", alone, 0)
    (broken / "plugin").mkdir(parents=True)
    for name in ("plugin/sharan-keyboard.qml", "Other.qml"):
        (broken / name).write_bytes((BOARD / name).read_bytes())
    own.mkdir(parents=True, exist_ok=True)
    (own / "stand-in.qml").write_text(
        "import QtQuick 2.6\nimport com.meego.maliitquick 1.0\n"
        "Rectangle {\n    property QtObject im: MInputMethodQuick\n    width: im.screenWidth; height: im.screenHeight; color: 'transparent'\n"
        "    Rectangle { y: parent.height - 600; width: parent.width; height: 600; color: '#804000'\n"
        "        MouseArea { width: parent.width; height: 600; onClicked: im.sendCommit('stand-in') } }\n"
        "    Component.onCompleted: { console.log('STAND-IN'); im.setScreenRegion(Qt.rect(0, height - 600, width, 600)) }\n}\n"
    )
    try:
        server()  # with another keyboard where the phone's own one lies, as on every phone
        before = len(p.said())
        k.field()
        time.sleep(1)
        k.true("ours can be made: the other one is not even begun", lambda: "STAND-IN" not in p.said()[before:], 0)
        conf.write_text(re.sub(r"(?m)^paths=.*$", f"paths={broken}/plugin", text))
        server()
        k.close()
        k.seen = len(p.said())
        k.app = p.start([p.stranger, "--title", "Notes", "--field", "plain"], nested=True)
        k.true("the other keyboard comes", lambda: k.shown() == 600, 20)
        p.tap(0.5, 0.9, wait_for=0.5)
        k.want("and types", "stand-in")
        k.shot("fallback")
    finally:
        conf.write_text(text)
        (own / "stand-in.qml").unlink()
        k.close()
        server()


def showcase(k, p):
    """The three pictures of the site: a search, emoji that were entered, Bulgarian. Only on request: check.py keyboard showcase"""

    def warm(first):  # the list of words is read when the first word is asked for
        k.field("words")
        k.typed(first)
        began = time.time()
        while k.text() == first and time.time() - began < 180:
            k.offer(1)
        k.say(f"showcase: the list of {k.code} after {time.time() - began:.0f} s, {first!r} became {k.text()!r}")

    k.layouts(["en"])
    warm("hell")
    k.field("words", title="Search")
    k.typed("youtube sailfish os revi")
    time.sleep(1.5)
    k.shot("showcase-search")
    k.layouts(["en"])
    k.field("words", title="Messages")
    k.typed("see you at the lake ")
    k.tap("emoji", 1.5)
    head, cell, across = 35, 46, (387 - 16) // 46
    spot = lambda n: k.screen(
        8 + (n % across + 0.5) * (387 - 16) / across, -k.bar() / U + head + (n // across + 0.5) * cell
    )
    for n in (11, 3, 19):
        p.tap(*spot(n), wait_for=0.5)
    k.say(f"showcase text: {k.text()!r}")
    k.shot("showcase-emoji")
    k.layouts(["bg", "en"], "bg")
    warm("здра")
    k.field("words", title="Messages")
    k.typed("добро утр")
    time.sleep(1.5)
    k.shot("showcase-bulgarian")


PARTS = (
    letters,
    signs,
    pads,
    turned,
    landscape,
    words,
    emoji,
    cursor,
    settings,
    close,
    paste,
    switch,
    fallback,
    layouts,
)
ONLY_ON_REQUEST = (showcase,)
ONLY_VIRTUAL = (
    paste,
    switch,
    fallback,
)  # what was copied on a real phone is nobody's business, its own settings stay as they are, and real.py has a fallback of its own
