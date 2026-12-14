# /// script
# dependencies = ["pillow", "fonttools", "resvg-py", "playwright", "ziglang", "cargo-zigbuild"]
# ///
"""uv run pack.py [--again] [folder]     makes sharan-<version>-1.aarch64.rpm in build/package/rpms (or the folder): the one
package for everybody. Run ../../settings/package.py first, then this one (it uses the build container).

It builds root's part of the package (the look in the phone's original apps as recipes, the program that follows them on the
phone, the helper for updates, the units, the key that updates are signed with) and hands it to ../../home/check.py package,
which builds the home screen and makes the rpm of everything with ../../home/sharan.spec. --again: with the look as it was
built the last time.

Of the phone maker's work nothing goes in. A file of ours that was made from one of theirs becomes a recipe: which parts of
the files on the phone it takes, and our words between them, see sync/src/main.rs. Every sum is checked on the phone, so the
recipes fit one version of Sailfish OS only (made-for), and the phone leaves its apps alone on every other one.
clean.py checks the finished package once more, file by file, against every original file that lies on this computer.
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
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
PHONE = HERE.parent
sys.path.insert(0, str(PHONE))
import release

B = release.B = PHONE / "build/package"
ROOT, OUT = B / "root", B / "rpms"
HOME = PHONE.parent / "home"
# The keyboard is a program of our own now (home/keyboard): the look does not reach into the original one any more
PLACES = {p: v for p, v in release.PLACES.items() if not p.startswith("over/Key")}
TARGET = "aarch64-unknown-linux-musl"
IMAGE = "sharan-package"
N = 24  # a piece this long that is the same in one of the phone's own files is taken from there
LONG = 40  # no piece of ours this long may be found in one of the original files
# the places that every phone has: a piece of any file may come from there. (An app of the other places may have been removed.)
CORE = ("ui", "over/Silica", "over/Lipstick", "settings", "over/Settings")
TEXT = (".qml", ".js", ".qm", ".ttf", "", ".conf")
sha = lambda data: hashlib.sha256(data).hexdigest()


def table(piece):
    """Is it a row of numbers, 1 2 3 4, as in every font and picture?"""
    step = lambda n: max(Counter((y - x) % 256 for x, y in zip(piece, piece[n:])).values()) / len(piece)
    return (0 in piece or not piece.isascii()) and max(step(1), step(2)) > 0.4


class Stock:
    """The phone's own files in the folders that we show, as they are on the phone."""

    def __init__(self):
        self.files, self.index, self.near = [], {}, {}  # near: the first one in each place
        for place, (target, folder) in PLACES.items():
            # the folders of some places hold the copies of others, too
            for f in sorted(Path(folder).glob("*" if place in ("fonts", "over/KeyEntry") else "**/*")):
                if f.is_file():
                    self.files.append((f"{target[1:]}/{f.relative_to(folder).as_posix()}", f.read_bytes()))
                    for at in range(0, len(self.files[-1][1]) - N, 8):
                        key = self.files[-1][1][at : at + N]
                        self.near.setdefault((place, key), (len(self.files) - 1, at))
                        if place in CORE:
                            self.near.setdefault(key, (len(self.files) - 1, at))
                        if len(many := self.index.setdefault(key, [])) < 50:
                            many.append((len(self.files) - 1, at))
        self.number = {name: i for i, (name, _) in enumerate(self.files)}

    def delta(self, data, own, place):
        """data as [bytes of ours | (file, from, length)]. From its own file first, from the same place, then from what every phone has: an app may have been removed."""
        local = {}
        if own is not None:
            theirs = self.files[own][1]
            for at in range(len(theirs) - N):
                local.setdefault(theirs[at : at + N], (own, at))
        ops, ours, p, last = [], bytearray(), 0, None
        while p < len(data):
            key, hit = data[p : p + N], None
            if len(key) == N:
                if last and (at := self.files[last[0]][1].find(key, last[1])) >= 0:  # go on where the last piece ended
                    hit = last[0], at
                hit = hit or local.get(key) or self.near.get((place, key)) or self.near.get(key)
            if not hit:
                ours.append(data[p])
                p += 1
                continue
            (i, at), theirs, length = hit, self.files[hit[0]][1], N
            while p + length < len(data) and at + length < len(theirs) and data[p + length] == theirs[at + length]:
                length += 1
            if ours:
                ops.append(bytes(ours))
                ours = bytearray()
            ops.append((i, at, length))
            p, last = p + length, (i, at + length)
        return ops + [bytes(ours)] * bool(ours)

    def found(self, data):
        """The longest piece of data that is in one of the phone's own files, if it is long"""
        best, p = (0, ""), 0
        while p < len(data) - N:
            most = N
            for i, at in self.index.get(data[p : p + N], ()):
                theirs, a, z = self.files[i][1], 0, N
                while a < p and a < at and data[p - a - 1] == theirs[at - a - 1]:
                    a += 1
                while p + z < len(data) and at + z < len(theirs) and data[p + z] == theirs[at + z]:
                    z += 1
                most = max(most, z)
                piece = data[p - a : p + z]
                if (size := len(b" ".join(piece.split()))) > best[0] and not table(piece):  # spaces are nobody's work
                    best = size, self.files[i][0]
            p += most - N + 1  # what begins before the end of this piece is also found from there, backwards
        return best if best[0] >= LONG else None


