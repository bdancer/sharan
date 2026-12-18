"""uv run --no-project python all.py <new folder>     the whole release. It uses the build containers on the Linux box; beside another build of the home screen, OBJECTS=<a volume name of your own>

Builds everything from what lies in the folders now and puts it into a folder that is not there yet, as the website needs it:
Sharan (the home screen, Settings, the keyboard and the look for the original apps, from this repository), Camera and Gallery
(from ../sharan_camera and ../sharan_gallery), and the Browser, whose finished rpm lies on the Linux box where
phone/build/browser.txt says. The Linux box signs every rpm, makes and signs the lists for the phones, and writes the pages
with the sizes and sums of exactly these files, in its clone of this repository (~/src/sharan, phone/build/package): the
rpms made here go there once, and the browser's never leaves it. Here: <new folder> without the browser, for the test,
<new folder>.pages to look at, <new folder>.unsigned with the rpms as they were built here.
<new folder>.shared.txt lists what our own pages share with original texts (names and lengths only, see clean.py).

A version that the website has already is never made again with other contents: it stops and says which one to raise.
The keyboard's word lists (sharan-words) have a version of their own, home/keyboard/words/VERSION, raised by hand: while it is
the website's, the published rpm goes into the release as it is, and only if the new build holds the very same files.
Before anything is signed the packages are checked for pieces of the phone's original software (clean.py), and at the end
the new package's own scripts are tried on a made-up phone (upgrade.py). Nothing is uploaded: that is ../../site/publish.py,
on the Linux box, as the end says.
"""

import hashlib
import io
import os
import re
import struct
import subprocess
import sys
import tarfile
import urllib.request
from pathlib import Path

import sign
from box import box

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
    rpms = sorted(f.name for f in made.glob("*.rpm"))
    arch = lambda name: "noarch" if name == "sharan-words" else "aarch64"
    assert rpms == sorted(f"{n}-{v}.{arch(n)}.rpm" for n, v in ours.items() if n != "sharan-browser"), rpms
    if there.get("sharan-words") == ours["sharan-words"]:  # so the website never gets another file of the same version
        words_again(made / f"sharan-words-{ours['sharan-words']}.noarch.rpm", lines["sharan-words"])
    run("uv", "run", HERE / "clean.py", f"--list={shared}", *[made / n for n in rpms])  # the browser: another program's
    # The Linux box signs the release, makes its lists and publishes it: the rpms made here go there once, the browser's is
    # there already, and the browser never comes here.
    same_code()
    host, file = BROWSER.split(":", 1)
    assert host == "cachyos", "the browser's rpm is on the Linux box"
    send(made, f"{PLACE}/{made.name}")
    run(
        *box(
            f"cp {file} {PLACE}/{made.name}/ && cd {BOX}/phone/package && {PYTHON} server.py {RELEASES}/{made.name} {RELEASES}/{out.name}"
        )
    )
    fetch(
        f"{PLACE}/{out.name}", out
    )  # without the browser: for the test here, which needs the phone's files of this computer
    run("uv", "run", "--no-project", "python", HERE / "upgrade.py", out)
    run(
        *box(
            f"mkdir {PLACE}/{pages.name} && cd {BOX}/site && {PYTHON} publish.py {RELEASES}/{out.name} --show {RELEASES}/{pages.name}"
        )
    )
    fetch(f"{PLACE}/{pages.name}", pages)
    print(
        f"\nThe release is on the Linux box in ~/{PLACE}/{out.name}, its pages here in {pages}:\n{(out / 'latest').read_text()}"
        f"To publish it: ssh cachyos 'cd {BOX}/site && {PYTHON} publish.py {RELEASES}/{out.name}'"
    )


# On the Linux box: the clone of this repository (from its home folder), and its folder of releases
BOX = "src/sharan"
PLACE, RELEASES = f"{BOX}/phone/build/package", "../build/package"
PYTHON = "uv run --no-project python"
SCRIPTS = ("phone/package/box.py", "phone/package/server.py", "phone/package/sign.py", "site/publish.py")


def same_code():
    """The box signs and publishes with its own copy of these scripts: it fetches them from GitHub, they must be these"""
    sums = subprocess.run(
        box(f"cd {BOX} && git pull -q --ff-only && sha256sum {' '.join(SCRIPTS)}"),
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    theirs = dict(reversed(line.split()) for line in sums.splitlines())
    for name in SCRIPTS:
        if theirs.get(name) != hashlib.sha256((REPO / name).read_bytes()).hexdigest():
            raise SystemExit(f"{name} on the Linux box is not the one here: commit and push it first")


def send(folder, there):
    """The files of a folder to a new folder on the box"""
    buf = io.BytesIO()
    with tarfile.open(fileobj=buf, mode="w") as tar:
        for f in sorted(folder.iterdir()):
            tar.add(f, f.name)
    subprocess.run(box(f"mkdir {there} && tar x -C {there}"), input=buf.getvalue(), check=True)


def fetch(there, folder):
    """A folder of the box to a new one here, without the browser's rpms, which only the box keeps"""
    data = subprocess.run(
        box(f"cd {there} && tar c --exclude='sharan-browser*.rpm' ."), check=True, stdout=subprocess.PIPE
    ).stdout
    folder.mkdir()
    with tarfile.open(fileobj=io.BytesIO(data)) as tar:
        tar.extractall(folder, filter="data")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
