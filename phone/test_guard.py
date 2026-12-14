"""try.sh as it is, on a phone made of stand-ins: its folders are in a temporary place, and mount, systemctl, su... are little scripts.
uv run test_guard.py"""

import hashlib
import os
import shutil
import subprocess
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).parent
SH = shutil.which("sh") or r"C:\Program Files\Git\bin\sh.exe"
UI, KEYS = "/usr/share/lipstick-jolla-home-qt5", "/usr/lib64/maliit/plugins"
PLACES = {"ui": UI, "settings": "/usr/share/jolla-settings", "over/KeyEntry": KEYS}
STAND_INS = {
    "id": "[ $# = 1 ] && echo 0 || echo 100000",
    "su": 'shift 4; eval "$1"',
    "sleep": "command -p sleep .05",
    "date": "n=$(($(cat $T/clock) + 5)); echo $n > $T/clock; echo $n",
    "chown": "",
    "chcon": "",
    "rpm": "[ ! -f $T/updated ]",
    "cp": '[ -f $T/full ] && exit 1; command -p cp "$@"',
    "mv": 'case "$1" in */phone-home-new) command -p cp -r $1 $2;; *) command -p mv "$@";; esac',  # Windows can't move a folder with a script that runs
    # the system partition without what lies over it is the folder "root"
    "mount": 'case "$2 $3" in "/ "*) command -p cp -r $T/root/. $3;; *) [ -f $T/nomount ] && [ "$(wc -l < $T/mounts)" = 1 ] && exit 1; echo "tmpfs $3 tmpfs rw" >> $T/mounts;; esac',
    "umount": 'case "$1" in */phone-home-under) mv $1 $T/under$$; mkdir $1;; *) [ -f $T/stuck ] && exit 1; grep -v " $2 " $T/mounts > $T/m; mv $T/m $T/mounts;; esac',
    "pgrep": "p=$(cat $T/pid); kill -0 $p 2>/dev/null && echo $p",
    "pkill": "",
    "journalctl": 'case "$*" in *maliit*) cat $T/mistake 2>/dev/null;; *) echo journal;; esac',
    "dbus-send": 'case "$*" in *get_call_state*) echo "   string \\"$(cat $T/call)\\"";; *) kill -0 $(cat $T/pid) 2>/dev/null && [ -s $T/mounts ] && cat $T/answer;; esac',
    "dconf": 'k=$T/dconf/$(echo "$2" | tr / _); case $1 in read) cat $k 2>/dev/null;; write) echo "$3" > $k;; reset) rm -f $k;; esac; exit 0',
    "systemd-run": 'shift; "$@" > /dev/null 2>&1 & echo $! > $T/unit',
    "systemctl": r"""case "$*" in
        *is-system-running*) cat $T/system;;
        *is-active*) kill -0 $(cat $T/unit) 2>/dev/null; exit $?;;
        stop*) kill $(cat $T/unit) 2>/dev/null; exit 0;;
        *MainPID*) echo MainPID=$(cat $T/keyboard);;
        *restart*) echo "$*" >> $T/said
            [ -f $T/slow ] && { (command -p sleep 1; kill $(cat $T/pid); command -p sleep 100 & echo $! > $T/pid) > /dev/null 2>&1 & exit 0; }
            kill $(cat $T/pid) 2>/dev/null; command -p sleep 100 > /dev/null 2>&1 & echo $! > $T/pid;; esac; exit 0""",
}


def write(p, text):
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(text, encoding="utf-8", newline="\n")


