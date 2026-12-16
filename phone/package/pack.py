# /// script
# dependencies = ["pillow", "fonttools", "resvg-py", "playwright", "ziglang", "cargo-zigbuild"]
# ///
"""uv run pack.py [--again] [folder]     makes sharan-<version>-1.aarch64.rpm in build/package/rpms (or the folder): the one
package for everybody, and beside it sharan-words, the keyboard's word lists with a version of their own. Run ../../settings/package.py first, then this one (it uses the build container).

It builds root's part of the package (the look in the phone's original apps as recipes, the program that follows them on the
phone, the helper for updates, the units, the key that updates are signed with) and hands it to ../../home/check.py package,
which builds the home screen and makes the rpm of everything with ../../home/sharan.spec. --again: with the look as it was
built the last time.

Of the phone maker's work nothing goes in. A file of ours that was made from one of theirs becomes a recipe: which parts of
the files on the phone it takes, and our words between them, see sync/src/lib.rs. Every sum is checked on the phone, so the
recipes fit one version of Sailfish OS only (made-for), and the phone leaves its apps alone on every other one.
clean.py checks the finished package once more, file by file, against every original file that lies on this computer.
"""

import io
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
PHONE = HERE.parent
sys.path.insert(0, str(PHONE))
import release

# SHARAN_PACKAGE: a folder of one's own, to build beside another build
B = release.B = Path(os.environ.get("SHARAN_PACKAGE") or PHONE / "build/package")
ROOT, OUT = B / "root", B / "rpms"
HOME = PHONE.parent / "home"
# The keyboard is a program of our own now (home/keyboard): the look does not reach into the original one any more
PLACES = {p: v for p, v in release.PLACES.items() if not p.startswith("over/Key")}
TARGET = "aarch64-unknown-linux-musl"
IMAGE = "sharan-package"
# the places that every phone has: a piece of any file may come from there. (An app of the other places may have been removed.)
CORE = ("ui", "over/Silica", "over/Lipstick", "settings", "over/Settings")


def maker():
    """The program that makes the recipes and looks for the phone's software in a package (sync/src/bin/pack.rs), built for
    this computer"""
    here = HERE / "sync"
    subprocess.run(
        ["cargo", "build", "--quiet", "--release", "--features", "maker", "--bin", "pack"], cwd=here, check=True
    )
    return here / "target/release" / ("pack.exe" if os.name == "nt" else "pack")


def recipes():
    """Fills root/usr/share/sharan, see sync/src/bin/pack.rs. Says what is in it."""
    places = B / "places.txt"
    places.write_text(
        "".join(
            f"{p}\t{t}\t{Path(copy)}\t{B / ('release-ui' if p == 'ui' else p)}"
            # the folders of some places hold the copies of others, too
            f"\t{'top' if p in ('fonts', 'over/KeyEntry') else 'all'}\t{'core' if p in CORE else '-'}\n"
            for p, (t, copy) in PLACES.items()
        ),
        encoding="utf-8",
    )
    # what each file came to is kept beside root/, which is made anew each time
    made = subprocess.run([maker(), "recipes", places, ROOT / "usr/share/sharan", B / "recipes.cache"], check=False)
    if made.returncode:
        raise SystemExit(made.returncode)
    return {p: p.replace("/", "-") for p in PLACES}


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
    for test in ([], ["--profile", "test"]):  # the maker, for this computer, and its tests
        subprocess.run(
            [
                "cargo",
                "clippy",
                "--quiet",
                *test,
                "--features",
                "maker",
                "--bin",
                "pack",
                "--lib",
                "--",
                "-D",
                "warnings",
            ],
            cwd=here,
            check=True,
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
        "sharan@.service",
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
    words = (HOME / "keyboard/words/VERSION").read_text().strip()  # the word lists: a package of their own
    for name in (f"sharan-{version}-1.aarch64.rpm", f"sharan-words-{words}-1.noarch.rpm"):
        shutil.copy(made / name, out / name)
        print(f"{out / name}: {(out / name).stat().st_size >> 10} KB")


def quoted(text):
    return "'" + text.replace("'", "'\\''") + "'"


if __name__ == "__main__":
    if "--again" not in sys.argv:  # else the look of the last time
        release.make()
    rpm(contents(), Path(next((a for a in sys.argv[1:] if a[0] != "-"), OUT)))
