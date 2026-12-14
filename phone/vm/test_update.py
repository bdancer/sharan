"""uv run --no-project python test_update.py <release folder> [stand-in]     the new package under the phone's own systemd

The virtual phone (image.py: the public packages of the system in qemu, with a small program in the place of the original home
screen) gets version 0.2.0 from ../build/public-9, turns the home screen on, and is updated to the package of the release
folder (made by ../package/server.py). Our home screen cannot draw there, so it is the one that fails: what is tried is that
the phone gets the original back by itself, also after a restart, that `sharan off` works, what the phone's user may start
and what not, an update that the helper fetches and checks, and the removal. With the stand-in of ../../home (the same switch
without a screen, build/aarch64-test/bin/stand-in, which `check.py phone` also puts into its $OUT) there is a home screen that
comes up as well: started again four times it stays, and switched off it gives the colors of the original apps back. The look
in the original apps is turned on and off too, when the image's files are the ones it is made for.
"""

import io
import shlex
import subprocess
import sys
import tarfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
FOLDER, IMAGE = "sharan-test/phone", "sharan-vm"  # as image.py names them
OLD = HERE.parent / "build/public-9"
SESSION = (
    "export XDG_RUNTIME_DIR=/run/user/100000 DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/100000/dbus/user_bus_socket; "
)
bad = []


COLORS = """# The settings that our home screen writes when it gives the original apps its colors (home/qml/Dress.qml), and what is there
T=/desktop/jolla/theme
if [ "$1" = set ]; then
    dconf write /apps/phone-home/ambience "'{\\"theirs\\":[\\"#ffffffff\\",\\"#ffbababa\\",\\"#fffe9a80\\",\\"#ffc47662\\",0],\\"ours\\":[\\"#ff111111\\",\\"#ff222222\\",\\"#ff333333\\",\\"#ff444444\\",1]}'"
    dconf write /apps/phone-home/colors "'whole'"
    dconf write $T/color/primary "'#ff111111'"; dconf write $T/color/secondary "'#ffabcdef'"      # the second one: changed by hand since
    dconf write $T/color/highlight "'#ff333333'"; dconf write $T/color/secondaryHighlight "'#ff444444'"; dconf write $T/color_scheme 1
    dconf write $T/color/error "'#ffff0000'"
fi
for k in $T/color/primary $T/color/secondary $T/color/highlight $T/color/secondaryHighlight $T/color_scheme $T/color/error /apps/phone-home/ambience /apps/phone-home/colors; do
    echo "$(dconf read $k)"
done | tr '\\n' ' '
"""


GIVEN = [
    "'#ffffffff'",
    "'#ffabcdef'",
    "'#fffe9a80'",
    "'#ffc47662'",
    "0",
]  # what colors.sh shows when they are given back


def look(v, user, check):
    """Sharan's look in the original apps: the folders that the session gets, the guard, the session that starts again"""
    made_for, boot = v.run("cat /usr/share/sharan/made-for"), v.boot_id()
    home = "$(pgrep -f '^/usr/bin/lipstick ' | head -1)"
    beside = "$(systemctl show -p MainPID autologin@100000 | cut -d= -f2)"
    mounted = "grep ' /usr/share/lipstick-jolla-home-qt5 ' /proc/{}/mountinfo | grep -c sharan"
    lines = "wc -l < /home/defaultuser/stub-log"
    again = "! systemctl is-active -q sharan-live && systemctl is-active -q user@100000 && [ $({}) -gt {} ]"
    # the image has the phone's files in the look's folders, and the number of an older system
    v.run(f"cp /etc/os-release /root/os-release; sed -i 's/^VERSION_ID=.*/VERSION_ID={made_for}/' /etc/os-release")
    seen = int(v.run(lines))
    said = v.run("sharan skin on; echo code $?", 900)
    if "Nothing is changed" in said:
        print(f"the look is not tried here: {said}\n{v.run('head -5 /var/lib/sharan/changed')}", flush=True)
    else:
        print(
            f"skin on: {said}; the session starts again after {v.until(again.format(lines, seen), 900):.0f} s",
            flush=True,
        )
        v.run("sleep 20")
        check(
            "the look is on: the home screen of the new session sees our files",
            "OURS" in (said := v.run("tail -1 /home/defaultuser/stub-log")),
            said,
        )
        check(
            "so does what starts beside the session",
            v.run(mounted.format(home)) == "1" and v.run(mounted.format(beside)) == "1",
        )
        check("the guard runs", v.run("systemctl is-active sharan-guard") == "active")
        check("status says so", "skin on" in (said := user("sharan status")), said)
        seen = int(v.run(lines))
        said = v.run("sharan skin off; echo code $?", 900)
        v.until(again.format(lines, seen), 900)
        v.run("sleep 20")
        check(
            "the look is off: the original files again",
            "JOLLA" in (said := v.run("tail -1 /home/defaultuser/stub-log")),
            said,
        )
        check(
            "in the session and beside it", v.run(mounted.format(home)) == "0" and v.run(mounted.format(beside)) == "0"
        )
        check("the phone did not restart for any of it", v.boot_id() == boot)
    v.run("cat /root/os-release > /etc/os-release")


