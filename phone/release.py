# /// script
# dependencies = ["pillow", "fonttools", "resvg-py", "playwright"]
# ///
"""uv run release.py    builds the home screen, Settings, the interface parts, the keyboard and the font for real use and puts them on the phone, not yet switched on.

try.sh (run as root on the phone, see there) switches them on until the next reboot. Beside the files it gets
places (which folder is laid over which), ours (the sums of all our files: did they arrive?), stock (the sums of Jolla's files that these
were made from, as they are on the system partition) and versions (the packages which own those files).
"""

import hashlib
import subprocess
from pathlib import Path

import bench
import silica
from keyboard import keyboard
from patch import STOCK as HOME
from patch import build

import settings

HERE = Path(__file__).parent
B = HERE / "build"
OUT = bench.R + "/release"
# folder here and in the release: the folder on the phone, the copy of it that we started from
PLACES = {
    "ui": ("/usr/share/lipstick-jolla-home-qt5", HOME),
    "settings": ("/usr/share/jolla-settings", settings.STOCK),
    "fonts": ("/usr/share/fonts/sail-sans-pro", silica.STOCK),
    **{"over/" + n: (t, silica.STOCK / s) for n, (t, s) in silica.PLACES.items()},
    "over/translations": ("/usr/share/translations", silica.STOCK / "translations"),
    **{"over/" + n: p for n, p in keyboard.PLACES.items()},
}


def sums(files):
    return "".join(
        f"{hashlib.sha256(f.read_bytes()).hexdigest()}  {name}\n" for name, f in sorted(files.items())
    ).encode()


def lists():
    """What try.sh needs to know"""
    ours = {
        f"{p}/{f.relative_to(d).as_posix()}": f
        for p in PLACES
        for d in [B / ("release-ui" if p == "ui" else p)]
        for f in d.rglob("*")
        if f.is_file()
    }
    # Only what we replace: apps that are installed or updated may add and change the rest of these folders
    stock = {
        f"{t[1:]}/{n[len(p) + 1 :]}": f
        for p, (t, s) in PLACES.items()
        for n in ours
        if n.startswith(p + "/")
        for f in [s / n[len(p) + 1 :]]
        if f.is_file()
    }
    return {
        "places": "".join(f"{p} {t}\n" for p, (t, _) in PLACES.items()).encode(),
        "ours": sums(ours),
        "stock": sums(stock),
    }


def make():
    build(B / "release-ui")
    settings.build(B / "settings")
    for f in [
        f for f in (B / "settings").rglob("*") if f.is_file()
    ]:  # Jolla's pages which we leave alone come from the phone
        old = settings.STOCK / f.relative_to(B / "settings")
        if old.is_file() and old.read_bytes() == f.read_bytes():
            f.unlink()
    silica.build(B / "over")
    keyboard.build(B / "over")
    silica.fonts(B / "fonts")
    assert not (B / "release-ui/home/Remote.qml").exists()
    assert {"over/" + l.split()[0] for l in (B / "over/places").read_text().splitlines()} == {
        p for p in PLACES if p.startswith("over/")
    }


if __name__ == "__main__":
    make()
    for here, there in (("release-ui", "ui"), ("over", "over"), ("fonts", "fonts"), ("settings", "settings")):
        bench.push(B / here, f"{OUT}/{there}", check=True)
    for name, data in lists().items():
        bench.ssh_raw(f"cat > {OUT}/{name}", data, check=True)
    subprocess.run(["scp", "-q", str(HERE / "try.sh"), f"jolla:{OUT}/"], check=True)
    # The versions are read from the phone, after its files were found to be the ones we started from. What lies over them while ours is on
    # can't be told from here: then the list of the last release stays.
    print(
        bench.ssh_raw(
            f"""cd {OUT} || exit 1
        sha256sum -c ours > /dev/null 2>&1 && echo "$(wc -l < ours) files arrived" || {{ echo "NOT ALL FILES ARRIVED"; exit 1; }}
        sh -n try.sh && echo script ok
        for c in systemd-run sha256sum journalctl dconf dbus-send chcon pgrep; do command -v $c > /dev/null || echo "MISSING ON THE PHONE: $c"; done
        if grep -q ' /usr/share/lipstick-jolla-home-qt5 ' /proc/mounts; then echo "it is switched on: the versions stay as they were"; [ -s versions ]; exit; fi
        w=$(cd / && sha256sum -c {OUT}/stock 2> /dev/null | grep -v ': OK$' | head -5); [ -z "$w" ] || {{ echo "NOT THE FILES WE STARTED FROM: $w"; exit 1; }}
        rpm -qf $(sed 's/^[^ ]*  /\\//' stock) 2> /dev/null | grep -v ' ' | sort -u > versions; echo "$(wc -l < versions) packages"; rpm -q $(cat versions) > /dev/null && echo versions match""",
            check=True,
        ).decode()
    )
