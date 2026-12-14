"""The same story on a real phone: see ../on_phone.py. This part runs in the container. The home screen runs on the phone in a window of its
own, cut off from the phone: its own buses, settings, home folder, and made-up apps. The services it asks are fake.py's, over a tunnel.
What is to be done on the phone is written to stdout, for a shell that is there; its answers come back through stdin."""

import os
import shlex
import subprocess
import sys
import time
import traceback
from pathlib import Path
from typing import ClassVar

import dbus

sys.path.insert(0, str(Path(__file__).resolve().parent))
import keys
import story
import today

import phone as virtual

BUS = f"tcp:host=127.0.0.1,port={sys.argv[1]}"
AT = "/home/defaultuser/home-test"
buffer = b""


def say(*words):
    print(*words, file=sys.stderr, flush=True)


def there(command):
    """What the command says on the phone"""
    global buffer
    os.write(1, f"{{ {command}\n}} 2>&1; echo; echo '==>'\n".encode())
    while b"\n==>\n" not in buffer:
        more = os.read(0, 65536)
        if not more:
            raise RuntimeError("the phone's shell is gone")
        buffer += more
    text, buffer = buffer.split(b"\n==>\n", 1)
    return text.decode(errors="replace").strip()


class Far:
    """A program on the phone"""

    def __init__(self, command, env=""):
        self.pid = int(there(f"env {env} setsid {command} >> run/log 2>&1 < /dev/null & echo $!").split()[-1])
        self.returncode = None

    def poll(self):
        if self.returncode is None and "no" in there(f"[ -d /proc/{self.pid} ] || echo no"):
            self.returncode = 0
        return self.returncode

    def wait(self, seconds=20):
        virtual.wait(lambda: self.poll() is not None, seconds)

    def stop(self, sign="TERM"):
        there(f"kill -{sign} {self.pid}")

    def kill(self):
        self.stop("KILL")

    def terminate(self):
        self.stop()


class Phone(virtual.Phone):
    programs, stranger = f"{AT}/bin", f"{AT}/build/aarch64-test/bin/client"
    foreigner = None  # xdg.py needs python3, which the phone does not have: programs of another kind are tried in the container only

    hints: ClassVar = {"x_nemo_visibility": "public"}  # without an answer from the device lock only these get a banner

    def __init__(self):
        self.children = []
        self.bus = dbus.bus.BusConnection(BUS)
        self.fakes = subprocess.Popen(["python3", str(virtual.HOME / "test/fake.py"), BUS], stdout=sys.stderr)
        virtual.wait(lambda: self.bus.name_has_owner("local.Fake"))
        self.fake = dbus.Interface(self.bus.get_object("local.Fake", "/fake"), "local.Fake")
        for key, value in {
            "/desktop/sailfish/silica/cutouts": "[[310, 0, 414, 66]]",
            "/desktop/sailfish/silica/rounded_corners": "[[35, 35, 35], [-35, 35, 35], [40, -40, 40], [-40, -40, 40]]",
            **today.here(),
        }.items():
            self.set(key, value)
        self.began = time.time()
        self.program = self.start([f"{AT}/build/aarch64-test/bin/sharan-home"])
        self.pid = self.program.pid
        virtual.wait(lambda: self.program.poll() is not None or self.bus.name_has_owner("local.HomeTest"), 30)
        if self.program.poll() is not None:
            raise RuntimeError("the home screen ended\n" + self.said()[-5000:])
        self.test = dbus.Interface(self.bus.get_object("local.HomeTest", "/test"), "local.HomeTest")
        virtual.wait(lambda: self.ask("!!home && home.visible") == "true", 60)
        self.came = time.time() - self.began

    def start(self, command, **_):
        p = Far(" ".join("'" + str(c).replace("'", "'\\''") + "'" for c in command))
        self.children.append(p)
        return p

    def set(self, key, value):
        there(f"dconf write {key} " + shlex.quote(value))

    def proc(self, name):
        return there(f"cat /proc/{self.pid}/{name}")

    def said(self):
        return there("cat run/log")

    def end(self):
        for p in reversed(self.children):
            if p.poll() is None:
                p.stop()
        time.sleep(1)
        for p in self.children:
            if p.poll() is None:
                p.stop("KILL")
        self.fakes.terminate()