class Phone:
    def __init__(self):
        self.t = t = Path(tempfile.mkdtemp(prefix="try-"))
        self.env = {**os.environ, "T": t.as_posix().replace("C:", "/c"), "MSYS": "winsymlinks"}
        T = self.env["T"]
        for n, code in STAND_INS.items():
            write(t / "bin" / n, "#!/bin/sh\n" + code + "\n")
        for n, text in {
            "mounts": "",
            "clock": "1000",
            "call": "none",
            "system": "running",
            "answer": "boolean true",
            "pid": "99999999",
            "unit": "99999999",
            "keyboard": "99999999",
        }.items():
            write(t / n, text)
        rel = t / "release"
        for n, d in PLACES.items():
            write(t / ("root" + d) / "a.qml", "Jolla's")
            write(t / ("root" + d) / "live.qml", "of another app")
            write(rel / n / "a.qml", "ours")
        write(rel / "places", "".join(f"{n} {d}\n" for n, d in PLACES.items()))
        write(rel / "versions", "x-1\n")
        self.sums(rel / "ours", {f"{n}/a.qml": rel / n / "a.qml" for n in PLACES})
        self.sums(rel / "stock", {f"{d[1:]}/a.qml": t / ("root" + d) / "a.qml" for d in PLACES.values()})
        s = (
            (HERE / "try.sh")
            .read_text(encoding="utf-8")
            .replace("/home/defaultuser/phone-home/release", T + "/release")
            .replace("/run/phone-home", T + "/run/phone-home")
        )
        (t / "run").mkdir()
        (t / "dconf").mkdir()
        write(
            rel / "try.sh",
            s.replace("unset ENV", f"PATH={T}/bin:$PATH; unset ENV", 1).replace("/proc/mounts", T + "/mounts"),
        )
        self.dconf(
            "ambience",
            """'{"theirs":["#ffffffff","#ffbababa","#fffe9a80","#ffc47662",0],"ours":["#ff000000","#ff222222","#ff333333","#ff333333",1]}'""",
            "_apps_phone-home_",
        )
        for k, v in {"primary": "'#ff000000'", "secondary": "'#ff999999'"}.items():  # the second one was changed since
            self.dconf(k, v)
        self.dconf("color_scheme", "1", "_desktop_jolla_theme_")
        self.sh(
            "command -p sleep 100 > /dev/null 2>&1 & echo $! > $T/pid; command -p sleep 100 > /dev/null 2>&1 & echo $! > $T/keyboard"
        )

    def sums(self, to, files):
        write(to, "".join(f"{hashlib.sha256(f.read_bytes()).hexdigest()}  {n}\n" for n, f in files.items()))

    def dconf(self, k, v=None, at="_desktop_jolla_theme_color_"):
        f = self.t / "dconf" / (at + k)
        if v:
            write(f, v + "\n")
        return f.read_text().strip() if f.exists() else None

    def sh(self, cmd):
        return subprocess.run(
            [SH, "-c", cmd], check=False, env=self.env, stdin=subprocess.DEVNULL, capture_output=True, text=True
        ).stdout.strip()

    def run(self, *a):
        return self.sh("sh $T/release/try.sh " + " ".join(a))

    def get(self, n):
        return (self.t / n).read_text().strip() if (self.t / n).exists() else ""

    def on(self):
        """All of ours lies there with its files, a home screen runs, and somebody watches it"""
        return (
            self.get("mounts").count("tmpfs rw") == 3
            and (self.t / "run/phone-home/ui/a.qml").exists()
            and bool(self.sh("kill -0 $(cat $T/pid) && kill -0 $(cat $T/unit) && echo yes"))
        )

    def jollas(self):
        return (
            not self.get("mounts")
            and not (self.t / "run/phone-home").exists()
            and bool(self.sh("kill -0 $(cat $T/pid) && echo yes"))
        )

    def until(self, what):
        for _ in range(300):
            if what():
                return True
            time.sleep(0.1)

    def end(self):
        self.sh("kill $(cat $T/unit) $(cat $T/pid) $(cat $T/keyboard)")
        shutil.rmtree(self.t, ignore_errors=True)


def case(name):
    def wrap(f):
        p = Phone()
        try:
            f(p)
            print("ok,", name)
        finally:
            p.end()

    return wrap


@case("start, then undo")
def _(p):
    pid = p.get("pid")
    assert "is running" in p.run() and p.on() and p.get("pid") != pid
    assert (p.t / "run/phone-home/settings/live.qml").exists() and p.get("run/phone-home/settings/a.qml") == "ours"
    assert (
        "voicecall-ui-prestart" in p.get("said")
        and p.dconf("enabled_layouts", at="_sailfish_text_input_") == "['en.qml', 'ru.qml']"
    )
    assert "Back to" in p.run("undo") and p.jollas()
    assert (p.dconf("primary"), p.dconf("secondary"), p.dconf("color_scheme", at="_desktop_jolla_theme_")) == (
        "'#ffffffff'",
        "'#ff999999'",
        "0",
    )
    assert (
        p.dconf("ambience", at="_apps_phone-home_") is None
        and p.dconf("enabled_layouts", at="_sailfish_text_input_") is None
    )


