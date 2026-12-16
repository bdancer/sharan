"""A phone without a phone: the i486 build of the home screen in the SDK's own system, drawn by the processor into a window of a Wayland
screen that nobody sees, with fake.py for the services. What it shows is what it would show on a phone of that size; how fast, is not."""

import os
import re
import shutil
import signal
import socket
import subprocess
import sys
import threading
import time
from pathlib import Path
from typing import ClassVar

import dbus

HOME = Path(__file__).resolve().parent.parent
SDK = Path("/sdk/i486")
CLIENT = "/w/home/build/i486-test/bin/client"
WIDTH, HEIGHT = 1032, 2272
APPS = """voicecall-ui Phone|jolla-messages Messages|sailfish-browser Browser|jolla-camera Camera|jolla-gallery Gallery|jolla-settings Settings|sharan-settings Settings jolla-settings|jolla-clock Clock
jolla-calendar Calendar|jolla-email Email|jolla-notes Notes|jolla-mediaplayer Media|jolla-contacts People|jolla-calculator Calculator|jolla-store Store|jolla-weather Weather
jolla-fileman Files|sailfish-office Documents|test-atlas Atlas|test-radio Radio|test-steps Steps|test-chess Chess|test-trains Trains|test-recipes Recipes|test-backup Backup""".replace(
    "\n", "|"
)