def working(v, user, check, original):
    """A home screen that comes up: the stand-in of home/test, the same switch without a screen, in the place of the program"""
    ours = "readlink /proc/$(su -l defaultuser -c 'XDG_RUNTIME_DIR=/run/user/100000 systemctl --user show -p MainPID lipstick.service' | cut -d= -f2)/exe"
    get = "cd /root && curl -sfO https://sailfish.bnblab.io/stand-in"
    said = v.run(
        f"{get} && mv /usr/bin/sharan /root/sharan.real && install -m 2755 -g privileged stand-in /usr/bin/sharan; echo code $?"
    )
    check("the stand-in is in the place of the program", said.endswith("code 0"), said)
    print("colors as our home screen sets them:", user("sh /tmp/colors.sh set"), flush=True)
    print(user("sharan on"), flush=True)
    v.until(f'[ "$({ours})" = /usr/bin/sharan ] && [ -e /run/user/100000/sharan-home.up ]', 120)
    user("echo keep > $XDG_RUNTIME_DIR/stand-in; sleep 2; rm $XDG_RUNTIME_DIR/stand-in")
    check(
        "a home screen that comes up, and Keep: it stays",
        "is on" in (said := user("sharan status")) or said.startswith("on"),
        said,
    )
    for n in range(4):  # more than the start script lets pass when they are failures
        user("systemctl --user restart lipstick.service")
        v.run("sleep 8")
        said = v.run(f"{ours}; cat /run/user/100000/sharan-home-starts 2>/dev/null | wc -l")
        check(
            f"started again, time {n + 1}: ours, a stop that was asked for is not counted",
            said.split() == ["/usr/bin/sharan", "1"],
            said,
        )
    said = user("sharan off")
    original("the one that works, switched off: the original", 120)
    said = user("sh /tmp/colors.sh")
    check(
        "its colors are given back, but not the one that was changed by hand since",
        said.split() == GIVEN,
        said,
    )
    said = v.run("mv -f /root/sharan.real /usr/bin/sharan; ls -ln /usr/bin/sharan")
    check("the program is in its place again", "rwxr-sr-x" in said, said)