def recipes():
    """Fills root/usr/share/sharan. Says what is in it."""
    stock, parts, where, of, lines, used = Stock(), bytearray(), {}, {}, [], {}
    number = lambda i: used.setdefault(i, len(used))
    name = {p: p.replace("/", "-") for p in PLACES}  # one folder for each, without folders above it
    whole = {}
    for place, (target, _) in PLACES.items():
        folder = B / ("release-ui" if place == "ui" else place)
        for f in sorted(x for x in folder.rglob("*") if x.is_file()):
            path, data = f.relative_to(folder).as_posix(), f.read_bytes()
            own = stock.number.get(f"{target[1:]}/{path}")
            if own is not None and stock.files[own][1] == data:
                continue
            base = "-" if own is None else number(own)
            ops = stock.delta(data, own, place) if f.suffix in TEXT else [data]
            taken = sum(o[2] for o in ops if isinstance(o, tuple))
            if taken < N:
                whole[sha(data)] = data
                lines.append(f"F {sha(data)} {base} {name[place]}/{path}")
                continue
            made = []
            for o in ops:
                if isinstance(o, tuple):
                    made.append(f"c{number(o[0])}:{o[1]}:{o[2]}")
                else:
                    if o not in where:
                        where[o], of[o] = len(parts), path
                        parts += o
                    made.append(f"p{where[o]}:{len(o)}")
            lines.append(f"R {sha(data)} {base} {','.join(made)} {name[place]}/{path}")
    # nothing of the phone's own software
    bad, theirs = [], {sha(d) for _, d in stock.files}
    for what, data in [(of[p], p) for p in where] + [(next(x for x in lines if h in x), d) for h, d in whole.items()]:
        if sha(data) in theirs:
            bad.append(f"this is a file of the phone: {what}")
        if len(data) >= LONG and not re.search(r"OFL-|\.ttf$", what) and (hit := stock.found(data)):
            bad.append(f"{hit[0]} bytes of {what} are in the phone's {hit[1]}")
        if re.search(rb"(?i)copyright[^\n]{0,40}jolla|jolla ltd", re.sub(rb"// Based on [^\n]*", b"", data)):
            bad.append(f"the maker's name as the author: {what}")
    if bad:
        raise SystemExit("\n".join(bad))
    ours = ROOT / "usr/share/sharan"
    (ours / "files").mkdir(parents=True)
    for h, data in whole.items():
        (ours / "files" / h).write_bytes(data)
    (ours / "parts").write_bytes(parts)
    text = (
        [f"P {name[p]} {t}" for p, (t, _) in PLACES.items()]
        + [f"S {sha(stock.files[i][1])} {stock.files[i][0]}" for i in used]
        + lines
    )
    (ours / "recipes").write_text("\n".join(text) + "\n", encoding="utf-8", newline="\n")
    print(
        f"{len(lines)} files: {len(whole)} different whole ones ({sum(map(len, whole.values())) >> 10} KB), the rest from {len(used)} of the phone's with {len(parts) >> 10} KB of ours"
    )
    return name