class Phone:
    programs, stranger, foreigner = "/usr/bin", CLIENT, HOME / "test/xdg.py"
    hints: ClassVar = {}
    around: ClassVar = {}  # more of the programs' surroundings

    def __init__(self, kind="test", wrap=(), folder="/run/phone", more=(), apps=APPS, fake=(), zone="UTC"):
        self.kind, self.run, self.children = kind, Path(folder), []
        self.env = {
            "HOME": f"{folder}/home",
            "XDG_RUNTIME_DIR": folder,
            "XDG_CONFIG_HOME": f"{folder}/home/.config",
            "PATH": "/usr/bin:/bin:/usr/sbin:/sbin",
            "LANG": "en_US.utf8",
            "TZ": zone,
            "DBUS_SESSION_BUS_ADDRESS": f"unix:path={folder}/bus",
            "DBUS_SYSTEM_BUS_ADDRESS": f"unix:path={folder}/bus",
            "QML2_IMPORT_PATH": "/w/home/test/qml",
            "QT_QPA_PLATFORM": "wayland",
            "EGL_PLATFORM": "wayland",
            "LIBGL_ALWAYS_SOFTWARE": "1",
            "LP_NUM_THREADS": "4",
            "QT_LOGGING_TO_CONSOLE": "1",
            "QT_WAYLAND_DISABLE_WINDOWDECORATION": "1",
            # what Qt 5.6 does with the rows of a ListModel is its own affair
            "ASAN_OPTIONS": "detect_leaks=0:new_delete_type_mismatch=0:abort_on_error=0:halt_on_error=1:exitcode=99",
            "UBSAN_OPTIONS": "print_stacktrace=1:halt_on_error=1",
            **self.around,
        }
        mounts()
        install(apps)
        shutil.rmtree(self.run, ignore_errors=True)
        (self.run / "home/.config").mkdir(parents=True)
        self.run.chmod(0o700)
        self.log = open(self.run / "log", "w+b")  # noqa: SIM115    until the end
        self.start(["dbus-daemon", "--session", "--nofork", f"--address=unix:path={folder}/bus"], inside=False)
        wait(lambda: (self.run / "bus").exists())
        self.start(["python3", HOME / "test/fake.py", f"unix:path={folder}/bus", *fake], inside=False, main=True)
        self.start(["/usr/libexec/dconf-service"])
        self.bus = dbus.bus.BusConnection(f"unix:path={folder}/bus")
        wait(lambda: self.bus.name_has_owner("local.Fake"))
        self.fake = dbus.Interface(self.bus.get_object("local.Fake", "/fake"), "local.Fake")
        # the home screen's own socket takes the place of the link, so programs started by it come to it
        (self.run / "screen").mkdir(mode=0o700)
        (self.run / "real").symlink_to("screen/real")
        screen = {**os.environ, "XDG_RUNTIME_DIR": f"{folder}/screen"}
        self.start([HOME / "build/screen", "real"], inside=False, env=screen)
        wait(lambda: (self.run / "screen/real").exists())
        for key, value in {
            "/desktop/sailfish/silica/cutouts": "[[310, 0, 414, 66]]",
            "/desktop/sailfish/silica/rounded_corners": "[[35, 35, 35], [-35, 35, 35], [40, -40, 40], [-40, -40, 40]]",
            **dict(more),
        }.items():
            self.set(key, value)
        self.begin(wrap)

    def begin(self, wrap=()):
        self.began = time.time()
        self.program = self.start(
            [*wrap, f"/w/home/build/i486-{self.kind}/bin/sharan-home"],
            env={**self.env, "WAYLAND_DISPLAY": "real"},
            main=True,
        )
        if "gdb" in sys.argv:  # where it fell
            subprocess.Popen(
                [
                    "gdb",
                    "-batch",
                    "-p",
                    str(self.program.pid),
                    "-ex",
                    "set sysroot /sdk/i486",
                    "-ex",
                    "handle SIGPIPE nostop",
                    "-ex",
                    "c",
                    "-ex",
                    "bt 40",
                ],
                stdout=open("/tmp/gdb", "w"),  # noqa: SIM115    until the end
                stderr=subprocess.STDOUT,
            )
        wait(
            lambda: self.program.poll() is not None or self.bus.name_has_owner("local.HomeTest"),
            180 if wrap or self.kind == "sanitize" else 40,
        )
        if self.program.poll() is not None:
            raise RuntimeError(f"the home screen ended: {self.program.returncode}\n{self.said()[-6000:]}")
        self.test = dbus.Interface(self.bus.get_object("local.HomeTest", "/test"), "local.HomeTest")
        wait(lambda: self.ask("!!home && home.visible") == "true", 180)
        self.came = time.time() - self.began

    def again(self):
        """A new home screen after one that has ended. Its socket stood where the link to the screen was"""
        (self.run / "real").unlink(missing_ok=True)
        (self.run / "real").symlink_to("screen/real")
        self.begin()

    def start(self, command, inside=True, env=None, main=False, nested=False):
        command = [str(c) for c in command]
        if nested:  # a program whose screen is the home screen
            env = {**self.env, "WAYLAND_DISPLAY": "real"}
        if inside:
            command = ["chroot", str(SDK), *command]
        p = subprocess.Popen(
            command,
            env=env or (self.env if inside else None),
            stdout=self.log if main or inside else subprocess.DEVNULL,
            stderr=subprocess.STDOUT if main or inside else subprocess.DEVNULL,
            start_new_session=True,
        )
        self.children.append(p)
        return p

    def set(self, key, value):
        subprocess.run(["chroot", str(SDK), "/usr/bin/dconf", "write", key, value], env=self.env, check=True)

    def client(self, title, **options):
        """A program of the tests, with a window"""
        extra = [w for k, v in options.items() for w in ("--" + k, str(v))]
        own = next(
            (f"{self.programs}/{a.split(' ')[0]}" for a in APPS.split("|") if a.split(" ")[1] == title), self.stranger
        )
        return self.start([own, "--title", title, *extra], nested=True)

    def foreign(self, app, *options):
        """A program that is no Qt one, as a browser: test/xdg.py with a window that belongs to the app of this name"""
        return self.start(["python3", self.foreigner, f"--app={app}", *options], inside=False, nested=True, main=True)

    def notify(self, app, title, text, actions=(), icon="", **hints):
        return self.bus.get_object("org.freedesktop.Notifications", "/org/freedesktop/Notifications").Notify(
            app,
            dbus.UInt32(0),
            icon,
            title,
            text,
            dbus.Array(actions, signature="s"),
            dbus.Dictionary({k.replace("_", "-"): v for k, v in {**self.hints, **hints}.items()}, signature="sv"),
            -1,
            dbus_interface="org.freedesktop.Notifications",
        )

    def ask(self, what):
        return str(self.test.ask(what))

    def swipe(self, x0, y0, x1, y1, ms=220, hold=0, wait_for=0.6):
        self.test.swipe(float(x0), float(y0), float(x1), float(y1), ms, hold)
        wait(lambda: not self.test.busy())
        time.sleep(wait_for)

    def tap(self, x, y, hold=0, wait_for=0.6):
        self.swipe(x, y, x, y, 40, hold, wait_for)

    def tap_on(self, x, y, **more):
        self.tap(x / WIDTH, y / HEIGHT, **more)

    def press(self, word, **more):
        """A tap on what shows this text or drawing"""
        end = time.time() + 3
        while not (at := str(self.test.where(word))):
            if time.time() > end:
                raise LookupError(f"nothing shows {word!r}")
            time.sleep(0.1)
        self.tap(*map(float, at.split()), **more)

    def home(self):
        self.swipe(0.5, 0.995, 0.5, 0.6, 160)

    def proc(self, name):
        """The text of the home screen's files in /proc"""
        return "".join(p.read_text() for p in Path(f"/proc/{self.pid}").glob(name))

    def said(self):
        self.log.flush()
        return (self.run / "log").read_text(errors="replace")

    def end(self):
        code = None
        for p in reversed(self.children):
            if p.poll() is None:
                os.killpg(p.pid, signal.SIGTERM)
                try:
                    p.wait(20)
                except subprocess.TimeoutExpired:
                    os.killpg(p.pid, signal.SIGKILL)
                    p.wait()
            if p is self.program:
                code = p.returncode
        return code