def phone(new, works):
    """In the container"""
    import shutil

    import lib
    from vm import VM

    shutil.copy("/w/base.img", "/tmp/phone.img")
    lib.serve("now")
    v = VM("/tmp/phone.img")
    v.up()
    v.run("sleep 20")

    def check(what, ok, said=""):
        print("ok  " if ok else "FAIL", what if ok else f"{what}:\n{said}", flush=True)
        if not ok:
            bad.append(what)

    def user(command, seconds=180):
        return v.run(f"su -l defaultuser -c {shlex.quote(SESSION + command)}", seconds)

    def home():
        """The program that is the home screen now, and whether its unit is up"""
        return user(
            "echo $(readlink /proc/$(systemctl --user show -p MainPID lipstick.service | cut -d= -f2)/exe) $(systemctl --user is-active lipstick.service)"
        )

    def original(what, seconds=900):
        end = time.time() + seconds
        while (said := home()) != "/usr/bin/lipstick active" and time.time() < end:
            time.sleep(5)
        check(
            what,
            said == "/usr/bin/lipstick active",
            said + "\n" + user("sharan status; systemctl --user status lipstick.service | head -20"),
        )
        check(
            f"{what}: the session is the same, the phone did not restart",
            v.run("systemctl is-active user@100000") == "active" and v.boot_id() == boot,
        )

    def get(name):
        return v.run(
            f"cd /root && curl -sfO https://sailfish.bnblab.io/{name} && rpm -U --nodeps {name}; echo code $?", 600
        )

    boot = v.boot_id()
    check("the virtual phone starts with the original home screen", home() == "/usr/bin/lipstick active", home())

    said = get("old.rpm")
    check("0.2.0 is installed", "code 0" in said, said)
    print(user("sharan-home on"), flush=True)
    v.run("sleep 60")
    print("with 0.2.0 on:", home(), flush=True)
    was = v.run("cat /home/defaultuser/.config/systemd/user/lipstick.service.d/50-sharan.conf")

    said = get(new)
    check("the update is installed", "code 0" in said, said)
    print("what rpm and the package's scripts said:", said, flush=True)
    check("the timer for updates runs", v.run("systemctl is-active sharan-daily.timer") == "active")
    check(
        "no unit of ours has failed",
        "sharan"
        not in (
            said := v.run(
                "systemctl --failed --no-legend; su -l defaultuser -c 'XDG_RUNTIME_DIR=/run/user/100000 systemctl --user --failed --no-legend'"
            )
        ),
        said,
    )
    check(
        "the key for updates is stored",
        "ec948598"
        in (
            said := v.run(
                "rpmkeys --dbpath /var/lib/sharan/keys --list 2>&1 || rpm --dbpath /var/lib/sharan/keys -qa gpg-pubkey"
            )
        ),
        said,
    )
    original("a home screen that cannot draw: the original comes by itself")
    print(user("sharan status"), flush=True)
    now = v.run("cat /home/defaultuser/.config/systemd/user/lipstick.service.d/50-sharan.conf")
    print("the start line:", "as 0.2.0 wrote it" if now == was else now, flush=True)
    check(
        "it is written down that ours failed",
        v.run("ls /home/defaultuser/.config/sharan-home-failed /run/user/100000/sharan-home-failed 2>/dev/null") != "",
    )

    v.reboot()
    v.run("sleep 20")
    boot = v.boot_id()
    original("after a restart of the phone, with the switch still on: the original")

    said = user("sharan on")
    print(said, flush=True)
    check(
        "sharan on writes today's start line",
        "/usr/libexec/sharan/start"
        in (said := v.run("cat /home/defaultuser/.config/systemd/user/lipstick.service.d/50-sharan.conf")),
        said,
    )
    original("turned on again, it fails again: the original comes by itself")
    v.run("cd /tmp && curl -sfO https://sailfish.bnblab.io/colors.sh && chmod 644 colors.sh")
    user("sh /tmp/colors.sh set")  # as our home screen had left them before it failed
    said = user("sharan off")
    check(
        "sharan off takes the switch away",
        v.run("ls /home/defaultuser/.config/systemd/user/lipstick.service.d/ | grep -c sharan") == "0",
        said,
    )
    original("after sharan off: the original", 120)
    said = user("sh /tmp/colors.sh")
    check(
        "sharan off gives the colors of the original apps back, though the original was the one that ran",
        said.split() == GIVEN,
        said,
    )

    if works:
        working(v, user, check, original)

    # what the phone's user may start (sharan.rules), with the phone's own polkit
    said = user("systemctl --no-ask-password start sharan-do@check.service; echo code $?")
    check("the phone's user may look for updates", said.endswith("code 0"), said)
    check(
        "the list came from our address",
        (said := v.run("grep -c . /var/lib/sharan/latest; cat /run/sharan.json")).startswith("4"),
        said,
    )
    said = user("systemctl --no-ask-password start sharan-do@boot.service; echo code $?")
    check("and may start nothing else of the helper", not said.endswith("code 0"), said)
    said = user("sharan skin on")
    check(
        "skin on, on another version of the system: it says so",
        "5.2.0.22" in said or "Nothing is changed" in said,
        said,
    )
    check(
        "and nothing is changed", v.run("ls /var/lib/sharan/skin /run/sharan 2>/dev/null") == "" and v.boot_id() == boot
    )
    look(v, user, check)

    said = v.run(
        "cd /root && curl -sfO https://sailfish.bnblab.io/camera-old.rpm && rpm -U --nodeps camera-old.rpm; echo code $?",
        300,
    )
    check("an older Camera is installed", "code 0" in said, said)
    lacks = v.run(
        "curl -sf https://sailfish.bnblab.io/$(grep '^sharan-camera ' /var/lib/sharan/latest | cut -d' ' -f5) -o /root/c.rpm && rpm -U --test /root/c.rpm 2>&1",
        300,
    )
    said = user("systemctl --no-ask-password start sharan-do@get-sharan-camera.service; echo code $?", 600)
    is_now = v.run("rpm -q sharan-camera; cat /run/sharan.json")
    if "is needed by" in lacks:
        print(f"this machine lacks what the Camera asks for, so the phone's rpm refuses it:\n{lacks}", flush=True)
        check(
            "the helper says that the phone did not accept it, and the old one stays",
            "did not accept" in is_now and "0.1.1" in is_now,
            is_now,
        )
    else:
        check(
            "the helper fetched, checked and installed the newer Camera",
            "0.1.1" not in is_now.splitlines()[0],
            said + "\n" + is_now,
        )

    said = v.run("rpm -e sharan sharan-camera; echo code $?", 400)
    check("removed", "code 0" in said, said)
    v.run("sleep 20")
    said = v.run(
        "ls -d /run/sharan* /var/lib/sharan /usr/share/sharan /usr/share/sharan-home /usr/libexec/sharan /usr/bin/sharan* 2>/dev/null"
    )
    check("nothing of it is left in the system", said == "", said)
    original("after the removal: the original", 120)
    v.off()
    print(f"\n{len(bad)} failed: {', '.join(bad)}" if bad else "\nall ok")
    raise SystemExit(1 if bad else 0)