def rust():
    import ziglang

    env = os.environ | {
        "CARGO_ZIGBUILD_ZIG_PATH": str(Path(ziglang.__file__).with_name("zig.exe" if os.name == "nt" else "zig"))
    }
    here = HERE / "sync"
    subprocess.run(["cargo", "fmt", "--check"], cwd=here, check=True)
    subprocess.run(
        ["cargo", "clippy", "--quiet", "--target", TARGET, "--all-targets", "--", "-D", "warnings"],
        cwd=here,
        check=True,
        env=env,
    )
    # the program must not tell where it was built
    remap = json.dumps([f"--remap-path-prefix={Path.home()}=~", f"--remap-path-prefix={PHONE.parent}=src"])
    subprocess.run(
        [
            "cargo",
            "zigbuild",
            "--config",
            f"target.{TARGET}.rustflags={remap}",
            "--quiet",
            "--release",
            "--target",
            TARGET,
        ],
        cwd=here,
        check=True,
        env=env,
    )
    return here / f"target/{TARGET}/release/sync"


def add(source, to):
    (ROOT / to).parent.mkdir(parents=True, exist_ok=True)
    data = source.read_bytes() if isinstance(source, Path) else source
    (ROOT / to).write_bytes(data)


def contents():
    """root/ as it will be on the phone"""
    if ROOT.exists():
        shutil.rmtree(ROOT)
    version = re.fullmatch(r"\d+\.\d+\.\d+", (HOME / "VERSION").read_text().strip())[0]
    name = recipes()
    add(f"{version}-1\n".encode(), "usr/share/sharan/version")
    stock = next(p for p in Path(PLACES["ui"][1]).parts if p.startswith("stock-"))
    add(f"{stock.removeprefix('stock-')}\n".encode(), "usr/share/sharan/made-for")
    add(HERE / "sharan-packages.asc", "usr/share/sharan/key.asc")
    add(HERE / "helper", "usr/libexec/sharan/helper")
    add(rust(), "usr/libexec/sharan/sync")
    units = HERE / "units"
    system, user = "usr/lib/systemd/system", "usr/lib/systemd/user"
    for u in (
        "sharan.service",
        "sharan-guard.service",
        "sharan-daily.service",
        "sharan-daily.timer",
        "sharan-do@.service",
    ):
        add(units / u, f"{system}/{u}")
    add(units / "sharan-tidy.service", f"{user}/sharan-tidy.service")
    binds = "".join(f"BindReadOnlyPaths=-/run/sharan/{name[p]}:{t}\n" for p, (t, _) in PLACES.items())
    for u in (
        "user",
        "autologin",
    ):  # the second one starts the question for the security code, Camera, Email and Browser
        add(
            (
                '# Our folders in the place of the original ones, for the user\'s session only. Without /run/sharan (the "-") nothing happens: see sharan.service.\n[Service]\n'
                + binds
            ).encode(),
            f"{system}/{u}@100000.service.d/sharan.conf",
        )
    add(units / "sharan.rules", "usr/share/polkit-1/rules.d/sharan.rules")
    from PIL import Image

    icon = Image.open(PHONE.parent / "design/sharan/icon-256.png").convert("RGBA")
    for size in (86, 108, 128, 172, 256):
        png = io.BytesIO()
        icon.resize((size, size), Image.LANCZOS).save(png, "PNG", optimize=True)
        add(png.getvalue(), f"usr/share/icons/hicolor/{size}x{size}/apps/sharan.png")
    for f, n in (
        (PHONE / "home/fonts/OFL-Inter.txt", "OFL-Inter"),
        (PHONE / "home/fonts/OFL-Figtree.txt", "OFL-Figtree"),
        (PHONE / "tabler/LICENSE", "MIT-Tabler"),
        (PHONE / "silica/LICENSE", "BSD-Silica"),
    ):
        add(f, f"usr/share/licenses/sharan/{n}")
    here = [
        x
        for p in (Path.home(), PHONE.parent)
        for x in (str(p).encode(), p.as_posix().encode(), str(p).replace("\\", "\\\\").encode())
    ]
    secret = PHONE / "build/source.txt"  # an address of earlier builds that must not be in anything public
    if secret.exists() and (path := secret.read_text().strip().split("/", 3)[-1].strip("/")):
        here.append(path.encode())
    for f in ROOT.rglob("*"):
        if f.is_file() and any(h.lower() in f.read_bytes().lower() for h in [*here, Path.home().name.encode()]):
            raise SystemExit(f"a folder of this computer or an address that is not public is in {f.relative_to(ROOT)}")
    return version


