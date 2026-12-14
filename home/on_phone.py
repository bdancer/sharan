# /// script
# dependencies = []
# ///
"""The home screen on a real phone ("ssh jolla"), as a test copy in a window over the running one: no root, nothing installed, nothing in the
phone's settings touched, everything in ~/home-test. The people and messages in it are made up. The phone must be unlocked, and stays so.
    uv run on_phone.py send            builds the test copy and puts it on the phone
    uv run on_phone.py story           the story of test/story.py with pictures, into $OUT or build/phone
    uv run on_phone.py typing          does the phone's own keyboard come and go as it should, with pictures
    uv run on_phone.py keys [part...]  Sharan's keyboard in the test copy, tap by tap, with pictures: test/keys.py
    uv run on_phone.py films           every frame of what one does most with the installed browser
    uv run on_phone.py numbers         start, memory, idle wakeups, frames while swiping: METRIC lines"""

import os
import subprocess
import sys
import tarfile
import threading
from pathlib import Path

from check import HERE, sources

AT = "home-test"
BUS = 47811
OUT = Path(os.environ.get("OUT") or HERE / "build/phone")


def ssh(command, check=False, **more):
    return subprocess.run(["ssh", "jolla", command], check=check, stdout=subprocess.PIPE, **more)


def send():
    made = HERE / "build/pictures/phone.tar"
    if subprocess.run(["uv", "run", "check.py", "phone"], check=False, cwd=HERE).returncode:
        sys.exit("it was not built")
    ssh(f"mkdir -p {AT} && cd {AT} && tar x", input=made.read_bytes(), check=True)


def pump(source, target):
    while data := os.read(source.fileno(), 65536):
        target.write(data)
        target.flush()
    target.close()


def tell(what):
    """The phone's shell and the container that tells it what to do are joined here"""
    here = "127.0.0.1"
    far = subprocess.Popen(
        [
            "ssh",
            "-o",
            "ExitOnForwardFailure=yes",
            "-L",
            f"{here}:{BUS}:/home/defaultuser/{AT}/run/bus",
            "jolla",
            f"sh {AT}/test/phone.sh",
        ],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
    )
    if far.stdout.readline() != b"ready\n":
        sys.exit("the phone's side did not start")
    data = sources()
    driver = subprocess.Popen(
        [
            "ssh",
            "-o",
            "ExitOnForwardFailure=yes",
            "-R",
            f"{here}:{BUS}:{here}:{BUS}",
            "cachyos",
            f"docker run --rm -i --network host sharan-home-build sh -c 'mkdir -p /w && cd /w && head -c {len(data)} | tar x && exec setpriv --reuid 100000 --regid 100000 --clear-groups python3 home/test/real.py {BUS} {what} {' '.join(sys.argv[2:])}'",
        ],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
    )
    driver.stdin.write(data)
    driver.stdin.flush()
    threading.Thread(target=pump, args=(far.stdout, driver.stdin), daemon=True).start()
    threading.Thread(target=pump, args=(driver.stdout, far.stdin), daemon=True).start()
    code = driver.wait()
    try:
        far.wait(15)
    except subprocess.TimeoutExpired:
        far.kill()
    if what in ("story", "typing", "keys", "films"):
        OUT.mkdir(parents=True, exist_ok=True)
        with subprocess.Popen(
            ["ssh", "jolla", f"cd {AT}/pictures && tar c $(find . -type f -newer ../run/began)"], stdout=subprocess.PIPE
        ) as p:
            try:
                with tarfile.open(fileobj=p.stdout, mode="r|") as tar:
                    tar.extractall(OUT, filter="data")
            except tarfile.ReadError:  # tar writes nothing when there is nothing to pack
                print("no new pictures")
    return code


if __name__ == "__main__":
    what = sys.argv[1] if len(sys.argv) > 1 else ""
    if what == "send":
        send()
    elif what in ("story", "typing", "keys", "films", "numbers"):
        sys.exit(tell(what))
    else:
        sys.exit(__doc__)