def main():
    release = Path(sys.argv[1]).resolve()
    new = next(release.glob("sharan-[0-9]*.rpm"))
    buf = io.BytesIO()
    with tarfile.open(fileobj=buf, mode="w") as tar:
        tar.add(next(OLD.glob("sharan-[0-9]*.rpm")), "source/now/old.rpm")
        tar.add(next(OLD.glob("sharan-camera-[0-9]*.rpm")), "source/now/camera-old.rpm")
        for f in (new, next(release.glob("sharan-camera-[0-9]*.rpm")), release / "latest"):
            tar.add(f, f"source/now/{f.name}")
        for n in (Path(__file__).name, "vm.py", "lib.py"):
            tar.add(HERE / n, n)
        (script := tarfile.TarInfo("source/now/colors.sh")).size = len(COLORS.encode())
        tar.addfile(script, io.BytesIO(COLORS.encode()))
        if sys.argv[2:]:
            tar.add(sys.argv[2], "source/now/stand-in")
    inside = f"cd /tmp && tar x && exec timeout 3000 python3 -u {Path(__file__).name} inside {new.name}{' works' * bool(sys.argv[2:])}"
    command = f"cd {FOLDER} && docker run --rm -i -v $PWD:/w:ro {IMAGE} sh -c {shlex.quote(inside)}"
    raise SystemExit(subprocess.run(["ssh", "cachyos", command], check=False, input=buf.getvalue()).returncode)


if __name__ == "__main__":
    if sys.argv[1:2] == ["inside"]:
        phone(sys.argv[2], len(sys.argv) > 3)
    else:
        main()
