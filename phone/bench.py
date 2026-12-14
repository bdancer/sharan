# /// script
# dependencies = ["pillow", "fonttools"]
# ///
"""Drives the test copy of the home screen on the phone (it runs in its own window, the real one is untouched).

uv run bench.py send             build everything and send what has changed (not on the screen yet)
uv run bench.py all              start it, open every look in looks.py once, say what breaks the rules of DESIGN.md, end it
uv run bench.py all home +users  only these; "+name" also takes a picture, "+" alone of all of them; then
uv run bench.py fetch            brings the pictures to build/shots
                                 After an edit the checks on the PC are enough; after some edits the looks they touch; "all" before a round ends.
uv run bench.py start            send, start and leave it open for js, shot, measure, app
uv run bench.py js "<code>"...   run code in it (see Remote.qml); "wait 500" waits; prints the answers
                                 "swipe x y X Y ms hold pause" or "tap x y hold" touches the phone's screen, in mock units
uv run bench.py shot <name>...   save what it shows to build/shots/
uv run bench.py measure [program] what breaks the rules of DESIGN.md on the open screen, see Ruler.qml
uv run bench.py check            load every file of ours once and name the ones with mistakes
uv run bench.py sample           the made-up notifications and home screen again, see sample.js
uv run bench.py stop
"""

import io
import json
import os
import re
import struct
import subprocess
import sys
import tarfile
import time
from pathlib import Path

import silica
import texts
from patch import build

HERE = Path(__file__).parent
B = HERE / "build"
R = "/home/defaultuser/phone-home"


def ssh(cmd, data=None):
    return ssh_raw(cmd, data).decode("utf-8", "replace")


def ssh_raw(cmd, data=None, check=False):
    p = subprocess.run(["ssh", "jolla", cmd], check=False, input=data, capture_output=True)
    if check and p.returncode:  # a release must not go on after a mistake
        sys.exit(
            f"FAILED on the phone ({p.returncode}): {p.stdout.decode(errors='replace')}{p.stderr.decode(errors='replace')}"
        )
    return p.stdout


def push(folder, target, check=False):
    """Replaces a folder on the phone; only our own ones inside ~/phone-home."""
    assert re.fullmatch(
        re.escape(R) + r"/(ui|fonts|over|settings|original|release/(ui|over|fonts|settings))", target
    ), target
    buf = io.BytesIO()
    with tarfile.open(fileobj=buf, mode="w:gz") as t:
        t.add(folder, arcname=".")
    ssh_raw(f"rm -rf {target}; mkdir -p {target} && tar xzf - -C {target}", buf.getvalue(), check)