def wait(until, seconds=20):
    end = time.time() + seconds
    while time.time() < end:
        try:
            if until():
                return
        except dbus.DBusException:
            pass
        time.sleep(0.05)
    raise TimeoutError("waited for nothing")


def icon(name, folder):
    """The drawing that Sharan has for an app of this name, or a made-up one in one of the shapes that apps' icons have"""
    from PIL import Image, ImageDraw

    known = {
        "voicecall-ui": "phone",
        "jolla-messages": "messaging",
        "jolla-contacts": "people",
        "jolla-fileman": "file-manager",
        "fingerterm": "shell",
        "store-client": "store",
    }
    if not name.startswith("test-") and name != "jolla-weather":
        return "icon-launcher-" + known.get(name, name.split("-")[-1])
    folder.mkdir(parents=True, exist_ok=True)
    k, light, dark, turn = 4, "#f4f6fb", "#20242e", sum(map(ord, name)) * 47 % 360
    color, deep = f"hsl({turn}, 62%, 52%)", f"hsl({turn}, 55%, 34%)"
    picture = Image.new("RGBA", (172 * k, 172 * k))
    draw = ImageDraw.Draw(picture)
    at = lambda *spots: [round(v * k) for v in spots]
    match name:
        case "test-atlas":  # round: a compass
            draw.ellipse(at(2, 2, 170, 170), color)
            draw.ellipse(at(20, 20, 152, 152), light)
            draw.polygon(at(86, 32, 104, 86, 68, 86), "#e5484d")
            draw.polygon(at(86, 140, 104, 86, 68, 86), dark)
        case "test-backup":  # a shield
            draw.polygon(at(86, 4, 156, 28, 156, 92, 128, 138, 86, 168, 44, 138, 16, 92, 16, 28), color)
            draw.line(at(54, 88, 78, 112, 120, 62), light, 14 * k, "curve")
        case "test-chess":  # free: a pawn
            draw.ellipse(at(56, 8, 116, 68), dark)
            draw.polygon(at(70, 60, 102, 60, 122, 130, 50, 130), dark)
            draw.rounded_rectangle(at(34, 126, 138, 164), 12 * k, dark)
        case "test-trains":  # a square to its edges, as some apps have it
            draw.rectangle(at(0, 0, 172, 172), deep)
            for n in range(4):
                draw.rectangle(at(34 + n * 10, 132 - n * 22, 138 - n * 10, 140 - n * 22), light)
            draw.line(at(52, 160, 76, 30), light, 7 * k)
            draw.line(at(120, 160, 96, 30), light, 7 * k)
        case "jolla-weather":  # round corners of its own, and to its edges
            draw.rounded_rectangle(at(0, 0, 171, 171), 40 * k, "#4b8fd6")
            draw.ellipse(at(78, 28, 138, 88), "#ffd166")
            draw.rounded_rectangle(at(30, 74, 132, 126), 26 * k, light)
        case "test-steps":  # two round marks
            draw.ellipse(at(22, 48, 78, 150), color)
            draw.ellipse(at(94, 16, 150, 118), color)
        case "test-recipes":  # a pan
            draw.ellipse(at(10, 40, 122, 152), dark)
            draw.ellipse(at(26, 56, 106, 136), "#f5b83d")
            draw.line(at(112, 70, 166, 18), dark, 16 * k)
        case _:  # round corners of its own: a speaker
            draw.rounded_rectangle(at(6, 30, 166, 146), 26 * k, color)
            draw.ellipse(at(24, 50, 100, 126), light)
            draw.ellipse(at(46, 72, 78, 104), deep)
            draw.rounded_rectangle(at(112, 60, 152, 70), 5 * k, light)
            draw.rounded_rectangle(at(112, 84, 152, 94), 5 * k, light)
    picture.resize((172, 172), Image.LANCZOS).save(folder / f"{name}.png")
    return name