# The keyboard program once more, started by the session of the phone's user as that one starts its own, but with the test's screen,
# bus and home folder: so it reads the test's settings, and shows whatever keyboard those name
OURS = "XDG_RUNTIME_DIR=/run/user/100000 DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/100000/dbus/user_bus_socket"
NAMES = "HOME XDG_CONFIG_HOME XDG_RUNTIME_DIR WAYLAND_DISPLAY LANG QT_QPA_PLATFORM EGL_PLATFORM QT_WAYLAND_DISABLE_WINDOWDECORATION QT_LOGGING_TO_CONSOLE DBUS_SESSION_BUS_ADDRESS DBUS_SYSTEM_BUS_ADDRESS"


def keyboard_on(p):
    words = " ".join(f"--setenv={n}=${n}" for n in NAMES.split())
    keyboard_off()
    there(
        f'set -- {words}; env {OURS} systemd-run --user --quiet --unit=sharan-home-test-keyboard "$@" /bin/sh -c "exec /usr/bin/maliit-server > {AT}/run/keyboard.log 2>&1"'
    )
    virtual.wait(lambda: p.bus.name_has_owner("org.maliit.server"))


def keyboard_off():
    there(
        f"env {OURS} systemctl --user stop sharan-home-test-keyboard.service; env {OURS} systemctl --user reset-failed sharan-home-test-keyboard.service"
    )


def typing(p, finding):
    """The phone's own keyboard program, on the test copy's bus and screen: does it come in the search field, do its letters arrive,
    and is that still so after the lock screen and after the keyboard program or the home screen's window was away?"""

    def check(what, words, want="true", seconds=5):
        end = time.time() + seconds
        while (got := p.ask(words)) != want and time.time() < end:
            time.sleep(0.1)
        say(f"{what}: {'ok' if got == want else 'NO, ' + words + ' is ' + got}")
        if got != want:
            finding("typing", what)
            say(
                "   ",
                p.ask(
                    "[keyboards.frames.length, keyboards.visible, keyboards.lowered, locked, homeShown, keyboard, keyboards.frames.map(function (f) { var w = f.window; return w ? [w.visible, w.mouseRegionBounds, w.surface ? w.surface.visibility : 'no surface', w.parent === f].join(' ') : 'none' })].join(' | ')"
                ),
            )

    def once(when, pause=1.0):
        p.press("Search", wait_for=1)
        check(f"{when}: the keyboard is there", "!!keyboards.front && keyboard > 0")
        time.sleep(0.5)
        for x, y in (
            (0.69, 0.875),
            (0.25, 0.725),
            (0.25, 0.725),
        ):  # n, e, e, where the keyboard that the phone came with has them
            p.tap(x, y, wait_for=0.2)
        check(f"{when}: what is typed arrives", "home.typed", "nee")
        p.test.shot(f"{AT}/pictures/typing-{when.replace(' ', '-')}.png", timeout=60)
        p.ask("goHome()")
        p.ask("home.reset()")
        time.sleep(pause)

    keyboard_on(p)
    time.sleep(2)
    once("at first")
    once("again", 4)  # Maliit hides its window after two seconds
    once("later")
    p.ask("LipstickSettings.lockscreenVisible = true")
    check("locked", "locked")
    time.sleep(1)
    p.ask("LipstickSettings.lockscreenVisible = false")
    time.sleep(1)
    once("after the lock")
    for pause in (4, 1, 2, 3) * 3:
        p.press("Search", wait_for=1)
        p.ask("LipstickSettings.lockscreenVisible = true")  # with the keyboard open
        time.sleep(pause)
        p.ask("LipstickSettings.lockscreenVisible = false")
        time.sleep(1)
        check("after the lock the keyboard is where it was", "home.searching === (!!keyboards.front && keyboard > 0)")
        p.ask("goHome()")
        p.ask("home.reset()")
        time.sleep(1)
        once(f"locked for {pause} s while it was open")
    keyboard_off()
    keyboard_on(p)
    time.sleep(3)
    once("after a new keyboard program")
    if there("rpm -q sharan-browser > /dev/null && echo yes"):
        browser(p, check)
    keyboard_off()