def parts():
    """Our versions of the parts that Jolla's apps share, laid over copies of Jolla's folders (apps started later use them)."""
    push(B / "fonts", R + "/fonts")
    push(B / "over", R + "/over")
    # qml/ is searched before /usr/lib64/qt5/qml; the programs' own folders are in share/
    ssh(f"""cd {R} || exit 1; rm -rf /home/defaultuser/phone-home/qml /home/defaultuser/phone-home/share; mkdir -p qml share
        while read n d; do case $d in /usr/lib64/qt5/qml/*) t=qml/${{d#/usr/lib64/qt5/qml/}};; *) t=share/${{d#/usr/share/}};; esac
        mkdir -p ${{t%/*}}; cp -dR $d $t; cp -r over/$n/. $t/; done < over/places
        # the dialogs without their windows, see FakeDialog.qml
        for d in share/lipstick-* share/sailfish-installationhandler; do cp -r $d ui/${{d#share/}}; done; find ui/lipstick-* ui/sailfish-installationhandler -name "*.qml" | xargs sed -i 's#^SystemDialog {{#Our.FakeDialog {{#; s#^ *import QtQuick 2.*#&\\nimport "file:///home/defaultuser/phone-home/ui/home" as Our#'
        # this part is inside the alarm's program: a stand-in, so that its dialogs can be shown in another one
        mkdir -p qml/com/jolla/alarmui; printf 'module com.jolla.alarmui\\nsingleton AlarmDialogStatus 1.0 AlarmDialogStatus.qml\\n' > qml/com/jolla/alarmui/qmldir; printf 'pragma Singleton\\nimport QtQuick 2.6\\nQtObject {{}}\\n' > qml/com/jolla/alarmui/AlarmDialogStatus.qml
        # a ruler in every app, see Ruler.qml
        sed -i 's#^    id: window$#&\\n    Loader {{ source: "file:///home/defaultuser/phone-home/ui/home/Ruler.qml"; onLoaded: item.window = window }}#' qml/Sailfish/Silica/ApplicationWindow.qml; grep -c Ruler.qml qml/Sailfish/Silica/ApplicationWindow.qml""")
    # trace.c sends every program here for its texts
    ssh(f"rm -f /tmp/share; ln -s {R}/share /tmp/share")
    # the pages of these programs are shown in other ones, which don't load their texts: the words go into the pages
    sed, quote = [], lambda w: re.sub(r"([\\#&])", r"\\\1", json.dumps(w, ensure_ascii=False))
    for f in (
        "alarm-ui",
        "sailfish-installationhandler",
        "sailfish_components_webview_pickers_qt5",
        "sailfish_components_webview_popups_qt5",
    ):
        for _, m in texts.messages(dict(texts.sections((texts.OUT / f"{f}-en_US.qm").read_bytes()))[texts.MESSAGES]):
            name, words = (
                next(p.decode() for t, p in m if t == 6),
                [quote(p.decode("utf-16-be")) for t, p in m if t == 3],
            )
            sed.append(rf's#qsTrId\("{name}"\)#{words[-1]}#g')
            sed.append(rf's#qsTrId\("{name}", ([a-z.]+)\)#(\1 == 1 ? {words[0]} : {words[-1]}).replace("%n", \1)#g')
    ssh(
        f"cat > {R}/words.sed; cd {R} && find share/jolla-alarm-ui share/sailfish-installationhandler ui/sailfish-installationhandler qml/Sailfish/WebView -name '*.qml' | xargs sed -i -E -f words.sed",
        "\n".join(sed).encode(),
    )


FINGER = []


