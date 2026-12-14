# /// script
# dependencies = ["pillow", "ziglang", "cargo-zigbuild"]
# ///
"""The app on a real phone (`ssh jolla`), from ~/settings-test, nothing installed:  uv run tools/phone.py <part ...>

build      the program, the one with a profiler and the icons of the invented apps, and copies them there
check      which page gets its values from the real services, how many apps have their icon, and whether the search for a
           city finds Lisbon; nothing is changed, and no value is said
shots      every picture of check.py, invented phone, into shots-phone/
keyboard   a tap into a text field opens the keyboard and one beside it closes it; invented phone
slide      brightness and ring volume with a finger on the real services; both are put back at once
measure    start, memory, what it draws while nothing happens, scrolling the longest list, where the time goes; invented phone

It stops if the phone is locked, and never unlocks it."""

import ast
import io
import re
import subprocess
import sys
import tarfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGET = "aarch64-unknown-linux-gnu"
OUT = ROOT / "shots-phone"
DIR = "settings-test"
MCE = "dbus-send --system --print-reply --dest=com.nokia.mce /com/nokia/mce/request com.nokia.mce.request"
# the display stays on while a window is tested: each request holds for a minute
AWAKE = f"(while sleep 20; do {MCE}.req_display_blanking_pause; done) >/dev/null 2>&1 & A=$!; trap 'kill $A' EXIT; {MCE}.req_display_blanking_pause >/dev/null;"
FLINGS = "; ".join(["drag 190 700 190 150 100; wait 900"] * 6)


def phone(script, data=None):
    p = subprocess.run(
        ["ssh", "jolla", script], check=False, input=data, stdout=subprocess.PIPE, stderr=subprocess.STDOUT
    )
    if p.returncode:
        sys.exit(f"FAILED on the phone:\n{p.stdout[-3000:].decode(errors='replace')}")
    return p.stdout


def unlocked():
    if b'"unlocked"' not in phone(f"{MCE}.get_tklock_mode"):
        sys.exit("The phone is locked: nothing was tested.")


def put(name, file):
    phone(
        f"mkdir -p {DIR} && cat > {DIR}/{name}.new && chmod 755 {DIR}/{name}.new && mv {DIR}/{name}.new {DIR}/{name}",
        Path(file).read_bytes(),
    )


def build():
    check = ROOT.parent / "shared/check.py"
    subprocess.run(["uv", "run", str(check), "build", "--release"], cwd=ROOT, check=True)
    subprocess.run(
        ["uv", "run", str(check), "build", "--profile", "profiling", "--features", "profile"], cwd=ROOT, check=True
    )
    put("settings", ROOT / f"target/{TARGET}/release/settings")
    put("profiled", ROOT / f"target/{TARGET}/profiling/settings")
    b = io.BytesIO()
    with tarfile.open(fileobj=b, mode="w") as tar:
        for name in sorted(set(re.findall(r"Icon=([\w-]+)", (ROOT / "src/demo.txt").read_text(encoding="utf-8")))):
            f = ROOT.parent / f"phone/build/art/color/{name}.png"
            if f.exists():
                tar.add(f, f"demo/{name}.png")
    phone(f"cd {DIR} && tar xo", b.getvalue())


def check():
    unlocked()
    said = phone(f"cd {DIR} && ./settings --check 2>&1").decode()
    # an address can have the name of a network in it
    print(re.sub(r"/net/connman/\S+|dev_[0-9A-F_]+|[0-9a-f]{8,}|(?:[0-9A-F]{2}:){5}[0-9A-F]{2}", "<hidden>", said))
    said = phone(f"cd {DIR} && ./settings --log --page Apps --do 'wait 1500; close' 2>&1").decode()
    print(
        "apps:", re.search(r"Apps: (\d+) rows", said)[1], "without a picture:", said.count("an app without a picture")
    )
    said = phone(
        f"cd {DIR} && ./settings --log --page AddCity --do 'wait 300; type search Lisbon; wait 4000; close' 2>&1"
    ).decode()
    print("the search for Lisbon:", re.findall(r"AddCity: .*", said), re.findall(r"no cities: .*", said))


