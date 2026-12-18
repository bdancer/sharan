# /// script
# dependencies = ["ziglang", "cargo-zigbuild", "pillow"]
# ///
"""Every check before a step counts as done: uv run check.py

Formatter, static analysis, licenses and the build for the phone (all of ../shared/check.py), then the tests, a
picture of every page and the measurements of an invented phone (--demo) in a container on `ssh cachyos`, which draws with
its processor. The pictures go to the folder in OUT, or to shots/.

uv run check.py shots      only the pictures and the measurements
"""

import io
import json
import os
import re
import subprocess
import sys
import tarfile
from pathlib import Path

import ziglang
from PIL import Image

ROOT = Path(__file__).resolve().parent
CHECK = ROOT.parent / "shared/check.py"
TARGET = "x86_64-unknown-linux-gnu"
ENV = os.environ | {
    "CARGO_ZIGBUILD_ZIG_PATH": str(Path(ziglang.__file__).with_name("zig.exe" if os.name == "nt" else "zig"))
}
DOCKER = "docker run --rm -i --cpus 4 --network none sharan-settings"

# name, how it gets there
PAGES = {
    "main": "wait 100",
    "main-end": "drag 190 700 190 100 300; wait 2500; drag 190 700 190 100 300; wait 2500",
    "search": "type search bright; wait 500",
    "search-old-words": "type search flight mode; wait 500",
    "search-nothing": "type search xyzzy; wait 500",
    "sharan": "page Sharan",
    "sharan-install": "page Sharan; wait 400; tap 200 330",
    "theme": "page Looks",
    "theme-end": "page Looks; wait 400; drag 190 700 190 100 300; wait 2500",
    "display": "page Display",
    "display-dim": "page DimAfter",
    "sounds": "page Sounds",
    "sounds-ringtone": "page Tones",
    "notifications": "page Notifications",
    "weather": "page Weather",
    "weather-city": "page City 38.72,-9.13",
    "weather-add": "page AddCity; wait 300; type search por; wait 500",
    "wifi": "page Wifi",
    "wifi-off": "page Wifi; wait 400; tap 330 120",
    "wifi-connected": "page Network /net/connman/service/wifi_demo_0",
    "wifi-join": "page Network /net/connman/service/wifi_demo_4; wait 300; type password correct horse",
    "wifi-forget": "page Network /net/connman/service/wifi_demo_1; wait 400; tap 100 224",
    "wifi-wrong": "page Network /net/connman/service/wifi_demo_4; wait 300; type password short; tap 100 172",
    "wifi-hidden": "page Hidden",
    "hotspot": "page Hotspot",
    "hotspot-changed": "page Hotspot; wait 400; type hotspot-name Garden House",
    "bluetooth": "page Bluetooth",
    "bluetooth-pair": "page Bluetooth; wait 400; tap 190 604",
    "bluetooth-paired": "page Bluetooth; wait 400; tap 190 604; wait 500; tap 290 791; wait 500",
    "bluetooth-code": "page Bluetooth; wait 400; tap 190 656; wait 400; type code 0000",
    "bluetooth-type-there": "page Bluetooth; wait 400; tap 190 708",
    "bluetooth-wrong-code": "page Bluetooth; wait 400; tap 190 656; wait 400; type code 1234; tap 100 172",
    "bluetooth-device": "page Device /org/bluez/hci0/dev_01",
    "sim": "page Sim",
    "vpn": "page Vpn",
    "location": "page Location",
    "usb": "page Usb",
    "battery": "page Battery",
    "storage": "page Storage",
    "time": "page Time",
    "time-by-hand": "page Time; wait 400; tap 330 120",
    "time-zone": "page Zone",
    "time-zone-search": "page Zone; wait 400; type search new",
    "keyboards": "page Keyboards",
    "lock": "page Lock",
    "apps": "page Apps",
    "app": "page App /usr/share/applications/demo-maps.desktop",
    "app-uninstall": "page App /usr/share/applications/demo-maps.desktop; wait 400; tap 100 589",
    "about": "page About",
    "about-end": "page About; wait 400; drag 190 700 190 100 300; wait 2500",
    "gestures": "page Gestures",
    "sim-pin": "page Pin",
    "sim-pin-end": "page Pin; wait 400; drag 190 700 190 100 300; wait 2500",
    "alerts": "page Alerts",
    "certificates": "page Certificates",
    "certificates-websites": "page Bundle tls",
    "proxy": "page Proxy",
    "sim-end": "page Sim; wait 400; drag 190 700 190 100 300; wait 2500; drag 190 700 190 100 300; wait 2500",
    "access-points": "page Mobile /ril_0",
    "access-point-mms": "page Context /ril_0/context2",
    "storage-end": "page Storage; wait 400; drag 190 700 190 100 300; wait 2500",
    "storage-format": "page Storage; wait 400; drag 190 700 190 100 300; wait 2500; tap 100 700",
    "wifi-sign-in": "page Network /net/connman/service/wifi_demo_9",
    "licenses": "page Licenses",
    "landscape": "turn 1; wait 500",
    "landscape-display": "turn 3; page Display; wait 500",
    "glass-sounds": "theme glass; page Sounds",
    "nord-display": "theme nord; page Display",
    "github-light-main": "theme github-light; wait 300",
    "solarized-light-wifi": "theme solarized-light; page Wifi",
    "catppuccin-latte-battery": "theme catppuccin-latte; page Battery",
}