def install(apps):
    """Made-up apps instead of the system's own: "name Title", and "name Title other" for one that stands in for another"""
    for old in (SDK / "usr/share/applications").iterdir():  # in this container only, which is thrown away
        old.unlink()
    for app in apps.split("|"):
        name, title, *instead = app.split(" ")
        title = title.replace("_", " ")
        (SDK / f"usr/share/applications/{name}.desktop").write_text(
            f"[Desktop Entry]\nType=Application\nName={'Sharan ' * name.startswith('sharan-')}{title}\nIcon={icon(name, SDK / 'usr/share/icons/hicolor/172x172/apps')}\nExec=/usr/bin/{name} --title '{title}'{' %u' * (name == 'sharan-settings')}\n"
            + "".join(f"X-Sharan-Replaces={i}.desktop\n" for i in instead)
            + (f"X-Sharan-Name={title}\n" if name.startswith("sharan-") else "")
            + ("MimeType=x-scheme-handler/http;x-scheme-handler/https;text/html;\n" if "browser" in name else "")
        )
        (SDK / f"usr/bin/{name}").unlink(missing_ok=True)
        (SDK / f"usr/bin/{name}").symlink_to(CLIENT)


def mounts():
    """The SDK's system as a root, with this folder"""
    if (SDK / "w/home").exists():
        return
    for folder in ("proc", "dev", "sys", "run", "tmp", "w"):
        (SDK / folder).mkdir(exist_ok=True)
        subprocess.run(["mount", "--rbind", f"/{folder}", SDK / folder], check=True)
    for arch_kind in ("test", "sanitize"):  # the interface lies beside the program, as in /usr
        share = HOME / f"build/i486-{arch_kind}/share"
        share.mkdir(parents=True, exist_ok=True)
        link = share / "sharan-home"
        if link.is_symlink():
            link.unlink()
        link.symlink_to("/w/home/qml")
    if not (HOME / "qml/keyboard").exists():  # in the package the keyboard lies in the interface's folder
        (HOME / "qml/keyboard").symlink_to("../keyboard")
    for lib in Path("/opt/cross/lib").glob("lib*san.so*"):
        shutil.copy(lib, SDK / "usr/lib")
    fonts = SDK / "usr/share/fonts/sharan-home"
    fonts.mkdir(parents=True, exist_ok=True)
    for f in (HOME / "qml/fonts").iterdir():
        shutil.copy(f, fonts)


