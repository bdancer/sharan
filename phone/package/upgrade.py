"""uv run --no-project python upgrade.py <folder made by server.py> [scenario ...]     it uses a container

The package's own scripts on a made-up phone, before anything goes near a real one: a container of the Sailfish SDK's system
for the phone's processor (the same rpm, shell and su as on the phone), with a made-up user and home folder and stand-ins for
systemd, the buses and the network that write down what they were asked. The versions that people have (0.2.0-1, the public
one and the one with Sharan's look) are installed and switched on, then updated to the new package; then off, removal,
installing again over itself, going back to the old one; the start line with a home screen that fails; and the helper that
installs updates, which must refuse a package that our key has not signed; and the keyboard's word lists, which move out of
0.2.4 into a package of their own, sharan-words.
The phone's own files that the look is made from are put into the container from the copies beside this repository
(stock-*), for the time of the run: so the look is really built there, by the package's own program.
What it cannot show: a real systemd, a home screen that draws, polkit. The table at the end says ok or FAIL for each check.
"""

import hashlib
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import threading
from pathlib import Path

HERE = Path(__file__).resolve().parent
OLD = {  # what people have: the published one, and the one that had the look
    "public": HERE.parent / "build/public-9/sharan-0.2.0-1.aarch64.rpm",
    "full": HERE.parent / "build/private-14/sharan-0.2.0-1.aarch64.rpm",
    "words": HERE.parent
    / "build/package/rel-024/sharan-0.2.4-1.aarch64.rpm",  # the last one with the word lists inside
}
IMAGE = "sharan-home-target"  # the SDK's system for the phone's processor, see home/tools/image.py
T = Path("/t")
USER, UID = "defaultuser", 100000
HOME, RUN = Path("/home/defaultuser"), Path("/run/user/100000")
LINES = HOME / ".config/systemd/user/lipstick.service.d"
CONF = HOME / ".config/maliit.org/server.conf"
SITE = "https://sailfish.bnblab.io"
MADE_FOR = "5.2.0.23"

# ---------------------------------------------------------------- on this computer