def run(*command, **more):
    print("$", *command, flush=True)
    done = subprocess.run(command, check=False, cwd=ROOT, env=ENV, **more)
    if done.returncode:
        sys.exit(f"FAILED: {' '.join(map(str, command))}")
    return done


def container(script, files):
    """Runs a script in the container, with these files beside it. Gives what it printed, and its folder `out`."""
    b = io.BytesIO()
    with tarfile.open(fileobj=b, mode="w") as tar:
        for name, data in [("run", script.encode())] + [(n, Path(f).read_bytes()) for n, f in files.items()]:
            t = tarfile.TarInfo(name)
            t.size, t.mode = len(data), 0o755
            tar.addfile(t, io.BytesIO(data))
    command = f"{DOCKER} sh -c 'mkdir -p /w/out && cd /w && tar x && sh run >&2 && tar c out'"
    done = subprocess.run(["ssh", "cachyos", command], check=False, input=b.getvalue(), capture_output=True)
    said = done.stderr.decode(errors="replace")
    if done.returncode:
        sys.exit(f"FAILED in the container:\n{said}")
    return said, tarfile.open(fileobj=io.BytesIO(done.stdout))


def icons():
    """Of the invented apps: Sharan's own drawings, where the program looks for them."""
    names = set(re.findall(r"Icon=([\w-]+)", (ROOT / "src/demo.txt").read_text(encoding="utf-8")))
    art = ROOT.parent / "phone/build/art/color"  # made by phone/art.py
    return {f"demo/{n}.png": f for n in sorted(names) if (f := art / f"{n}.png").exists()}


def built(*more):
    """Builds for a computer with Linux; the programs that came out."""
    out = run(
        "cargo", "zigbuild", "--target", f"{TARGET}.2.28", "--message-format=json", *more, stdout=subprocess.PIPE
    ).stdout
    return [
        m["executable"]
        for line in out.splitlines()
        if line.startswith(b"{") and (m := json.loads(line)).get("executable")
    ]


def tests():
    said, _ = container("dbus-run-session ./tests", {"tests": built("--tests")[0]})
    print(said)


def shots(program):
    folder = Path(os.environ.get("OUT") or ROOT / "shots")
    folder.mkdir(parents=True, exist_ok=True)
    lines = ["set -e"]
    for name, way in PAGES.items():
        lines.append(
            f'./settings --demo --offscreen 1032x2272 --do "{way}; wait 600; shot out/{name}.ppm; close" 2>>said || {{ cat said; exit 1; }}'
        )
    _, tar = container("\n".join(lines), {"settings": program} | icons())
    for m in tar.getmembers():
        if m.isfile():
            Image.open(tar.extractfile(m)).save(folder / f"{Path(m.name).stem}.png")
    print(len(PAGES), "pictures in", folder)


def measure(program):
    """Numbers of the processor of that computer, also for the drawing: they show what became slower, not how fast the phone is."""
    demo = "./settings --demo --offscreen 1032x2272 --log"
    flings = "; ".join(["drag 190 700 190 150 100; wait 900"] * 6)
    said, _ = container(
        f"""
        for i in 1 2 3 4 5; do {demo} --do "wait 300; close" 2>&1 | sed s/^/START/; done
        {demo} --do "wait 1500; measure; wait 50; close" 2>&1 | sed s/^/SHORT/
        {demo} --do "wait 1500; measure; wait 5000; close" 2>&1 | sed s/^/IDLE/
        {demo} --do "page Zone; wait 1000; measure; {flings}; close" 2>&1 | sed s/^/SCROLL/""",
        {"settings": program} | icons(),
    )
    starts = sorted(float(x) for x in re.findall(r"START\[\s*([\d.]+)\] the first frame", said))
    number = lambda what, pattern: float(re.search(rf"^{what}.*?{pattern}", said, re.MULTILINE)[1])
    metrics = {
        "start_ms": starts[len(starts) // 2],
        "idle_frames": number("IDLE", r"(\d+) frames")
        - number("SHORT", r"(\d+) frames"),  # the steps of the test draw as well
        "idle_cpu_ms_in_5_s": max(
            0, number("IDLE", r"processor time (\d+) ms") - number("SHORT", r"processor time (\d+) ms")
        ),
        "memory_mb": number("IDLE", r"RssAnon: (\d+)") / 1000,
        "scroll_frames": number("SCROLL", r"(\d+) frames"),
        "scroll_collect_ms": number("SCROLL", r"collect a frame\s+([\d.]+) ms"),
        "scroll_collect_99_ms": number("SCROLL", r"collect a frame.*?over ([\d.]+) ms"),
    }
    for name, n in metrics.items():
        print(f"METRIC {name}={n:g}")
    if metrics["idle_frames"]:
        sys.exit("FAILED: it draws although nothing happens")


if "shots" not in sys.argv:
    run("uv", "run", str(CHECK), "--no-phone")
with open(ROOT / "tools/Dockerfile", "rb") as f:
    run("ssh", "cachyos", "docker build -q -t sharan-settings - >/dev/null", stdin=f)
if "shots" not in sys.argv:
    tests()
program = built("--release")[0]
shots(program)
measure(program)
print("all checks passed")
