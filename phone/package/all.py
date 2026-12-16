"""uv run --no-project python all.py <new folder>     the whole release. It uses the build containers on the Linux box; beside another build of the home screen, OBJECTS=<a volume name of your own>

Builds everything from what lies in the folders now and puts it into a folder that is not there yet, as the website needs it:
Sharan (the home screen, Settings, the keyboard and the look for the original apps, from this repository), Camera and Gallery
(from ../sharan_camera and ../sharan_gallery), and the Browser, whose finished rpm is fetched from where
phone/build/browser.txt says. Every rpm is
signed on this computer, the lists for the phones are made and signed, and the pages are written with the sizes and sums of
exactly these files: <new folder>.pages, to look at them. <new folder>.unsigned keeps the rpms as they were built.
<new folder>.shared.txt lists what our own pages share with original texts (names and lengths only, see clean.py).

A version that the website has already is never made again with other contents: it stops and says which one to raise.
The keyboard's word lists (sharan-words) have a version of their own, home/keyboard/words/VERSION, raised by hand: while it is
the website's, the published rpm goes into the release as it is, and only if the new build holds the very same files.
Before anything is signed the packages are checked for pieces of the phone's original software (clean.py), and at the end
the new package's own scripts are tried on a made-up phone (upgrade.py). Nothing is uploaded: that is ../../site/publish.py.
"""

import hashlib
import os
import re
import struct
import subprocess
import sys
import urllib.request
from pathlib import Path

import sign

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


def get(name):
    with urllib.request.urlopen(
        urllib.request.Request(f"{SITE}/{name}", headers={"User-Agent": "sharan-release"}), timeout=600
    ) as r:
        return r.read()


def held(rpm):
    """Each file of an rpm with the sum that its header names"""
    entries, store, _ = sign.block(sign.parts(rpm)[1], 0)
    tags = {tag: (kind, at, count) for tag, kind, at, count in entries}

    def value(tag):
        kind, at, count = tags[tag]
        return struct.unpack_from(f">{count}I", store, at) if kind == 4 else store[at:].split(b"\0")[:count]

    folders, names, index, sums = value(1118), value(1117), value(1116), value(1035)
    return {folders[i] + n: s for i, n, s in zip(index, names, sums, strict=True)}


def words_again(built, line):
    """The published sharan-words in the place of the new build of the same version, which must hold the same files"""
    _, version, _, sha, file = line
    data = get(file)
    assert hashlib.sha256(data).hexdigest() == sha, f"{file} on the website is not the file that its list names"
    if held(data) != held(built.read_bytes()):
        raise SystemExit(
            f"the word lists differ from sharan-words {version} on the website: raise home/keyboard/words/VERSION"
        )
    built.write_bytes(data)
    assert sign.whose(built) == sign.FINGERPRINT, f"{file} on the website is not signed with our key"
    print(f"sharan-words {version}: the website's file, the lists are the same", flush=True)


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
        "sharan-words": (REPO / "home/keyboard/words/VERSION").read_text().strip() + "-1",
    }
    # phones that have a version never get another package with the same number
    lines = {line.split()[0]: line.split() for line in get("latest").decode().splitlines()}
    there = {name: line[1] for name, line in lines.items()}
    same = [
        f"{name} {version}" for name, version in ours.items() if there.get(name) == version and name != "sharan-words"
    ]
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
    arch = lambda name: "noarch" if name == "sharan-words" else "aarch64"
    assert rpms == sorted(f"{n}-{v}.{arch(n)}.rpm" for n, v in ours.items()), rpms
    if there.get("sharan-words") == ours["sharan-words"]:  # so the website never gets another file of the same version
        words_again(made / f"sharan-words-{ours['sharan-words']}.noarch.rpm", lines["sharan-words"])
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