def other_key(folder):
    """A key that is not ours, made for this run only"""
    import sign

    home = "/" + folder.as_posix().replace(":", "", 1)
    home = home[:2].lower() + home[2:]  # C:/x as Git's gpg wants it: /c/x
    subprocess.run(
        [
            "gpg",
            "--homedir",
            home,
            "--batch",
            "--passphrase",
            "",
            "--quick-generate-key",
            "Somebody Else",
            "rsa2048",
            "sign",
            "never",
        ],
        check=True,
        capture_output=True,
    )
    listed = subprocess.run(
        ["gpg", "--homedir", home, "--batch", "--with-colons", "--fingerprint"],
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    ours = sign.KEY, sign.FINGERPRINT
    sign.KEY, sign.FINGERPRINT = home, re.search(r"^fpr:+([0-9A-F]{40}):", listed, re.MULTILINE)[1]

    def back():
        sign.KEY, sign.FINGERPRINT = ours
        subprocess.run(["gpgconf", "--homedir", home, "--kill", "gpg-agent"], check=False, capture_output=True)

    return back


def outside(folder, words):
    sys.path.insert(0, str(HERE))
    import sign

    new = next(folder.glob("sharan-[0-9]*.rpm"))
    # for the helper's test: a small package that asks for nothing the container lacks, signed here
    small = sign.signed(OLD["public"].with_name("sharan-camera-0.1.1-1.aarch64.rpm").read_bytes())
    assert sign.whose(new) == sign.FINGERPRINT, f"{new.name} is not signed: give the folder that server.py made"
    with tempfile.TemporaryDirectory() as t:
        back = other_key(Path(t))
        try:
            stranger = sign.signed(small)
        finally:
            back()
    changed = bytearray(small)
    at = small.index(b"Part of Sharan")  # a word of the description, which the signature covers
    changed[at] ^= 1
    files = {
        "new.rpm": new.read_bytes(),
        "old-public.rpm": OLD["public"].read_bytes(),
        "old-full.rpm": OLD["full"].read_bytes(),
        "old-words.rpm": OLD["words"].read_bytes(),
        "app-signed.rpm": small,
        "app-unsigned.rpm": sign.signed(small, sign=False),
        "app-stranger.rpm": stranger,
        "app-changed.rpm": bytes(changed),
        "upgrade.py": Path(__file__).read_bytes(),
    } | {
        f"release/{f.relative_to(folder).as_posix()}": f.read_bytes()
        for f in sorted(folder.glob("*-*-*.rpm")) + sorted(folder.glob("repodata/*")) + [folder / "latest"]
    }
    for f in (f for top in sorted(HERE.parents[1].glob("stock-*")) for f in top.rglob("*") if f.is_file()):
        data = f.read_bytes()
        files[f"stock/{hashlib.sha256(data).hexdigest()}"] = data  # the recipes name them by their sums
    buf = io.BytesIO()
    with tarfile.open(fileobj=buf, mode="w") as tar:
        for name, data in files.items():
            info = tarfile.TarInfo(name)
            info.size = len(data)
            tar.addfile(info, io.BytesIO(data))
    inside = f"mkdir /t && cd /t && tar x && exec python3 /t/upgrade.py inside {' '.join(words)}"
    # The Linux box starts arm64 programs through qemu; its kernel forgets that at every restart
    magic = r":arm64:M::\x7fELF\x02\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x02\x00\xb7\x00"
    mask = r":\xff\xff\xff\xff\xff\xff\xff\x00\xff\xff\xff\xff\xff\xff\xff\xff\xfe\xff\xff\xff:/usr/bin/qemu-aarch64-static:F"
    register = (
        "[ -e /proc/sys/fs/binfmt_misc/arm64 ] || docker run --rm -i --privileged --entrypoint sh sharan-arm64 -c "
        '"mount -t binfmt_misc none /mnt && cat > /mnt/register"'
    )
    subprocess.run(["ssh", "cachyos", register], input=(magic + mask).encode(), check=True)
    return subprocess.run(
        ["ssh", "cachyos", f"docker run --rm -i --platform linux/arm64 {IMAGE} sh -c '{inside}'"],
        input=buf.getvalue(),
        check=False,
    ).returncode


# ---------------------------------------------------------------- in the container

STAND_INS = {
    # what was asked goes to /t/log; the answers are those of a phone on which nothing else happens
    "systemctl": """echo "systemctl $*" >> /t/log
case "$*" in
    *is-active*) exit 1;;
    *"show -p ActiveState"*) echo "ActiveState=active";;
    *"start sharan@"*|*"start sharan-do@"*) [ "$(id -u)" = 0 ] || exit 1; unit=${*##*@}; exec /usr/libexec/sharan/helper do "${unit%.service}";;
    *"stop user@"*autologin@*) sed -i 's/^\\([^ ]* 100000 seat0\\) active$/\\1 closing/' /t/sessions;;   # a booster lives on
    *"start autologin@"*) echo "$$ 100000 seat0 active" >> /t/sessions;;
esac
exit 0""",
    "systemctl-user": 'echo "systemctl-user $*" >> /t/log',
    # the unit that would do it a moment later: the test runs /run/sharan-live itself
    "systemd-run": 'echo "systemd-run $*" >> /t/log',
    "dbus-send": """echo "dbus-send $*" >> /t/log
case "$*" in *get_call_state*) echo '   string "none"';; *org.phonehome.shell*) echo "   boolean true";; esac""",
    "gdbus": """echo "gdbus $*" >> /t/log
case "$*" in *GetTransactionList*) echo "(@as [],)";; *GetServices*) echo "(objectpath '/net/x', {'Type': <'wifi'>, 'State': <'online'>})";; esac""",
    # the website: /t/server. Only what the helper may ask for is answered.
    "curl": f"""echo "curl $*" >> /t/log
case " $* " in *" --proto =https "*) ;; *) exit 2;; esac
while [ $# -gt 1 ]; do [ "$1" = -o ] && out=$2; shift; done
case "$1" in {SITE}/*) cp "/t/server/${{1#{SITE}/}}" "$out" 2> /dev/null || exit 22;; *) exit 1;; esac""",
    "dconf": 'echo "dconf $*" >> /t/log',
    "journalctl": "exit 0",
    "lipstick": 'echo "ORIGINAL $*" >> /t/log',
    # logind's sessions: /t/sessions, a line "id uid seat state" each, "-" for no seat
    "loginctl": """case "$1" in
    list-sessions) while read -r id uid seat state; do echo "  $id $uid defaultuser ${seat#-} tty7"; done < /t/sessions;;
    show-session) grep "^$2 " /t/sessions | while read -r id uid seat state; do printf 'User=%s\\nState=%s\\nSeat=%s\\n' $uid $state "${seat#-}"; done;;
    terminate-session|kill-session) echo "loginctl $*" >> /t/log; for id; do :; done; grep -v "^$id " /t/sessions > /t/sessions.new; mv /t/sessions.new /t/sessions;;
esac""",
}
rows, scenario = [], ""
ORIGINALS = {}  # path on the phone: sum
BEFORE = {}  # the same, only those that 0.2.0 knew in an earlier version of the system
WORDS = Path("/usr/share/sharan-home/keyboard/words")


def sh(command, user=False, env="", wait=600):
    """A line of the phone's shell, as root or as the phone's user in their session"""
    if user:
        session = f"export XDG_RUNTIME_DIR={RUN} HOME={HOME} {env}; cd; "
        words = ["su", USER, "-s", "/bin/sh", "-c", session + command]
    else:
        words = ["/bin/sh", "-c", f"{env} {command}"]
    p = subprocess.run(
        words, check=False, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace", timeout=wait
    )
    return p.returncode, p.stdout.strip()


def check(what, good, seen=""):
    rows.append((scenario, what, bool(good)))
    print(
        f"{'ok  ' if good else 'FAIL'} {scenario}: {what}"
        + (f"\n        {str(seen)[-1500:]}" if seen and not good else ""),
        flush=True,
    )


def log():
    return (T / "log").read_text(errors="replace") if (T / "log").exists() else ""


def prepare():
    os.symlink("../usr/bin/busybox", "/bin/sh.new")  # the phone's shell, also for the package's scripts
    os.replace("/bin/sh.new", "/bin/sh")
    with open("/etc/passwd", "a") as f:
        f.write(f"{USER}:x:{UID}:{UID}::{HOME}:/bin/sh\n")
    with open("/etc/group", "a") as f:
        f.write(f"{USER}:x:{UID}:\nprivileged:x:1024:\nsailfish-system:x:1025:{USER}\n")
    release = Path("/etc/os-release")
    release.write_text(re.sub(r"(?m)^VERSION_ID=.*", f"VERSION_ID={MADE_FOR}", release.read_text()))
    for name, text in STAND_INS.items():
        f = Path("/usr/bin", name)
        f.unlink(missing_ok=True)
        f.write_text(f"#!/bin/sh\n{text}\n")
        f.chmod(0o755)
    # The phone has voicecall-qt5 and nemo-qml-plugin-alarms-qt5, which sharan asks for; this container not. So that the helper's
    # own "rpm -U" can install sharan here, it does not ask.
    os.replace("/usr/bin/rpm", "/usr/bin/rpm.real")
    Path("/usr/bin/rpm").write_text(
        '#!/bin/sh\nif [ "$1" = -U ]; then shift; exec /usr/bin/rpm.real -U --nodeps "$@"; fi\nexec /usr/bin/rpm.real "$@"\n'
    )
    Path("/usr/bin/rpm").chmod(0o755)
    unit = Path("/usr/lib/systemd/user/lipstick.service")
    unit.parent.mkdir(parents=True, exist_ok=True)
    unit.write_text("[Service]\nType=notify\nExecStart=/usr/bin/lipstick $LIPSTICK_OPTIONS --systemd\nRestart=always\n")
    # a file that another package has put into a folder that the look is made for
    Path("/usr/share/jolla-settings/pages/of-another").mkdir(parents=True, exist_ok=True)
    Path("/usr/share/jolla-settings/pages/of-another/page.qml").write_text("// stands for another package's page\n")
    (T / "server").mkdir()
    # the phone's own files that the recipes of both versions name, where they are on a phone
    lacking = 0
    for file in ("old-full.rpm", "new.rpm"):
        sh(f"rpm -U --nodeps --noscripts --notriggers /t/{file}")
        for row in Path("/usr/share/sharan/recipes").read_text().splitlines():
            if row.startswith("S "):
                ORIGINALS[row.split(" ", 2)[2]] = row.split(" ", 2)[1]
        sh("rpm -e --nodeps --noscripts --notriggers sharan")
        if file == "old-full.rpm":
            BEFORE.update(ORIGINALS)
    for path, now in ORIGINALS.items():
        lacking += not original(path)
        if BEFORE.get(path) == now:
            del BEFORE[path]
        elif path in BEFORE:
            lacking += not (T / "stock" / BEFORE[path]).exists()
    print(
        f"{len(ORIGINALS)} files of the phone are named by the recipes, {lacking} of them are not among the copies",
        flush=True,
    )
    assert not lacking


def original(path, sums=ORIGINALS):
    """Puts this file of the phone in its place, as it came"""
    source = T / "stock" / sums[path]
    if source.exists():
        Path("/", path).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(source, Path("/", path))
    return source.exists()


def fresh(name):
    """A phone that never had Sharan"""
    global scenario
    scenario = name
    sh(
        "rpm -e --nodeps --noscripts --notriggers sharan 2> /dev/null; rpm -e --nodeps sharan-camera 2> /dev/null; rpm -e --nodeps sharan-words 2> /dev/null; rm -rf /var/lib/sharan /run/sharan /run/sharan.json /run/sharan-* /etc/tmpfiles.d/sharan-leave.conf "
        f"{HOME} {RUN} /t/server/latest"
    )
    (T / "log").write_text("")
    (T / "log").chmod(0o666)  # the stand-ins write it as the phone's user, too
    # ssh; one that an earlier switch left closing; the session that runs; another user's, which is not ours to end
    (T / "sessions").write_text(
        "c1 100000 - active\n3 100000 seat0 closing\n5 100000 seat0 active\n7 100001 seat0 closing\n"
    )
    for folder in (HOME, RUN):
        folder.mkdir(parents=True)
        shutil.chown(folder, UID, UID)
        folder.chmod(0o700)
    print(f"\n== {name}", flush=True)


def rpm(file, how=""):
    code, said = sh(f"rpm -U --nodeps {how} /t/{file}")
    check(f"rpm takes {file} {how}".strip(), code == 0, said)
    return said


def later():
    """What the helper left for the moment when no package is being installed: the unit sharan-live"""
    if not Path("/run/sharan-live").exists():
        return False
    sh("/bin/sh /run/sharan-live live", env="SHARAN_NOTE=0")
    return True


def line():
    """The start line that systemd would follow now"""
    for name in ("50-sharan.conf", "50-sharan-home.conf"):
        if (LINES / name).exists():
            return [x for x in (LINES / name).read_text().splitlines() if x.startswith("ExecStart=/")][-1][
                len("ExecStart=") :
            ]
    return "/usr/bin/lipstick $LIPSTICK_OPTIONS --systemd"


def start():
    """Starts the home screen as systemd would, and says whose it was. Ours ends at once here: there is no screen."""
    before = len(log())
    try:
        sh("exec " + line().replace("$LIPSTICK_OPTIONS", ""), user=True, wait=60)
    except subprocess.TimeoutExpired:
        pass
    said = log()[before:]
    return (
        "original"
        if "ORIGINAL" in said
        else "ours"
        if "stop sailfish-homescreen-services.service" in said
        else f"nothing: {said}"
    )


def command(words, root=False):
    return sh(f"/usr/bin/sharan {words}", user=not root)


def status():
    return command("status")[1].split("\n")


def keyboard():
    return CONF.exists() and "sharan-keyboard.qml" in CONF.read_text()


def switched_on(old="sharan-home"):
    """The person turns the home screen of the installed version on and taps Keep"""
    code, said = sh(f"/usr/bin/{old} on", user=True)
    (HOME / ".config/sharan-home-trial").unlink(missing_ok=True)
    check(f"{old} on", code == 0 and (LINES / "50-sharan.conf").exists(), said)


def misses(file):
    """Installs the package and counts the moments in which the start line's program was not there"""
    missed, done = [0, 0], threading.Event()

    def watch():
        while not done.is_set():
            missed[1] += 1
            missed[0] += not os.access("/usr/bin/sharan-home", os.X_OK)

    watcher = threading.Thread(target=watch)
    watcher.start()
    rpm(file)
    done.set()
    watcher.join()
    return missed


def public():
    fresh("0.2.0 public, on -> new")
    rpm("old-public.rpm")
    switched_on()
    check("before: the start line starts ours", start() == "ours", line())
    old = line()
    missed, looked = misses("new.rpm")
    check(f"during: the program that the old start line names was there at each of {looked} looks", missed == 0, missed)
    check("the old start line is untouched by the package's scripts", line() == old, line())
    check("the keyboard is switched on, once", keyboard(), CONF.read_text() if CONF.exists() else "no file")
    check("status: on, keyboard on, skin off", status() == ["on", "keyboard on", "skin off"], status())
    check("the helper stored the key", Path("/var/lib/sharan/keys").is_dir())
    check(
        "after an update the home screen is started again, when no package is being installed",
        later() and "restart lipstick.service" in log(),
        log()[-800:],
    )
    check("after: the old start line starts ours (the new program, by the link)", start() == "ours", log()[-600:])
    check(
        "and the new program has written today's start line",
        "/usr/libexec/sharan/start" in line() and "Watchdog" not in (LINES / "50-sharan.conf").read_text(),
        line(),
    )
    command("restart")
    check("after: today's start line starts ours", start() == "ours", log()[-600:])
    # the choice is the person's from now on
    command("keyboard off")
    rpm("new.rpm", "--replacepkgs")
    later()
    check(
        "installed again over itself: the keyboard stays off, the home screen on",
        status()[:2] == ["on", "keyboard off"],
        status(),
    )
    command("restart")
    check("and the start line starts ours", start() == "ours", log()[-600:])
    rpm("old-public.rpm", "--oldpackage")
    check("back to 0.2.0: the start line starts the original, not nothing", start() == "original", log()[-600:])
    rpm("new.rpm")
    later()
    check("and to the new one again: ours", start() == "ours" and status()[0] == "on", status())
    command("keyboard on")
    code, said = command("off")
    check(
        "sharan off: the original home screen, and Sharan's keyboard stays",
        code == 0 and not (LINES / "50-sharan.conf").exists() and keyboard() and start() == "original",
        said,
    )


def public_off():
    fresh("0.2.0 public, off -> new")
    rpm("old-public.rpm")
    rpm("new.rpm")
    check("the keyboard is not switched on", not keyboard())
    check(
        "nothing is started again", not later() and "restart lipstick" not in log() and "stop user@" not in log(), log()
    )
    check("status: off, keyboard off, skin off", status() == ["off", "keyboard off", "skin off"], status())
    check("the start line is the phone's own", start() == "original")
    sh("/usr/libexec/sharan/helper do check")  # as from Settings: the list is fetched
    Path("/run/sharan.lock").touch()  # and the unit's lock is there
    code, said = sh("rpm -e sharan")
    check(
        "removed without the look: nothing of it is left in the system, at once",
        code == 0 and not remains(),
        f"{said} {remains()}",
    )

    fresh("0.2.0 public, on, the person said keyboard off -> new")
    rpm("old-public.rpm")
    switched_on()
    (CONF.parent).mkdir(parents=True)
    (CONF.parent / "sharan-keyboard-off").touch()
    sh(f"chown -R {UID}:{UID} {CONF.parent}")
    rpm("new.rpm")
    check("the keyboard is not switched on", not keyboard())


def remains():
    """What the removed package has left in the system. The word lists may stay: they are a package of their own."""
    code, listed = sh("rpm -ql sharan-words")
    words = set(listed.split("\n")) if code == 0 else set()
    places = (
        "/usr/bin/sharan",
        "/usr/bin/sharan-home",
        "/usr/libexec/sharan",
        "/usr/share/sharan",
        "/usr/share/sharan-home",
    )
    left = [p for p in (*places, "/var/lib/sharan", "/etc/tmpfiles.d/sharan-leave.conf") if os.path.lexists(p)]
    # a folder that sharan-words holds too: only its files may be in it
    left = [p for p in left if p not in words] + [
        str(f) for p in left if p in words for f in Path(p).rglob("*") if str(f) not in words
    ]
    return left + [str(p) for p in Path("/run").glob("sharan*")]


def one_session():
    """After a switch of the session: the new one is the user's only one on seat0, the old ones ended before it started"""
    sessions = (T / "sessions").read_text().splitlines()
    ended, started = log().rfind("loginctl terminate-session"), log().rfind("systemctl start autologin@100000.service")
    check(
        "the old sessions on seat0 are ended before the new one starts; ssh and another user's stay",
        [x.split(" ", 2)[2] for x in sessions if " 100000 seat0 " in x] == ["seat0 active"]
        and "c1 100000 - active" in sessions
        and "7 100001 seat0 closing" in sessions
        and 0 <= ended < started,
        f"{sessions} {log()[-900:]}",
    )


def full():
    fresh("0.2.0 with the look, on -> new")
    for path in BEFORE:
        original(path, BEFORE)
    rpm("old-full.rpm")
    sh("/usr/bin/sharan boot")  # the start of the phone with that version
    check("0.2.0: the look is on", Path("/run/sharan/version").exists(), sh("/usr/bin/sharan status")[1])
    for path in BEFORE:  # an update of the system
        original(path)
    switched_on()
    Path("/run/sharan-live").unlink(missing_ok=True)
    (T / "log").write_text("")
    rpm("new.rpm")
    check("the look is still wanted", Path("/var/lib/sharan/skin").exists())
    check(
        "the pages of 0.2.0 in the original Settings are gone",
        not Path("/usr/share/jolla-settings/entries/sharan.json").exists(),
    )
    check("the keyboard is switched on, once", keyboard())
    check(
        "status before the session starts again",
        status() == ["on", "keyboard on", "skin on, from the next start of the session"],
        status(),
    )
    check(
        "the session starts again",
        later() and "stop user@100000.service" in log() and "start autologin@100000.service" in log(),
        log()[-900:],
    )
    one_session()
    check("status: on, keyboard on, skin on", status() == ["on", "keyboard on", "skin on"], status())
    state = json.loads(Path("/run/sharan.json").read_text())
    check("what Settings reads", state["skin"] and state["on"] and not state["restart"] and state["why"] == "", state)
    laid = Path("/var/lib/sharan/now/settings/pages/of-another/page.qml")
    check(
        "the phone's own files are in the folders that the session gets",
        laid.exists() and Path("/run/sharan/settings").is_symlink(),
    )
    binds = Path("/usr/lib/systemd/system/user@100000.service.d/sharan.conf").read_text()
    check(
        "the session gets no folder of the original keyboard any more",
        "maliit" not in binds and "/run/sharan/settings:" in binds,
        binds[:300],
    )
    check(
        "what the updater of 0.2.0 calls last still works",
        sh('/usr/bin/sharan state "" ""')[0] == 0 and json.loads(Path("/run/sharan.json").read_text())["busy"] == "",
    )
    check("the start line starts ours", start() == "ours", log()[-600:])
    command("restart")

    code, said = command("skin off", root=True)
    check(
        "skin off, as root", code == 0 and said.endswith("skin off") and not Path("/var/lib/sharan/skin").exists(), said
    )
    check("the session starts again without the look", later() and not Path("/run/sharan").exists())
    code, said = command("skin on")
    check(
        "skin on as the user asks the unit that polkit decides on, and says so when it is refused",
        "start sharan@skin-on.service" in log() and "devel-su sharan skin on" in said,
        said,
    )
    code, said = command("skin on", root=True)
    check("skin on, as root", later() and status()[2] == "skin on", said)
    # one file of the phone is another one than the look was made from
    made = Path("/usr/share/sharan/recipes").read_text().split("\nS ", 2)[1].split(" ", 1)[1].split("\n")[0]
    command("skin off", root=True)
    later()
    Path("/", made).write_text("another version\n")
    code, said = command("skin on", root=True)
    check(
        "a phone with other files: it says so and changes nothing",
        "Nothing is changed" in said and not Path("/var/lib/sharan/skin").exists() and not later(),
        said,
    )
    original(made)
    # another version of the system
    command("skin on", root=True)
    later()
    release = Path("/etc/os-release")
    release.write_text(release.read_text().replace(f"VERSION_ID={MADE_FOR}", "VERSION_ID=9.9.9.9"))
    sh("/usr/libexec/sharan/helper boot")
    check(
        "another Sailfish OS at the start of the phone: no look, and it says why",
        not Path("/run/sharan").exists() and MADE_FOR in status()[2] and "9.9.9.9" in status()[2],
        status(),
    )
    later()
    there = release.read_text()
    release.write_text(there.replace("VERSION_ID=9.9.9.9", f"VERSION_ID={MADE_FOR}"))
    rpm("new.rpm", "--force")
    check(
        "then a Sharan that is made for it: the look comes with that update, without a restart of the phone",
        later() and status()[2] == "skin on",
        status(),
    )
    release.write_text(there)
    command("skin off", root=True)
    code, said = command("skin on", root=True)
    check(
        "another Sailfish OS: skin on says so and changes nothing",
        "Nothing is changed" in said and not Path("/var/lib/sharan/skin").exists(),
        said,
    )
    release.write_text(release.read_text().replace("VERSION_ID=9.9.9.9", f"VERSION_ID={MADE_FOR}"))

    command("skin on", root=True)
    sh("/usr/libexec/sharan/helper boot")  # the phone starts with its own system again
    check("the look is on again", status()[2] == "skin on", status())
    (T / "log").write_text("")
    code, said = command("off")
    check(
        "sharan off with the look on: the original's start line, and the look is asked to go (the unit that polkit decides on)",
        not (LINES / "50-sharan.conf").exists() and "start sharan@skin-off.service" in log(),
        f"{said} {log()[-600:]}",
    )
    command("skin off", root=True)  # what that unit does on the phone
    check(
        "then the session starts again without the look: the original home screen, Sharan's keyboard stays",
        later() and not Path("/run/sharan").exists() and status() == ["off", "keyboard on", "skin off"],
        status(),
    )
    one_session()
    command("on")
    command("skin on", root=True)
    later()
    check("on and the look on again", status()[0].startswith("on") and status()[2] == "skin on", status())
    command("keyboard on")
    rpm(words_rpm())
    Path("/run/sharan.lock").touch()  # as the unit leaves it that the phone's user may start
    code, said = sh("rpm -e sharan")
    check("the package is removed; the word lists stay, in their own package", code == 0 and lists(), said)
    later()
    left = remains()
    check(
        "nothing of it is left in the system",
        not left,
        f"{left} {sh('ls -la /var/lib/sharan /run | head -40')[1]} {log()[-1500:]}",
    )
    check(
        "the start line is the phone's own again, and the original is started",
        not LINES.exists() or not list(LINES.iterdir()),
        list(LINES.iterdir()) if LINES.exists() else "",
    )
    check("and the home screen is started again", "systemctl-user --no-block restart lipstick.service" in log())
    check(
        "the keyboard program's settings name ours no more",
        not keyboard() and CONF.exists(),
        CONF.read_text() if CONF.exists() else "",
    )
    check("the file is still its owner's", CONF.stat().st_uid == UID)
    sh(f"sh {HOME}/.config/systemd/user/sharan-leave.sh leave", user=True)  # the first session without Sharan
    # (the emulator leaves a file when a program falls: our home screen has no screen here)
    mine = [str(p) for p in HOME.rglob("*") if "sharan" in p.name.lower() and not p.name.startswith("qemu_")]
    check("nothing of it is left in the home folder", not mine, mine)


def full_off():
    fresh("0.2.0 with the look, turned off -> new")
    rpm("old-full.rpm")
    sh("/usr/bin/sharan boot")
    sh("/usr/bin/sharan off")  # as 0.2.0 turned it off
    later()
    check("0.2.0: the look is off", not Path("/run/sharan").exists(), sh("/usr/bin/sharan status")[1])
    (T / "log").write_text("")
    rpm("new.rpm")
    check("the look is not wanted", not Path("/var/lib/sharan/skin").exists())
    check("the session is not started again", not later() and "stop user@" not in log(), log())
    check("status: off, keyboard off, skin off", status() == ["off", "keyboard off", "skin off"], status())


def source():
    """The folder as the phone's package program reads it: a source that does not ask for signatures, as ssu writes them"""
    fresh("the folder as a package source")
    if sh("command -v zypper")[0]:
        print("not tried: this container has no zypper", flush=True)
        return
    Path("/etc/zypp/repos.d/sharan-test.repo").write_text(
        "[sharan-test]\nname=sharan-test\nbaseurl=file:///t/release\nenabled=1\ngpgcheck=0\nautorefresh=0\n"
    )
    code, said = sh("zypper --non-interactive refresh sharan-test 2>&1", wait=300)
    check("the list is read, with its signature beside it and no question", code == 0, said)
    code, said = sh(
        "zypper --non-interactive info -r sharan-test sharan sharan-words sharan-browser sharan-camera sharan-gallery 2>&1",
        wait=300,
    )
    versions = re.findall(r"Version\s*: (\S+)", said)
    check(f"all five packages are offered: {' '.join(versions)}", code == 0 and len(versions) == 5, said)
    Path("/etc/zypp/repos.d/sharan-test.repo").unlink()


def fails():
    fresh("new, a home screen that fails")
    rpm("new.rpm")
    check("sharan on", command("on")[0] == 0 and "/usr/libexec/sharan/start" in line(), line())
    (HOME / ".config/sharan-home-trial").unlink(missing_ok=True)
    seen = [start(), start(), start(), start()]  # it ends each time: there is no screen
    check(
        "the third start within ten minutes is the original's, and the fourth",
        seen == ["ours", "ours", "original", "original"],
        seen,
    )
    check("it never drew: that holds after a restart of the phone", (HOME / ".config/sharan-home-failed").exists())
    check("status says so", "failed to start" in status()[0], status())
    command("on")
    (HOME / ".config/sharan-home-trial").unlink(missing_ok=True)
    seen = []
    for _ in range(3):
        seen.append(start())
        sh(f"echo 1 > {RUN}/sharan-home.up", user=True)  # as the home screen does with its first picture
    check(
        "one that drew and ended three times: the original, until the phone starts again",
        seen == ["ours", "ours", "original"]
        and (RUN / "sharan-home-failed").exists()
        and not (HOME / ".config/sharan-home-failed").exists(),
        seen,
    )
    command("restart")
    sh("cp -p /usr/bin/sharan /t/kept && echo broken > /usr/bin/sharan")
    check("a program that cannot be loaded: the original at once", start() == "original", log()[-400:])
    sh("cp -p /t/kept /usr/bin/sharan && touch /usr/bin/sharan")
    check("another program after that: ours again", start() == "ours", log()[-400:])
    command("restart")
    sh("mv /usr/libexec/sharan/start /t/start")
    check("without the start script: the original", start() == "original")
    sh("mv /t/start /usr/libexec/sharan/start")
    for _ in range(3):
        start()
    code, said = command("off")
    check(
        "sharan off works after all that",
        code == 0 and not LINES.joinpath("50-sharan.conf").exists() and status()[0] == "off",
        said,
    )


def offered(file, version="0.1.1-1"):
    """The website offers this file as the newest Camera, with its true size and sum"""
    name = f"sharan-camera-{version}.aarch64.rpm"
    shutil.copy(T / file, T / "server" / name)
    _, sums = sh(f"sha256sum /t/server/{name}")
    (T / "server/latest").write_text(
        f"sharan-camera {version} {(T / 'server' / name).stat().st_size} {sums.split()[0]} {name}\n"
    )
    sh("/usr/bin/systemctl start sharan@check.service; /usr/bin/systemctl start sharan@get-sharan-camera.service")
    return sh("rpm -q sharan-camera")[0] == 0, json.loads(Path("/run/sharan.json").read_text())["error"]


def signatures():
    fresh("new, updates by the helper")
    rpm("new.rpm")
    # every package of the release, as the helper looks at one before it installs it
    for file in sorted((T / "release").glob("*.rpm")):
        code, said = sh(
            f"KEEP=/var/lib/sharan KEY=ec948598; eval \"$(sed -n '/^signed() {{/,/^}}/p' /usr/libexec/sharan/helper)\"; signed {file}"
        )
        check(
            f"the helper takes the signature of {file.name}",
            code == 0,
            sh(f"rpmkeys --dbpath /var/lib/sharan/keys -Kv {file}")[1],
        )
    code, said = sh("rpmkeys --dbpath /var/lib/sharan/keys --checksig -v /t/new.rpm")
    print(said, flush=True)
    check(
        "rpm on the phone's side finds our signature on the new package good",
        code == 0 and re.search(r"Header V4 RSA/SHA256 Signature, key ID ec948598: OK", said),
        said,
    )
    for file, why in (
        ("app-unsigned.rpm", "without a signature"),
        ("app-stranger.rpm", "signed with another key"),
        ("app-changed.rpm", "changed after it was signed"),
    ):
        there, error = offered(file)
        # one that was changed does not even say its name any more: "damaged"
        check(
            f"a package {why} is refused",
            not there and ("not signed by Sharan" in error or "changed" in why and error),
            error,
        )
        print(
            "   ",
            sh(f"rpmkeys --dbpath /var/lib/sharan/keys --checksig -v /t/{file}")[1].replace("\n", "\n    "),
            flush=True,
        )
    check(
        "only https was asked for",
        "curl" in log() and all("--proto =https" in x and SITE in x for x in log().split("\n") if x.startswith("curl")),
    )
    there, error = offered("app-signed.rpm")
    check("a package with our signature is installed", there and error == "", error)
    (T / "log").write_text("")
    there, error = offered("app-signed.rpm", "0.1.0-1")
    check("an older one is not even fetched", there and error == "" and ".rpm" not in log(), log())
    sh("rpm -e sharan-camera")


def words_rpm():
    return next(f"release/{f.name}" for f in (T / "release").glob("sharan-words-*.rpm"))


def lists():
    """How many of the keyboard's word lists are there"""
    return len([f for f in WORDS.glob("*.json") if f.name != "fold.json"])


def owners(file):
    return sorted(sh(f"rpm -qf --qf '%{{NAME}}\\n' {file}")[1].split())


def offer(name):
    """What the page in Sharan Settings reads about this package"""
    state = json.loads(Path("/run/sharan.json").read_text())
    return next((p for p in state["programs"] if p["name"] == name), {}), state["error"]


def served():
    """The website offers this release, as server.py made it"""
    for f in (T / "release").iterdir():
        if f.is_file():
            shutil.copy(f, T / "server" / f.name)


def words():
    fresh("0.2.4 with the word lists -> sharan-words, then the new sharan (the order of the new helper)")
    rpm("old-words.rpm")
    had, en = lists(), WORDS / "en.json"
    check(f"0.2.4 holds {had} word lists", had > 30 and owners(en) == ["sharan"], owners(en))
    rpm(words_rpm())
    check("sharan-words beside it: every list is there, both packages hold it", lists() == had, owners(en))
    check("both packages hold the same files", owners(en) == ["sharan", "sharan-words"], owners(en))
    rpm("new.rpm")
    check(
        "the new sharan: every list is there, sharan-words alone holds it",
        lists() == had and owners(en) == ["sharan-words"],
    )
    check("fold.json stays with sharan: the emoji search needs it", owners(WORDS / "fold.json") == ["sharan"])
    code, said = sh("rpm -e sharan")
    later()
    check(
        "sharan removed: the word lists stay in their package, nothing else",
        code == 0 and lists() == had and not remains(),
        f"{said} {remains()}",
    )
    code, said = sh("rpm -e sharan-words")
    check(
        "sharan-words removed: not even a folder is left",
        code == 0 and not os.path.lexists("/usr/share/sharan-home"),
        said,
    )

    fresh("0.2.4 updates itself with its own helper, which knows no sharan-words")
    rpm("old-words.rpm")
    served()
    sh("/usr/bin/systemctl start sharan@check.service")
    sh("/usr/bin/systemctl start sharan@get-sharan.service")
    _, error = offer("sharan")
    version = sh("rpm -q --qf '%{VERSION}-%{RELEASE}' sharan")[1]
    check("the helper of 0.2.4 installs the new sharan", new_version() == version and error == "", f"{version} {error}")
    check("and the word lists are gone with 0.2.4", lists() == 0, lists())
    words_offer, _ = offer("sharan-words")
    check(
        "Settings offers Keyboard Words to install",
        words_offer.get("installed") == "" and words_offer.get("new"),
        words_offer,
    )
    sh("/usr/bin/systemctl start sharan@get-sharan-words.service")
    check(
        "installed there: the lists are back",
        lists() > 30 and offer("sharan-words")[0].get("installed") and offer("sharan-words")[1] == "",
        offer("sharan-words"),
    )

    fresh("0.2.4, and the new helper gets sharan: sharan-words comes first")
    rpm("old-words.rpm")
    had = lists()
    served()
    sh("/usr/bin/systemctl start sharan@check.service")
    sh(
        "rpm2cpio /t/new.rpm | cpio -i --quiet --to-stdout ./usr/libexec/sharan/helper > /t/helper && chmod 755 /t/helper"
    )
    (T / "log").write_text("")
    sh("/t/helper do get-sharan")  # what the unit would start, with the new helper
    fetched = [x.split()[-1] for x in log().split("\n") if x.startswith("curl") and ".rpm" in x]
    check(
        "sharan-words is fetched first, then sharan",
        len(fetched) == 2 and "sharan-words-" in fetched[0] and "/sharan-0" in fetched[1],
        fetched,
    )
    version = sh("rpm -q --qf '%{VERSION}-%{RELEASE}' sharan")[1]
    check(
        "both are installed, every list is there, held by sharan-words alone",
        version == new_version() and lists() == had and owners(WORDS / "en.json") == ["sharan-words"],
        f"{version} {lists()} {offer('sharan')[1]}",
    )

    fresh("new, installed by hand from the website: the lists come with the first update")
    rpm("new.rpm")
    check("no word lists yet, the keyboard's other files are there", lists() == 0 and (WORDS / "fold.json").exists())
    served()
    sh("/usr/bin/systemctl start sharan@check.service")
    words_offer, _ = offer("sharan-words")
    check(
        "the first check offers Keyboard Words",
        words_offer.get("installed") == "" and words_offer.get("new"),
        words_offer,
    )
    sh("/usr/bin/systemctl start sharan@get-sharan.service")
    check(
        "getting sharan, which is up to date, brings the lists",
        lists() > 30 and offer("sharan-words")[0].get("installed") and offer("sharan")[1] == "",
        offer("sharan-words"),
    )


def new_version():
    return sh("rpm -qp --qf '%{VERSION}-%{RELEASE}' /t/new.rpm 2> /dev/null")[1]  # without rpm's word about the key


SCENARIOS = [public, public_off, full, full_off, fails, signatures, words, source]

if __name__ == "__main__":
    if sys.argv[1:2] != ["inside"]:
        sys.exit(outside(Path(sys.argv[1]), sys.argv[2:]))
    prepare()
    for part in SCENARIOS:
        if not sys.argv[2:] or part.__name__ in sys.argv[2:]:
            try:
                part()
            except Exception as error:  # noqa: BLE001    the table must come all the same
                check(f"ran to its end ({part.__name__})", False, repr(error))
    wide = max(len(r[0]) for r in rows)
    print("\n" + "\n".join(f"{'ok  ' if good else 'FAIL'} | {name:{wide}} | {what}" for name, what, good in rows))
    bad = sum(not good for _, _, good in rows)
    print(f"\n{len(rows)} checks, {bad} failed")
    sys.exit(1 if bad else 0)
