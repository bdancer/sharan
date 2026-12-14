# /// script
# dependencies = []
# ///
"""uv run check.py [step ...]      every check of the home screen: format, compilers, static analysis, sanitizers, the interface in a
virtual screen, profile. It runs in the image "sharan-home-build" on the Linux box (ssh cachyos), which gets nothing but this folder
and, for the package, the Settings app that ../settings/package.py has made and, when ../phone/package/pack.py calls it, root's part.
Steps: see test/inside.py. No step named: all of them. Exit code 0 only without any finding. The pictures go into $OUT or build/pictures."""

import io
import os
import subprocess
import sys
import tarfile
import threading
from pathlib import Path

HERE = Path(__file__).resolve().parent
SKIP = {"build", "__pycache__"}


def sources():
    data = io.BytesIO()
    with tarfile.open(fileobj=data, mode="w") as tar:
        tar.add(HERE, "home", filter=lambda i: None if SKIP & set(i.name.split("/")) else i)
        if "package" in sys.argv:
            tar.add(HERE.parent / "settings/build", "settings")
            if more := os.environ.get("SHARAN_MORE"):  # root's part of the package, see ../phone/package/pack.py
                with tarfile.open(more) as part:
                    for member in part:
                        tar.addfile(member, part.extractfile(member) if member.isfile() else None)
    return data.getvalue()


def main():
    out = Path(os.environ.get("OUT") or HERE / "build/pictures")
    out.mkdir(parents=True, exist_ok=True)
    if not sys.argv[1:] or "scripts" in sys.argv:  # every script of this repository, see ../ruff.toml
        scripts = subprocess.run(
            ["git", "ls-files", "*.py"], cwd=HERE.parent, check=True, capture_output=True, text=True
        ).stdout.split()
        for way in (["check"], ["format", "--check"]):
            subprocess.run(["uvx", "ruff@0.17.7", *way, *scripts], cwd=HERE.parent, check=True)
    # what was compiled stays in a volume, so that only what changed is compiled again
    inside = "mkdir -p /w && cd /w && tar x && cd home && exec python3 test/inside.py " + " ".join(sys.argv[1:])
    p = subprocess.Popen(
        [
            "ssh",
            "cachyos",
            "docker",
            "run",
            "--rm",
            "-i",
            "--privileged",
            "--cpus",
            "8",
            "--shm-size",
            "1g",
            "-v",
            os.environ.get("OBJECTS", "sharan-home-objects")
            + ":/w/home/build",  # OBJECTS: a volume of one's own, to build beside others
            "sharan-home-build",
            f"sh -c '{inside}'",
        ],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
    )
    threading.Thread(target=lambda: (p.stdin.write(sources()), p.stdin.close()), daemon=True).start()
    made = p.stdout.read()  # the pictures, as a tar; what is said comes through stderr
    if made:
        with tarfile.open(fileobj=io.BytesIO(made)) as tar:
            tar.extractall(out, filter="data")
    return p.wait()


if __name__ == "__main__":
    sys.exit(main())
