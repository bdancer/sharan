# /// script
# dependencies = ["pillow", "fonttools", "resvg-py", "playwright", "ziglang", "cargo-zigbuild"]
# ///
"""uv run --no-project test_package.py [install]     the package of build/package/rpms on the virtual phone: installed, updated, off, on, after a
restart of the phone, with a home screen that ends, and removed. Nothing but the one test of that name restarts the phone.

With "install" only the first part. Needs ssh cachyos, where it makes the virtual phone the first time (image.py); everything else
is in a container that is gone afterwards.
"""

import io
import subprocess
import sys
import tarfile
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
bad = []


def phone(now, new, only):
    """In the container"""
    import shutil

    import lib
    from vm import VM

    shutil.copy("/w/base.img", "/tmp/phone.img")
    lib.serve("now")
    v = VM("/tmp/phone.img")
    v.up()
    v.run("sleep 20")

    def expect(what, wanted, got):
        ok = wanted in got if isinstance(wanted, str) else got == wanted[0]
        print("ok  " if ok else "FAIL", what if ok else f"{what}: {wanted!r} expected, but\n{got}", flush=True)
        if not ok:
            bad.append(what)

    def mounted(unit):
        pid = (
            "$(pgrep -f '^/usr/bin/lipstick ' | head -1)"
            if unit == "user"
            else "$(systemctl show -p MainPID autologin@100000 | cut -d= -f2)"
        )
        return v.run(f"grep ' /usr/share/lipstick-jolla-home-qt5 ' /proc/{pid}/mountinfo | grep -c sharan")

    def look(name, home, guard, status):
        """Waits for the new session, then checks it"""
        print(f"\n== {name}", flush=True)
        took = v.until(
            "! systemctl is-active -q sharan-live && systemctl is-active -q user@100000 && "
            f"[ $(wc -l < /home/defaultuser/stub-log) -gt {look.seen} ]"
        )
        print(f"METRIC {name}={took:.0f}")
        v.run("sleep 20")
        expect(f"{name}: the home screen", home, v.run("tail -1 /home/defaultuser/stub-log"))
        expect(f"{name}: the session", ("1" if home == "OURS" else "0",), mounted("user"))
        expect(f"{name}: what starts beside the session", ("1" if home == "OURS" else "0",), mounted("autologin"))
        expect(f"{name}: the guard", (guard,), v.run("systemctl is-active sharan-guard"))
        expect(f"{name}: the phone did not restart", (look.boot,), v.boot_id())
        if status:
            expect(f"{name}: sharan status", status, v.run("sharan status"))
        look.seen = int(v.run("wc -l < /home/defaultuser/stub-log"))

    look.boot, look.seen = v.boot_id(), int(v.run("wc -l < /home/defaultuser/stub-log"))
    get = "cd /root && curl -sfO https://sailfish.bnblab.io/sharan.rpm && "

    v.run("rm -f /usr/share/accounts/ui/email.qml")  # as on a phone without Jolla's email app
    start = time.time()
    said = v.run(get + "rpm -U sharan.rpm; echo code $?", 400)
    print(f"METRIC install={time.time() - start:.0f}")
    expect("installed", "code 0", said)
    look("start", "OURS", "active", f"{now} is on")
    expect("start: it said so before", "Sharan Starts Now", v.run("cat /home/defaultuser/notes"))
    if not only:
        lib.use("new")
        expect("updated", "code 0", v.run(get + "rpm -U sharan.rpm; echo code $?", 400))
        look("update", "OURS", "active", f"{new} is on")
        v.run("sharan off")
        look("off", "JOLLA", "inactive", "It was turned off.")
        v.run("sharan on")
        look("on", "OURS", "active", f"{new} is on")
        start = time.time()
        v.reboot()
        print(f"METRIC reboot={time.time() - start:.0f}")
        look.boot, look.seen = v.boot_id(), look.seen
        look("after-reboot", "OURS", "active", f"{new} is on")
        for _ in range(3):
            v.run("pkill -9 -f '^/usr/bin/lipstick '; sleep 75")
        v.until("sharan status | grep -q 'is off'")
        look("home-screen-ends", "JOLLA", "inactive", "The home screen ended three times.")
        v.run("sharan on")
        look("on-again", "OURS", "active", f"{new} is on")
        expect("removed", "code 0", v.run("pkcon -p -y remove sharan; echo code $?", 400))
        look("remove", "JOLLA", "inactive", "")
        expect(
            "remove: nothing of it is left",
            ("",),
            v.run(
                "ls -d /run/sharan* /var/lib/sharan /etc/tmpfiles.d/sharan* /usr/share/sharan /usr/bin/sharan 2>/dev/null"
            ),
        )
    v.off()
    raise SystemExit(f"\n{len(bad)} failed: {', '.join(bad)}" if bad else 0)


def main():
    sys.path[:0] = [str(HERE.parent / "package"), str(HERE)]
    import image
    import pack

    now = (HERE.parent / "version.txt").read_text().strip()
    major, minor, last = now.split(".")
    new = f"{major}.{minor}.{int(last) + 1}"
    rpm = pack.OUT / f"sharan-{now}-1.aarch64.rpm"
    if not rpm.exists():
        raise SystemExit(f"{rpm} is missing: uv run package/pack.py")
    if subprocess.run(["ssh", "cachyos", f"[ -e {image.FOLDER}/ready ]"], check=False).returncode:
        image.main()
    # the same once more with the next number
    file = pack.ROOT / "usr/share/sharan/version"
    was = file.read_bytes()
    with tempfile.TemporaryDirectory() as t:
        try:
            file.write_bytes(f"{new}-1\n".encode())
            pack.rpm(new, Path(t))
        finally:
            file.write_bytes(was)
        buf = io.BytesIO()
        with tarfile.open(fileobj=buf, mode="w") as tar:
            tar.add(rpm, "source/now/sharan.rpm")
            tar.add(Path(t) / f"sharan-{new}-1.aarch64.rpm", "source/new/sharan.rpm")
            for n in (Path(__file__).name, "vm.py", "lib.py"):
                tar.add(HERE / n, n)
    only = " install" if sys.argv[1:] == ["install"] else ""
    inside = f"cd /tmp && tar x && exec timeout 6000 python3 -u {Path(__file__).name} inside {now}-1 {new}-1{only}"
    raise SystemExit(
        subprocess.run(
            [
                "ssh",
                "cachyos",
                f"cd {image.FOLDER} && docker run --rm -i -v $PWD:/w:ro {image.IMAGE} sh -c {pack.quoted(inside)}",
            ],
            check=False,
            input=buf.getvalue(),
        ).returncode
    )


if __name__ == "__main__":
    if sys.argv[1:2] == ["inside"]:
        phone(sys.argv[2], sys.argv[3], len(sys.argv) > 4)
    else:
        main()