def shots():
    from PIL import Image

    tree = ast.parse((ROOT / "check.py").read_text(encoding="utf-8"))
    pages = next(
        ast.literal_eval(n.value) for n in tree.body if isinstance(n, ast.Assign) and n.targets[0].id == "PAGES"
    )
    for name, way in pages.items():
        unlocked()
        data = phone(
            f'cd {DIR}; {AWAKE} ./settings --for 30 --demo --do "{way}; wait 600; shot now.ppm; close" >said 2>&1 || {{ cat said; exit 1; }}; cat now.ppm'
        )
        Image.open(io.BytesIO(data)).save(OUT / f"{name}.png")
    print(len(pages), "pictures in", OUT)


def keyboard():
    unlocked()
    said = phone(
        f'cd {DIR}; {AWAKE} ./settings --for 30 --demo --log --do "page Hidden; wait 800; tap 100 120; wait 1500; shot with.ppm; tap 190 350; wait 1200; shot without.ppm; '
        'page Zone; wait 800; tap 190 812; wait 1500; shot search.ppm; close" 2>&1'
    ).decode()
    print(said)
    with tarfile.open(fileobj=io.BytesIO(phone(f"cd {DIR} && tar c with.ppm without.ppm search.ppm"))) as tar:
        from PIL import Image

        for m in tar:
            Image.open(tar.extractfile(m)).save(OUT / f"keyboard-{m.name[:-4]}.png")


def slide():
    unlocked()
    bright = lambda: re.search(
        r"int32 (\d+)", phone(f"{MCE}.get_config string:/system/osso/dsm/display/display_brightness").decode()
    )[1]
    sound = "dbus-send --print-reply --dest=com.nokia.profiled /com/nokia/profiled com.nokia.profiled"
    key = "string:general string:ringing.alert.volume"
    volume = lambda: re.search(r'string "(\d+)"', phone(f"{sound}.get_value {key}").decode())[1]
    for what, page, y, read, write in [
        (
            "brightness",
            "Display",
            154,
            bright,
            lambda v: f"{MCE}.set_config string:/system/osso/dsm/display/display_brightness variant:int32:{v}",
        ),
        ("ring volume", "Sounds", 246, volume, lambda v: f"{sound}.set_value {key} string:{v}"),
    ]:
        old = read()
        try:
            changed = set()
            for x in (200, 270):
                phone(
                    f'cd {DIR} && ./settings --for 20 --page {page} --do "wait 1200; drag 78 {y} {x} {y} 400; wait 800; close" 2>&1'
                )
                changed.add(read())
        finally:
            phone(write(old))
        print(
            f"{what}: the slider changes it: {'yes' if len(changed) == 2 else 'NO'}; put back: {'yes' if read() == old else 'NO'}"
        )


def measure():
    unlocked()
    demo = "./settings --for 60 --demo --log"
    print(
        phone(f"""cd {DIR}; {AWAKE}
        for i in 1 2 3 4 5 6 7; do {demo} --do "wait 400; close" 2>&1 | grep "first frame\\|window ready"; sleep 1; done
        echo "== nothing happens for 50 ms, then for 10 s"
        {demo} --do "wait 2000; measure; wait 50; close" 2>&1 | tail -n 9
        {demo} --do "wait 2000; measure; wait 10000; close" 2>&1 | tail -n 9
        echo "== scrolling all time zones"
        {demo} --do "page Zone; wait 1500; measure; {FLINGS}; close" 2>&1 | tail -n 9
        ./profiled --for 60 --demo --profile profile.svg --do "page Zone; wait 500; {FLINGS}; close" 2>&1 | head -60""").decode()
    )


OUT.mkdir(exist_ok=True)
for part in sys.argv[1:] or sys.exit(__doc__):
    print(f"== {part}", flush=True)
    {"build": build, "check": check, "shots": shots, "keyboard": keyboard, "slide": slide, "measure": measure}[part]()