def profile(out, say, finding):
    """Numbers of the test build, drawn by the processor: good for comparing one version with the next, not for a phone"""
    phone = Phone("test")
    try:
        phone.pid = int(
            subprocess.run(
                ["pgrep", "-x", "sharan-home"], check=False, stdout=subprocess.PIPE, text=True
            ).stdout.split()[0]
        )
        measure(phone, say, out)
    finally:
        phone.end()


def measure(phone, say, out=None):
    def metric(name, value):
        say(f"METRIC {name}={value:.1f}")

    woken = lambda: sum(map(int, re.findall(r"ctxt_switches:\s+(\d+)", phone.proc("task/*/status"))))
    used = lambda: sum(map(int, phone.proc("stat").rsplit(")", 1)[1].split()[11:13])) * 10
    memory = lambda: int(re.search(r"Pss:\s+(\d+)", phone.proc("smaps_rollup"))[1]) / 1024
    metric("home start ms", phone.came * 1000)
    time.sleep(15)
    metric("home memory MB", memory())
    phone.test.frames()
    before, cpu = woken(), used()
    time.sleep(30)
    metric("home idle wakeups per s", (woken() - before) / 30)
    metric("home idle CPU ms per s", (used() - cpu) / 30)
    metric("home idle frames per s", int(str(phone.test.frames()).split()[0]) / 30)
    top = out and subprocess.Popen(
        ["perf", "record", "-q", "-g", "-F", "499", "-p", str(phone.pid), "-o", "/tmp/perf.data"],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    for name, ways in {
        "pages": ((0.8, 0.5, 0.2, 0.5), (0.2, 0.5, 0.8, 0.5)),
        "shade": ((0.25, 0.003, 0.25, 0.6), (0.5, 0.995, 0.5, 0.3)),
    }.items():
        moves = []  # one by one: the pause between two of them is no late frame
        for way in ways * 10:
            phone.test.frames()
            phone.swipe(*way, ms=250, wait_for=0.6)
            moves.append([float(x) for x in str(phone.test.frames()).split()])
        frames, longest, late, drawn = zip(*moves)
        metric(f"home {name} late frames of 100", 100 * sum(late) / max(1, sum(frames)))
        metric(f"home {name} longest frame ms", max(longest))
        metric(f"home {name} drawing ms", sorted(drawn)[len(drawn) // 2])
    if top:
        top.send_signal(signal.SIGINT)
        top.wait()
        report = "perf report -i /tmp/perf.data --no-children -g none --stdio 2>/dev/null --sort "
        (out / "profile.txt").write_bytes(
            subprocess.run(
                f"{report} dso | grep -v '^#' | head -20; {report} dso,symbol | grep -E 'sharan-home|Qt5|lipstick|libc' | head -50",
                check=False,
                shell=True,
                stdout=subprocess.PIPE,
            ).stdout
        )
    rounds = []
    for n in range(30):  # an app that comes and goes must not leave anything behind
        p = phone.client("Round", life=700)
        wait(lambda: phone.ask("windows.list.count") == "1")
        wait(lambda: phone.ask("windows.list.count") == "0")
        p.wait()
        rounds.append(memory())
    # the least of ten: a screen's picture more or less at the moment of looking is no leak
    metric("home memory kB kept per app", (min(rounds[20:]) - min(rounds[10:20])) * 1024 / 10)


class Watched(Phone):
    """The phone of the story. Memory that was given back is overwritten, so who still reads it falls; and somebody listens as
    systemd does, with a watchdog of two seconds"""

    LISTENS = "/run/sharan-notify"
    around: ClassVar = {"MALLOC_PERTURB_": "165", "NOTIFY_SOCKET": LISTENS, "WATCHDOG_USEC": "2000000"}


class Typing(Phone):
    # Sharan.Keyboard, see src/region.cpp, which the package puts below /usr/lib64/qt5/qml
    around: ClassVar = {"QT_IM_MODULE": "Maliit", "QML2_IMPORT_PATH": "/w/home/test/qml:/w/home/build/i486-test/qml"}


def keyboard(out, say, finding, parts):
    """The keyboard program with settings of its own that name Sharan's keyboard, and test/keys.py"""
    import keys

    phone = program = None

    def server():
        nonlocal program
        if program:
            program.terminate()
            program.wait(20)
            wait(lambda: not phone.bus.name_has_owner("org.maliit.server"))
        program = phone.start(["/usr/bin/maliit-server"], nested=True)
        wait(lambda: phone.bus.name_has_owner("org.maliit.server"))

    try:
        phone = Typing("test")
        conf = phone.run / "home/.config/maliit.org/server.conf"
        conf.parent.mkdir(parents=True)
        conf.write_text(
            "[maliit]\npaths=/w/home/build/i486-test/share/sharan-home/keyboard/plugin\n"
            "onscreen\\enabled=sharan-keyboard.qml:\nonscreen\\active=sharan-keyboard.qml:\n"
        )
        keys.run(phone, server, out, say=say, finding=finding, parts=parts, lists=HOME / "keyboard/words")
        if phone.program.poll() is not None:
            finding("keyboard", f"the home screen ended with {phone.program.returncode}")
    except Exception as e:  # noqa: BLE001    whatever it was is a finding
        finding("keyboard", f"{type(e).__name__}: {e}")
    if phone:
        said = phone.said()
        phone.end()
        bad = [
            x
            for x in said.split("\n")
            if re.search(r"/keyboard/.*(Error|not defined|Cannot|Unable|binding loop|non-existent)|unavailable", x)
        ]
        for line in dict.fromkeys(bad):
            finding("keyboard", line[:300])
        (out / "log.txt").write_text(said)


def interface(out, say, finding, kinds=("test", "sanitize")):
    import story
    import today

    for kind in kinds:
        phone = None
        Path(Watched.LISTENS).unlink(missing_ok=True)
        ear, heard = socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM), []
        ear.bind(Watched.LISTENS)
        threading.Thread(
            target=lambda ear=ear, heard=heard: [heard.append(ear.recv(4096)) for _ in iter(int, 1)], daemon=True
        ).start()
        try:
            phone = Watched(kind, more=today.here())
            pictures = out if kind == "test" else Path("/tmp/second")
            pictures.mkdir(exist_ok=True)
            story.tell(phone, pictures, say, finding)
            if phone.program.poll() is not None:
                finding("interface", f"{kind}: ended with {phone.program.returncode}")
            # From src/systemd.h, as long as the program answers. READY=1 is Lipstick's own, and only with --systemd, which would
            # make this copy look for the phone's switch (src/switch.cpp)
            if b"WATCHDOG=1" not in heard:
                finding("interface", f"{kind}: systemd would not have heard WATCHDOG=1")
            # The home screen ends while apps are open, as when the phone is switched off: it must end, not fall
            phone.client("Notes")
            phone.foreign("test-radio")
            time.sleep(2)
            os.killpg(phone.program.pid, signal.SIGTERM)
            if code := phone.program.wait(60):
                finding("interface", f"{kind}: the home screen ended with {code} while apps were open")
        except Exception as e:  # noqa: BLE001    whatever it was is a finding
            finding("interface", f"{kind}: {type(e).__name__}: {e}")
        if phone:
            said = phone.said()
            if "gdb" in sys.argv:
                time.sleep(5)
                say(Path("/tmp/gdb").read_text()[-7000:])
            phone.end()
            bad = [
                line
                for line in said.split("\n")
                if re.search(
                    r"ERROR: AddressSanitizer|runtime error|/qml/.*(Error|not defined|Cannot|Unable|binding loop|non-existent)|Type .* unavailable",
                    line,
                )
            ]
            for line in dict.fromkeys(bad):
                finding("interface", f"{kind}: {line[:300]}")
            (out / f"log-{kind}.txt").write_text(said)
