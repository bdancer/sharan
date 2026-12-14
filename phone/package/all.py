"""uv run --no-project python all.py <new folder>     the whole release. It uses the build containers on the Linux box; beside another build of the home screen, OBJECTS=<a volume name of your own>

Builds everything from what lies in the folders now and puts it into a folder that is not there yet, as the website needs it:
Sharan (the home screen, Settings, the keyboard and the look for the original apps, from this repository), Camera and Gallery
(from ../sharan_camera and ../sharan_gallery), and the Browser, whose finished rpm is fetched from where
phone/build/browser.txt says. Every rpm is
signed on this computer, the lists for the phones are made and signed, and the pages are written with the sizes and sums of
exactly these files: <new folder>.pages, to look at them. <new folder>.unsigned keeps the rpms as they were built.
<new folder>.shared.txt lists what our own pages share with original texts (names and lengths only, see clean.py).

A version that the website has already is never made again with other contents: it stops and says which one to raise.
Before anything is signed the packages are checked for pieces of the phone's original software (clean.py), and at the end
the new package's own scripts are tried on a made-up phone (upgrade.py). Nothing is uploaded: that is ../../site/publish.py.
"""

import os
import re
import subprocess
import sys
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
SITE = "https://sailfish.bnblab.io"
# The Browser is built elsewhere. Where its finished rpm lies: "<ssh name>:<file>", one line in a file that is not in the repository
BROWSER = (REPO / "phone/build/browser.txt").read_text().strip()
cargo = lambda app: re.search(
    r'^version = "(.+)"', (REPO.parent / f"sharan_{app}/Cargo.toml").read_text(encoding="utf-8"), re.MULTILINE
)[1]


def run(*words, **more):
    print("\n>", *words, flush=True)
    subprocess.run(list(map(str, words)), check=True, env=os.environ | {"PYTHONUTF8": "1"}, **{"cwd": REPO} | more)


def main(out):
    made, pages = out.with_name(out.name + ".unsigned"), out.with_name(out.name + ".pages")
    shared = out.with_name(out.name + ".shared.txt")  # what our own pages share with original texts: names and lengths
    for folder in (out, made, pages, shared):
        if folder.exists():
            raise SystemExit(f"{folder} is there already: name a new folder")
    ours = {
        "sharan": (REPO / "home/VERSION").read_text().strip() + "-1",
        "sharan-browser": re.fullmatch(r"[\w.-]+:.*/sharan-browser-(.+)\.aarch64\.rpm", BROWSER)[1],
        "sharan-camera": cargo("camera") + "-1",
        "sharan-gallery": cargo("gallery") + "-1",
    }
    # phones that have a version never get another package with the same number
    with urllib.request.urlopen(
        urllib.request.Request(f"{SITE}/latest", headers={"User-Agent": "sharan-release"}), timeout=60
    ) as r:
        there = dict(line.split()[:2] for line in r.read().decode().splitlines())
    same = [f"{name} {version}" for name, version in ours.items() if there.get(name) == version]
    if same:
        raise SystemExit(f"the website has these already, so a new build needs a new version: {', '.join(same)}")
    print(
        "to be made:",
        ", ".join(f"{n} {v} (the website has {there.get(n, 'none')})" for n, v in ours.items()),
        flush=True,
    )

    made.mkdir(parents=True)
    run("uv", "run", "package.py", cwd=REPO / "settings")
    run("uv", "run", HERE / "pack.py", made)
    run("uv", "run", HERE / "apps.py", "camera", "gallery", f"{made.as_posix()}/")
    host, file = BROWSER.split(":", 1)
    with open(made / Path(file).name, "wb") as f:
        run("ssh", host, f"cat {file}", stdout=f)
    rpms = sorted(f.name for f in made.glob("*.rpm"))
    assert rpms == sorted(f"{n}-{v}.aarch64.rpm" for n, v in ours.items()), rpms
    run(
        "uv", "run", HERE / "clean.py", f"--list={shared}", *[made / n for n in rpms if "browser" not in n]
    )  # the browser is another program's build
    run("uv", "run", "--no-project", "python", HERE / "server.py", made, out)
    run("uv", "run", "--no-project", "python", HERE / "upgrade.py", out)
    pages.mkdir()
    run("uv", "run", "--no-project", "python", REPO / "site/publish.py", out, "--show", pages)
    print(f"\nThe release is in {out}, its pages in {pages}:\n{(out / 'latest').read_text()}")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