def container():
    subprocess.run(
        ["ssh", "cachyos", f"docker build -q -t {IMAGE} - 2> /dev/null"],
        input=b"FROM debian:trixie\nRUN apt-get update -qq && apt-get install -y --no-install-recommends -qq rpm cpio createrepo-c > /dev/null\n",
        check=True,
        stdout=subprocess.DEVNULL,
    )


def rpm(version, out):
    """root's part goes to the build of the home screen as a tar, and the rpm of everything comes back."""
    part = B / "more.tar"
    with tarfile.open(part, mode="w") as tar:

        def put(name, data=None, mode=0o644, link=None):
            t = tarfile.TarInfo(f"more/{name}")
            t.mode, t.mtime = mode, int((HOME / "VERSION").stat().st_mtime)
            if link:
                t.type, t.linkname = tarfile.SYMTYPE, link
            elif data is None:
                t.type, t.mode = tarfile.DIRTYPE, 0o755
            else:
                t.size = len(data)
            tar.addfile(t, io.BytesIO(data or b""))

        put("places", " ".join(t for t, _ in PLACES.values()).encode())
        put("root")
        for f in sorted(ROOT.rglob("*")):
            n = "root/" + f.relative_to(ROOT).as_posix()
            put(n, None if f.is_dir() else f.read_bytes(), 0o755 if "/libexec/" in n else 0o644)
        for folder, unit in (
            ("system/graphical.target.wants", "sharan.service"),
            ("system/graphical.target.wants", "sharan-guard.service"),
            ("system/timers.target.wants", "sharan-daily.timer"),
            ("user/user-session.target.wants", "sharan-tidy.service"),
        ):
            put(f"root/usr/lib/systemd/{folder}")
            put(f"root/usr/lib/systemd/{folder}/{unit}", link=f"../{unit}")
    made = B / "made"
    subprocess.run(
        ["uv", "run", str(HOME / "check.py"), "package"],
        check=True,
        env=os.environ | {"SHARAN_MORE": str(part), "OUT": str(made), "PYTHONUTF8": "1"},
    )
    out.mkdir(parents=True, exist_ok=True)
    file = out / f"sharan-{version}-1.aarch64.rpm"
    shutil.copy(made / file.name, file)
    print(f"{file}: {file.stat().st_size >> 10} KB")


def quoted(text):
    return "'" + text.replace("'", "'\\''") + "'"


if __name__ == "__main__":
    if "--again" not in sys.argv:  # else the look of the last time
        release.make()
    rpm(contents(), Path(next((a for a in sys.argv[1:] if a[0] != "-"), OUT)))