def started(p, name, *options):
    """The installed Sharan Browser with an empty profile in the test's home folder and one of these pages"""
    page = "<meta name=viewport content=width=device-width><body style=margin:0><textarea oninput=document.title=value style='width:100%;height:100vh;font-size:30px'></textarea>"
    there(f"echo {shlex.quote(page)} > run/page.html")
    for this, color in {"one": "#ffd166", "two": "#8ecae6"}.items():
        other = {"one": "two", "two": "one"}[this]
        there(
            f"echo {shlex.quote(f"<title>{this}</title><meta name=viewport content=width=device-width><body style='margin:0;background:{color};font-size:60px'><a href={other}.html style='display:block;height:40vh'>{this}</a><p>" + 'line<br>' * 60)} > run/{this}.html"
        )
    # a build to try is in the folder browser, otherwise it is the installed one
    start = there("ls $PWD/browser/*.sh 2>/dev/null || rpm -ql sharan-browser | grep '/lib/.*[.]sh$'").strip()
    there(
        f"sed -e 's#^HERE=.*#HERE={start.rpartition('/')[0]}#' -e 's#/run/display/wayland-0#$XDG_RUNTIME_DIR/real#' {start} > run/browser.sh"
    )
    return p.start(["sh", f"{AT}/run/browser.sh", name if ":" in name else f"file://{AT}/run/{name}", *options])


def films(p):
    """Every frame of what one does most with the browser, to see whether something dark flashes between two bright pictures"""
    app = None

    def film(name, act, seconds=1.8):
        p.test.film()
        act()
        time.sleep(seconds)
        say(name, p.test.cut(f"{AT}/pictures/film/{name.replace(' ', '-')}", timeout=120), "frames")

    def start():
        nonlocal app
        app = started(p, "one.html")

    keyboard_on(p)

    def shot(name):
        p.test.shot(f"{AT}/pictures/film-{name}.png", timeout=60)

    again = lambda: p.ask("windows.activate(windows.list.get(0).windowId)")
    plus, cards, menu, bar = 0.7, 0.808, 0.915, 2193 / 2272
    film("01 start", start, 8)
    film("02 link", lambda: p.tap(0.5, 0.2))
    film("03 home", p.home)
    film("04 back from home", again)
    film("05 tabs", lambda: p.tap(cards, bar))
    shot("tabs")
    film("06 tabs closed", lambda: p.tap(0.28, 0.25))
    film("07 menu", lambda: p.tap(menu, bar))
    shot("menu")
    film("08 menu closed", lambda: p.tap(0.5, 0.08))
    film("09 new tab", lambda: p.tap(plus, bar))
    shot("new")
    film("10 address", lambda: p.tap(0.3, bar))
    shot("address")
    film("11 home with the keyboard", p.home)
    film("12 back", again)
    film("13 tabs with two", lambda: p.tap(cards, bar))
    shot("two")
    film("14 the first tab", lambda: p.tap(0.28, 0.25))
    film("15 sideways", lambda: p.set("/lipstick/orientationLock", "'landscape'"))
    film("16 upright", lambda: p.set("/lipstick/orientationLock", "'portrait'"))
    film("17 lock", lambda: p.ask("LipstickSettings.lockscreenVisible = true"))
    film("18 unlock", lambda: p.ask("LipstickSettings.lockscreenVisible = false"))
    film("19 end", app.stop)
    time.sleep(1)
    film("20 start with a field", lambda: started(p, "page.html"), 8)
    film("21 keyboard", lambda: p.tap(0.5, 0.3))
    film("22 keyboard away", lambda: p.swipe(0.5, 0.7, 0.5, 0.97))
    shot("away")
    film("23 home", p.home)
    film("24 scroll", again)
    keyboard_off()