def finger():
    """One open line to the touch driver, so events arrive when they are sent and not in one lump."""
    if not FINGER:
        p = subprocess.Popen(
            ["ssh", "jolla", "echo ready; exec cat > /dev/input/event5"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            bufsize=0,
        )
        assert p.stdout.readline().strip() == b"ready"
        time.sleep(1.5)
        FINGER.append(p)
    return FINGER[0]


def touch(x, y, X=None, Y=None, ms=0, hold=30, pause=0):
    """A real touch on the phone's screen (1031 x 2272), so it goes to whatever is in front."""
    X, Y, k = x if X is None else X, y if Y is None else Y, 1032 / 387
    j = int(time.time() * 10) % 7  # the driver drops values equal to the last ones, so no two touches may be the same
    ev = lambda *e: b"".join(struct.pack("<qqHHi", 0, 0, *i) for i in e + ((0, 0, 0),))
    p = finger()
    at = lambda a, b: ((3, 0x35, int(a * k) + j), (3, 0x36, int(b * k) + j), (3, 0x30, 8 + j), (3, 0x3A, 50 + j))
    p.stdin.write(ev((3, 0x2F, 0), (3, 0x39, int(time.time() * 10) % 60000), (1, 0x14A, 1), *at(x, y)))
    time.sleep(pause / 1000)
    t = time.time()
    while ms and time.time() - t < ms / 1000:
        f = (time.time() - t) / (ms / 1000)
        p.stdin.write(ev(*at(x + (X - x) * f, y + (Y - y) * f)))
        time.sleep(0.011)
    p.stdin.write(ev(*at(X, Y)))
    time.sleep(hold / 1000)
    p.stdin.write(ev((3, 0x2F, 0), (3, 0x39, -1), (1, 0x14A, 0)))
    time.sleep(0.5)


def run(steps):
    for s in steps:
        w = s.split()
        if w[0] in ("swipe", "tap"):
            n = [float(i) for i in w[1:]]
            xy = n[:2]
            assert 24 < xy[0] < 363 and 24 < xy[1] < 828, (
                "too close to the edge: the phone's own gestures would take it"
            )
            ssh(
                "dbus-send --system --type=method_call --dest=com.nokia.mce /com/nokia/mce/request com.nokia.mce.request.req_display_blanking_pause"
            )
            if "true" not in js(["root.active"], quiet=True):
                js(["root.raise(); root.requestActivate(); 1", "wait 900"], quiet=True)
                assert "true" in js(["root.active"], quiet=True), (
                    "the test window is not in front: not touching the screen"
                )
            touch(*n) if w[0] == "swipe" else touch(n[0], n[1], hold=n[2] if len(n) > 2 else 60)
        else:
            js([s])


def js(codes, quiet=False):
    script = f"cd {R}; n=$(wc -l < log); "
    for i, c in enumerate(codes):
        if c.startswith("wait "):
            script += f"sleep {int(c[5:]) / 1000}; "
        else:
            c = (c + f" //{time.time()}{i}").replace("'", "'\\''")
            script += (
                f"printf %s '{c}' > cmd.tmp; k=$(grep -c REMOTE log); mv cmd.tmp cmd.js; "
                + UNTIL.format(40, "[ $(grep -c REMOTE log) -gt $k ]")
                + "; "
            )
    out = ssh(
        script + "tail -n +$((n+1)) log | grep -vE 'library|DBus error|ServiceUnknown|dbus-daemon|^$' | cut -c1-9000"
    )
    if "REMOTE" not in out and any(not c.startswith("wait ") for c in codes):
        # a test copy that is busy for ever makes the phone say "not responding": end exactly that process
        print(
            ssh(
                "sleep 5; p=$(pgrep -f '^\\./lipstick' | head -1); [ -n \"$p\" ] || { echo 'the test copy is not running'; exit; }; a=$(cut -d' ' -f14 /proc/$p/stat); sleep 1; "
                'b=$(cut -d\' \' -f14 /proc/$p/stat); if [ $((b - a)) -gt 80 ]; then kill -9 $p; echo "STOPPED the test copy ($p): it was busy and did not answer"; else echo "no answer from the test copy ($p), used $((b - a))% of a core"; fi'
            ).strip()
        )
        sys.exit(1)
    if not quiet:
        print(out.strip())
    return out


UNTIL = "i=0; until {1}; do sleep .05; i=$((i+1)); [ $i -gt {0} ] && break; done"  # 20 tries a second
STOP = (
    f"pkill -f '^\\./lipstick|^{R}/bin/|^\\./jolla-settings'; "
    + UNTIL.format(40, "! pgrep -f '^\\./lipstick' > /dev/null")
    + "; pkill -9 -f '^\\./lipstick'; "
    # the torch is switched by a program of its own, which would go on after the test copy
    "for p in $(pgrep -f droidmedia-flashlight); do tr '\\0' '\\n' < /proc/$p/environ | grep -q '^DBUS_SESSION_BUS_ADDRESS=.*=/tmp/dbus-' && kill $p; done; rm -f /home/defaultuser/phone-home/cmd.js; "
    # the notifications of earlier runs
    "N=/home/defaultuser/phone-home/run/home/.local/share/system/privileged/Notifications/notifications.db; rm -f $N $N-wal $N-shm; mkdir -p ~/phone-home/shots/all ~/phone-home/jobs; "
)
# starts it and waits until it answers; then the surroundings the programs inside it need
LAUNCH = (
    STOP
    + f"cd {R}; sh run-nested.sh > log 2>&1 < /dev/null & cd {R}; "
    + UNTIL.format(300, "grep -q 'REMOTE ready' log 2> /dev/null")
    + "; "
    "tr '\\0' '\\n' < /proc/$(pgrep -f '^\\./lipstick')/environ | grep -E 'BUS|XDG|WAYLAND|HOME|QML2|FONTCONFIG|^LANG|LD_LIB' | sed \"s/=/='/; s/$/'/; s/^/export /\" > env; "
)


MOTION = int(os.environ.get("MOTION", "0"))


def send():
    """Builds everything and puts it on the phone, if it has changed. Nothing shows on the screen: no turn needed."""
    import hashlib

    import settings

    build(B / "ui", test=True)
    silica.build(B / "over")
    silica.fonts(B / "fonts")
    settings.build(B / "settings-test", R + "/ui/home")  # like the real one, but it opens the pages of our folder
    for f in (B / "settings-test/entries").glob("*.json"):
        f.write_text(
            f.read_text(encoding="utf-8").replace("/usr/share/jolla-settings/", "/tmp/phone-settings/"),
            encoding="utf-8",
            newline="\n",
        )
    h = hashlib.sha1()
    for f in sorted(f for d in ("ui", "over", "fonts", "settings-test") for f in (B / d).rglob("*") if f.is_file()) + [
        HERE / "bench.py",
        HERE / "run-nested.sh",
        HERE / "fonts-test.conf",
        HERE / "trace.c",
    ]:
        h.update(str(f).encode() + f.read_bytes())
    if ssh(f"cat {R}/sent").strip() == h.hexdigest():
        return print("nothing new to send")
    if not (B / "trace.so").exists() or (B / "trace.so").stat().st_mtime < (HERE / "trace.c").stat().st_mtime:
        subprocess.run(
            [
                "uv",
                "run",
                "--no-project",
                "--with",
                "ziglang",
                "python",
                "-m",
                "ziglang",
                "cc",
                "-target",
                "aarch64-linux-gnu.2.28",
                "-shared",
                "-fPIC",
                "-O1",
                str(HERE / "trace.c"),
                "-o",
                str(B / "trace.so"),
                "-ldl",
            ],
            check=True,
        )
    ssh(STOP + f"rm -f {R}/sent")
    push(B / "ui", R + "/ui")
    parts()
    push(B / "settings-test", R + "/settings")
    settings.program()
    subprocess.run(
        ["scp", "-q", str(HERE / "run-nested.sh"), str(HERE / "fonts-test.conf"), str(B / "trace.so"), f"jolla:{R}/"],
        check=False,
    )
    # No animations here: the tests look at what is there in the end. (An endless one of 0 ms would never let go.)
    # To look at the movements themselves: MOTION=1 keeps them, MOTION=10 makes those of the cards ten times as slow.
    if MOTION:
        return ssh(
            f"cd {R}/ui && sed -i -E 's/int slow: 300/int slow: {300 * MOTION}/; s/int calm: 220/int calm: {220 * MOTION}/' home/Look.qml && sed -i 's/duration = 300 /duration = {300 * MOTION} /' main/PeekArea.qml"
        )
    ssh(
        f"cd {R} && find ui qml share settings -name '*.qml' ! -name Ruler.qml ! -name Remote.qml | xargs sed -i -E '/property [a-z]+ duration:/! s/\\bduration: [^;}}]*/duration: 1 /'; echo {h.hexdigest()} > sent"
    )


def everything(args):
    """All looks (looks.py) or the named ones: "all +" with pictures of all, "all home +battery" two looks and a picture of one."""
    import looks

    names, pics = {n.lstrip("+") for n in args if n != "+"}, {n[1:] for n in args if n[0] == "+"}
    jobs = {"lipstick": looks.home(), **{p: f() for p, f in looks.PROGRAMS.items()}}
    unknown = names - {j[0] for l in jobs.values() for j in l}
    assert not unknown, unknown
    for p, l in jobs.items():
        l[:] = [
            j + [1] if j[0][0] != "-" and ("" in pics or j[0] in pics) else j
            for j in l
            if not names or j[0][0] == "-" or j[0] in names
        ]
    jobs = {p: l for p, l in jobs.items() if any(j[0][0] != "-" for j in l)}
    jobs.setdefault("lipstick", looks.home()[:3])  # it wakes up first: on its lock screen no app would be drawn
    jobs = {"lipstick": jobs.pop("lipstick"), **jobs}
    t = time.time()
    script = f"cat > {R}/jobs/all.tgz; cd {R}/jobs; tar xzf all.tgz; cd {R}; " + LAUNCH
    script += "(for i in $(seq 30); do dbus-send --system --type=method_call --dest=com.nokia.mce /com/nokia/mce/request com.nokia.mce.request.req_display_blanking_pause; sleep 20; done) > /dev/null 2>&1 & K=$!; "
    if "lipstick" in jobs:
        script += f"mv jobs/lipstick.js cmd.js; {UNTIL.format(3600, 'grep -q JOBS.DONE log')}; "
    script += "unset ENV; . ./env; export LD_PRELOAD=$PWD/trace.so WAYLAND_DISPLAY=real QT_QPA_PLATFORM=wayland EGL_PLATFORM=wayland QT_LOGGING_TO_CONSOLE=1; "
    for p in jobs:
        if p == "lipstick":
            continue
        run = "./jolla-settings" if p == "jolla-settings" else f"{R}/bin/{p}" + " show" * (p == "store-client")
        if p != "jolla-settings":
            script += f"n=$(ls share | grep -xE '{p}(-jolla)?'); sed \"s#/usr/share/${{n:-translations}}#/tmp/share/${{n:-translations}}#g; s#/usr/share/translations#/tmp/share/translations#g\" /usr/bin/{p} > bin/{p}; chmod +x bin/{p}; "
        if p == "sailfish-browser":  # its home page is a website; the setting of the test copy, never the phone's
            script += f"case $XDG_CONFIG_HOME in {R}/*) dconf write /apps/sailfish-browser/settings/home_page \"'about:blank'\";; esac; "
        script += f"{run} > {p}.log 2>&1 < /dev/null & P=$!; {UNTIL.format(3600, f'grep -q JOBS.DONE {p}.log || ! kill -0 $P 2> /dev/null')}; kill $P; rm -f jobs/{p}.json; "
    script += (
        "kill $K; "
        + "".join(
            f"echo '#### {p}'; grep -vE \"$NOISE\" {'log' if p == 'lipstick' else p + '.log'} | grep -aE 'JOB|REMOTE ERROR|[A-Za-z]+Error|\\.qml|ended|CRASH|^/|^\\./' | cut -c1-20000; "
            for p in jobs
        )
        + STOP
    )
    script = (
        "NOISE='^library|ServiceUnknown|DBus.Error|DBus error|QSqlError|No method with|com.nokia.mce|started'; "
        + script
    )
    buf = io.BytesIO()
    with tarfile.open(fileobj=buf, mode="w:gz") as tar:
        for p, l in jobs.items():
            data = (f"ruler.go({json.dumps(l)})" if p == "lipstick" else json.dumps(l)).encode()
            info = tarfile.TarInfo("lipstick.js" if p == "lipstick" else p + ".json")
            info.size = len(data)
            tar.addfile(info, io.BytesIO(data))
    ssh(f"cat > {R}/all.sh", script.encode())  # too long for a command line of Windows
    out = ssh(f"bash {R}/all.sh", buf.getvalue())
    (B / "all.txt").write_text(out, encoding="utf-8", newline="\n")
    report(out, jobs)
    print(f"{time.time() - t:.0f} s")


# Right as it is: the signs beside the notch (7 from the top, the battery without its per cent), the dialer, the SIM page's wide touch
# area, a text link, and what the system's services (they are not there) complain about
KNOWN = (
    r"icon-status-|'Enter Phone Number'|GAP 17.2 between .*@116,821,180,48|CLOSE -64.4 .*@18,407|GAP 36.8 between Toggle|SMALL 163.4x32.8|ROUND 5.. .*@(19|20),80[78]"
    r"|__silica_applicationwindow_instance|USBMode(Selector)?\b|VpnAgent|PackageKit|CallRecordings not found|ApplicationsGrid.qml:86: ReferenceError: columnCount|FingerEnrollmentProgressPage.qml:\d+: TypeError"  # without its sensor
    # invented texts of the test's dialogs; the date's line box under the clock's; the gallery's service
    r"|LAST WORD may stand alone: '(Allow Maps|The app used|Enter password)|OVER '[\d:]+'@85,102.* and 'Saturday|connecting to the document gallery|CUT 'Notes About|callDialogApplicationWindow is not defined"
)

FOREIGN = (
    r'module "(Jolla\.Email|com\.jolla\.voicecall|com\.jolla\.clock\.private|Calendar\.\w+|org\.pycage\.jollastore|Sailfish\.Browser|FingerTerm|Sailfish\.Homescreen\.UserAgent)" is not installed'
    r"|GalleryService is not a type"
)


def report(out, jobs):
    """What was found, a look a line; a look that gave no answer is named."""
    done, now, took = {}, "start", []
    for line in out.splitlines():
        m = re.search(r"JOB (\[.*\])$", line)
        if line.startswith("####"):
            now = line[5:]
        elif m:
            name, ms, found, measuring = json.loads(m[1])[:4] if m[1].count(",") > 2 else (*json.loads(m[1]), 0)
            if name[0] != "-" or found:
                if name[0] == "-":  # a step in between may still be moving
                    found = [f for f in found if "STILL MOVING" not in f]
                if name == "-files":  # several files in one message; some parts exist only inside their own program
                    found = [w for f in found for w in f.split("\n | ") if not re.search(FOREIGN, w)]
                done.setdefault(name, []).extend(found)
                took.append((ms + measuring, name))
        elif "JOB ==" in line:
            now = line.split("JOB == ")[1]
        elif "JOBS DONE" not in line and not re.search(KNOWN, line):
            print(f"{now}: {line[:220]}")
    for l in jobs.values():
        for j in l:
            if j[0][0] != "-" and j[0] not in done:
                print(f"{j[0]}: NO ANSWER")
    known = 0
    for name, found in done.items():
        for f in found:
            if re.search(KNOWN, f):
                known += 1
            else:
                print(f"{name}: {f}")
    print(known, "known exceptions left out, see KNOWN")
    took.sort()
    print(
        len(done),
        "looks,",
        sum(bool(f) for f in done.values()),
        "with something found; slowest:",
        ", ".join(f"{n} {ms} ms" for ms, n in took[:-6:-1]),
        f"; middle {took[len(took) // 2][0] if took else 0} ms",
    )


def fetch():
    """The pictures of the last "all"; they come as they are drawn and are packed on the way."""
    (B / "shots").mkdir(parents=True, exist_ok=True)
    from PIL import Image

    data = ssh_raw(
        f"cd {R}/shots/all && tar cf - $(find . -newer ../../jobs/all.tgz '(' -name '*.bmp' -o -name '*-over.png' ')' | cut -c3-) | gzip -1"
    )
    with tarfile.open(fileobj=io.BytesIO(data)) as t:
        names = t.getnames()
        for n in names:
            Image.open(io.BytesIO(t.extractfile(n).read())).save(
                B / "shots" / n.replace(".bmp", ".png"), compress_level=1
            )
    for n in names:
        if not n.endswith("-over.png"):
            picture(n[:-4])
    print(len([n for n in names if not n.endswith("-over.png")]), "pictures in build/shots")


def picture(n):
    """Puts the layers of a picture together and draws what the notch and the round corners hide in black."""
    import notch
    import outline
    from PIL import Image, ImageStat

    if not (B / f"shots/{n}.png").exists():
        return print(f"{n}: NO PICTURE, the test copy isn't in front")
    top = Image.open(B / f"shots/{n}.png").convert("RGBA")
    over = B / f"shots/{n}-over.png"
    if over.exists():
        top.alpha_composite(Image.open(over).convert("RGBA"))
        over.unlink()
    top = Image.alpha_composite(Image.new("RGBA", top.size, "black"), top).convert("RGB")
    hidden = outline.visible(top.size).crop((272, 0, 762, 66)).point(lambda v: 255 - v)
    spread = max(
        b - a
        for a, b in ImageStat.Stat(top.crop((272, 0, 762, 66)), hidden.point(lambda v: 255 if v > 250 else 0)).extrema
    )
    if spread > 40:
        print(f"{n}: something is drawn behind the notch? ({spread})")
    top = outline.screen(top)
    top.save(B / f"shots/{n}.png")
    if close := notch.line(n, top):
        print(close)


def app_js(name, code):
    """Runs code in the app in front (by its ruler) and gives its answer."""
    log = f"{R}/{name.split('/')[-1]}.log"
    code = code.replace("'", "'\\''")
    return ssh(
        f"cd {R}; n=$(wc -l < {log}); printf %s '{code} //{time.time()}' > app.tmp; mv app.tmp app.js; for i in 1 2 3 4 5 6; do sleep .8; tail -n +$((n+1)) {log} | grep RULER && break; done"
    )


def main(a):
    if a[0] == "stop":
        ssh(STOP)
    elif a[0] == "send":
        send()
    elif a[0] == "start":
        send()
        print(
            ssh(
                LAUNCH
                + """grep -E 'home/|\\.qml|REMOTE|Error' log | grep -vE 'ServiceUnknown|QSqlError|No method with|com.nokia.mce' | cut -c1-260 | head -40"""
            )
        )
        js(["wake()", (HERE / "sample.js").read_text(encoding="utf-8")])
    elif a[0] == "all":
        send()
        everything(a[1:])
    elif a[0] == "fetch":
        fetch()
    elif a[0] == "sample":
        js([(HERE / "sample.js").read_text(encoding="utf-8")])
    elif a[0] == "js":
        run(a[1:])
    elif a[0] == "check":  # can all our files be loaded?
        import looks

        for _, code in looks.files():
            js([code, "wait 1500"])
    elif a[0] == "app":  # start real apps inside the test copy
        for n in a[1:]:
            # a copy of the program which takes its pages from share/ (our versions)
            n = (
                n
                if "/" in n
                else ssh(
                    f"cd {R}; mkdir -p bin; n=$(ls share | grep -xE '{n}(-jolla)?'); "
                    f'sed "s#/usr/share/${{n:-translations}}#/tmp/share/${{n:-translations}}#g; s#/usr/share/translations#/tmp/share/translations#g" /usr/bin/{n} > bin/{n}; chmod +x bin/{n}; echo {R}/bin/{n}'
                ).strip()
            )
            ssh(
                f"cd {R}; tr '\\0' '\\n' < /proc/$(pgrep -f '^./lipstick')/environ | grep -E 'BUS|XDG|WAYLAND|HOME|QML2|FONTCONFIG|^LANG|LD_LIB' | sed \"s/=/='/; s/$/'/; s/^/export /\" > env; "
                f"unset ENV; . ./env; export LD_PRELOAD=$PWD/trace.so WAYLAND_DISPLAY=real QT_QPA_PLATFORM=wayland EGL_PLATFORM=wayland QT_LOGGING_TO_CONSOLE=1; rm -f {R}/{n.split('/')[-1]}.log; ({n} >> {n.split('/')[-1]}.log 2>&1 < /dev/null &); sleep 4"
            )
        js(
            [
                "[shell.switcher.count, root.appLayer.window ? root.appLayer.window.window.title : 'none', root.homeActive]"
            ]
        )
    elif (
        a[0] == "measure"
    ):  # what breaks the rules of DESIGN.md on the open screen; "measure <program>" asks the app which is in front
        if a[1:]:
            out = app_js(a[1], "ruler.measure(ruler.window)")
        else:
            out = js(["measure()", "wait 300"], quiet=True)
        i = out.find('["')
        found = json.loads(out[i : out.rindex("]") + 1]) if i >= 0 else []
        print("\n".join(found) if found else ("nothing found" if "[]" in out else "NO ANSWER " + out))
    elif a[0] == "appjs":
        print(app_js(a[1], a[2]))
    elif a[0] == "shot":
        for n in a[1:]:
            (B / f"shots/{n}.png").unlink(missing_ok=True)  # a picture which can't be taken must not show the last one
            ssh(f"rm -f {R}/shots/{n}.png {R}/shots/{n}-over.png")
            ssh(
                f"cd {R}; n=$(wc -l < log); printf %s \"grab('{n}') //{time.time()}\" > cmd.tmp; mv cmd.tmp cmd.js; {UNTIL.format(60, f'tail -n +$((n+1)) log | grep -q "grab {n}-over"')}"
            )
            subprocess.run(
                ["scp", "-q", f"jolla:{R}/shots/{n}.png", f"jolla:{R}/shots/{n}-over.png", str(B / "shots")],
                check=False,
                stderr=subprocess.DEVNULL,
            )
            picture(n)


if __name__ == "__main__":
    (B / "shots").mkdir(parents=True, exist_ok=True)
    main(sys.argv[1:])