@case("the Terminal closes or the connection drops")
def _(p):
    for sig in ("HUP", "KILL"):
        p.sh(
            f"rm -f $T/run/phone-home/on; sh $T/release/try.sh > /dev/null 2>&1 & s=$!; until grep -q restart $T/said 2> /dev/null; do command -p sleep .1; done; kill -{sig} $s"
        )
        assert p.until(lambda: (p.t / "run/phone-home/on").exists()) and p.on()
        p.run("undo")
        (p.t / "said").unlink()


@case("it does not start, and nobody is there any more")
def _(p):
    write(p.t / "answer", '   string "lock, menu"')
    p.sh(
        "sh $T/release/try.sh > /dev/null 2>&1 & s=$!; until grep -q restart $T/said 2> /dev/null; do command -p sleep .1; done; kill -KILL $s"
    )
    assert p.until(lambda: "journal" in p.get("release/guard.log")) and p.jollas()
    assert "40 seconds, missing: lock, menu: back to Jolla's" in p.get("release/guard.log"), p.get("release/guard.log")


@case("a second start")
def _(p):
    p.run()
    write(p.t / "release/ui/a.qml", "newer")
    assert "did not arrive" in p.run() and p.on()
    p.sums(p.t / "release/ours", {f"{n}/a.qml": p.t / "release" / n / "a.qml" for n in PLACES})
    write(p.t / "slow", "")  # ours from before still answers for a while
    assert "is running" in p.run() and p.on() and p.get("run/phone-home/ui/a.qml") == "newer"
    time.sleep(2)
    assert p.on(), p.get("release/guard.log")


@case("a second start whose copy or mount fails")
def _(p):
    p.run()
    pid = p.get("pid")
    write(p.t / "full", "")
    assert "Could not copy" in p.run() and p.on() and p.get("pid") == pid
    (p.t / "full").unlink()
    write(p.t / "nomount", "")
    assert "Jolla's is back" in p.run() and p.jollas() and p.get("pid") != pid


@case("a call: nothing by hand, and the way back leaves it alone")
def _(p):
    write(p.t / "call", "ringing")
    assert "There is a call" in p.run() and not p.get("said") and not p.get("mounts")
    write(p.t / "call", "none")
    p.run()
    write(p.t / "call", "active")
    write(p.t / "said", "")
    assert "There is a call" in p.run("undo") and p.on()
    p.sh("kill $(cat $T/pid)")
    assert p.until(p.jollas) and "lipstick" in p.get("said") and "voicecall" not in p.get("said")


@case("a frozen home screen, and one that only missed an answer")
def _(p):
    p.run()
    write(p.t / "answer", "")
    time.sleep(0.8)
    write(p.t / "answer", "boolean true")
    time.sleep(2)
    assert p.on()
    write(p.t / "answer", "")
    assert (
        p.until(lambda: "did not answer" in p.get("release/guard.log"))
        and p.jollas()
        and p.dconf("primary") == "'#ffffffff'"
    )


@case("the keyboard: one crash, and one after the other")
def _(p):
    p.run()
    new = "kill $(cat $T/keyboard); command -p sleep 100 > /dev/null 2>&1 & echo $! > $T/keyboard"
    p.sh(new)
    time.sleep(2)
    assert p.on()
    for _ in range(2):
        p.sh(new)
        time.sleep(1.5)
    assert p.until(lambda: "keyboard crashed" in p.get("release/guard.log")) and p.jollas()
    write(p.t / "mistake", "file:///usr/lib64/maliit/plugins/jolla-keyboard.qml:12:5: Board is not a type")
    assert "Jolla's is back" in p.run() and "has a mistake" in p.get("release/guard.log") and p.jollas()


@case("other versions, other files")
def _(p):
    write(p.t / "updated", "")
    assert "have been updated" in p.run()
    (p.t / "updated").unlink()
    write(p.t / ("root" + UI) / "a.qml", "Jolla's next")
    assert "not the ones" in p.run() and not p.get("mounts") and not p.get("said")
    assert not (p.t / "run/phone-home-under").exists() and not (p.t / "run/phone-home-new").exists()


@case("undo after a reboot; folders that can't be freed keep their files; the phone shuts down")
def _(p):
    assert "Back to" in p.run("undo") and p.dconf("primary") == "'#ffffffff'" and not p.get("said")
    p.run()
    write(p.t / "system", "stopping")
    p.sh("kill $(cat $T/pid)")
    time.sleep(1.5)
    assert p.get("mounts") and not p.get("release/guard.log")
    write(p.t / "stuck", "")
    p.run("undo")
    assert (p.t / "run/phone-home/ui/a.qml").exists()