def typed(p, finding):
    """Sharan's keyboard in the phone's keyboard program, tap by tap: keys.py. That program runs once more for the test, with the test's
    home folder, whose settings name the keyboard of the test copy. The phone's own settings and its running keyboard stay as they are."""
    lists, conf, board = (
        Path("/tmp/keyboard-words"),
        "run/home/.config/maliit.org/server.conf",
        f"{AT}/build/aarch64-test/share/sharan-home/keyboard",
    )
    out, broken = f"{AT}/pictures/keyboard", f"{AT}/run/broken"
    subprocess.run(["python3", str(virtual.HOME / "keyboard/data.py"), "index", str(lists)], check=True)

    def named(folder):
        lines = (
            "[maliit]",
            f"paths={folder}/plugin",
            "onscreen\\enabled=sharan-keyboard.qml:",
            "onscreen\\active=sharan-keyboard.qml:",
        )
        there(
            f"mkdir -p run/home/.config/maliit.org pictures/keyboard && printf '%s\\n' {' '.join(map(shlex.quote, lines))} > {conf}"
        )

    state = f"env {OURS} systemctl --user status sharan-home-test-keyboard.service 2>&1"
    try:
        parts = sys.argv[sys.argv.index("keys") + 1 :]
        if parts != ["fallback"]:
            named(board)
            keys.run(p, lambda: keyboard_on(p), out, finding, say, parts, lists, real=True)
            if "active (running)" not in (said := there(state)):
                finding("keyboard", "the keyboard program ended: " + " ".join(said.split("\n")[3:6]))
        if not parts or "fallback" in parts:
            # Our keyboard cannot be made (its folder here has no keyboard): the one that the phone came with is there instead.
            # It is looked at only: where its keys are is its own business.
            there(
                f"mkdir -p {broken}/plugin && cp {board}/plugin/sharan-keyboard.qml {broken}/plugin/ && cp {board}/Other.qml {broken}/"
            )
            named(broken)
            k = keys.Keys(p, out, finding, say)
            keyboard_on(p)
            k.app = p.start([p.stranger, "--title", "Notes", "--field", "plain"])
            k.true("the keyboard that the phone came with comes instead", lambda: k.shown() > 100, 30)
            k.shot("fallback")
            k.true("and the keyboard program lives", lambda: "active (running)" in there(state), 1)
            k.close()
    finally:
        keyboard_off()
        there(f"rm -f {conf} {broken}/plugin/sharan-keyboard.qml {broken}/Other.qml; rmdir {broken}/plugin {broken}")
        say(there("tail -c 3000 run/keyboard.log"))  # what the keyboard program said


def browser(p, check):
    """A field of a page, and the address"""
    app = started(p, "page.html")
    virtual.wait(lambda: p.ask("!!windows.frame") == "true", 30)
    time.sleep(6)
    title = "windows.frame.window.title.toLowerCase()"
    for n, when in enumerate(("at first", "again", "after the lock")):
        p.tap(0.5, 0.3, wait_for=1.5)
        check(f"browser {when}: the keyboard is there", "!!keyboards.front && keyboard > 0")
        for x, y in ((0.69, 0.875), (0.25, 0.725), (0.25, 0.725)):
            p.tap(x, y, wait_for=0.3)
        time.sleep(0.5)
        check(f"browser {when}: what is typed arrives", f"{title}.indexOf('{'nee' * (n + 1)}') === 0")
        p.test.shot(f"{AT}/pictures/typing-browser-{n}.png", timeout=60)
        p.home()
        time.sleep(4)
        check(f"browser {when}: at home it goes", "!(keyboards.front && keyboard > 0)")
        if n == 1:
            p.ask("LipstickSettings.lockscreenVisible = true")
            time.sleep(4)
            p.ask("LipstickSettings.lockscreenVisible = false")
            time.sleep(1)
        p.ask("windows.activate(windows.list.get(0).windowId)")
        time.sleep(1.5)
    p.tap(
        0.3, 1 - (float(p.ask("keyboard")) + 79) / 2272, wait_for=2
    )  # its bar is above the keyboard, which is still open
    check("browser, address: the keyboard is there", "!!keyboards.front && keyboard > 0")
    p.test.shot(f"{AT}/pictures/typing-browser-address.png", timeout=60)
    app.stop()
    time.sleep(2)


if __name__ == "__main__":
    found = []
    phone = None
    try:
        phone = Phone()
        if "numbers" in sys.argv:
            virtual.measure(phone, say)
        elif "films" in sys.argv:
            films(phone)
        elif "keys" in sys.argv:
            typed(phone, lambda step, text: (found.append(step), say(f"FOUND {step}: {text}")))
        elif "typing" in sys.argv:
            typing(phone, lambda step, text: (found.append(step), say(f"FOUND {step}: {text}")))
        else:
            # the code is the business of the phone's own device lock, which is not to be asked here
            sys.argv += ["without", "locked"]
            story.tell(
                phone,
                Path(f"{AT}/pictures"),
                say,
                lambda step, text: (found.append(step), say(f"FOUND {step}: {text}")),
            )
    except Exception as e:  # noqa: BLE001    whatever it was is a finding
        traceback.print_exc()
        say(f"FOUND phone: {type(e).__name__}: {e}")
        found.append("phone")
    finally:
        if phone:
            said = phone.said()
            phone.end()
            say("\n".join([line for line in said.split("\n") if "/qml/" in line and "from provider" not in line][-40:]))
    os.write(1, b"exit\n")
    sys.exit(1 if found else 0)
