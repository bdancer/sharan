# /// script
# dependencies = []
# ///
"""uv run clean.py [--list=<file>] <rpm or unpacked folder ...>     it unpacks an rpm in the container of server.py

Is anything of the phone's original software in a package? No file of it may be one of the original files, and none may
hold 40 characters in a row that stand in one of their texts (white space counts as one space). The originals are the copies
of the phone's folders that lie beside this repository (stock-*) and are never published. It names files and counts, never
the words themselves. Exit 1 when it finds something. Not counted: a row of one sign (a line of = or -), which is nobody's
work; a piece that is one name from end to end (a path, a key, the id of a page: no white space in it), which is how the
system calls a thing, and these are counted and listed; the words of the license texts that the package itself carries (/usr/share/licenses: MIT, BSD, OFL and the like, which
the open files among the originals quote in their first lines too), wherever they stand; and what ALLOWED names with its
reason. Counted, but no finding: what OWN names; --list=<file> writes those down, names and lengths only.
OWN and ALLOWED, and the work itself, are in sync/src/bin/pack.rs (clean).
"""

import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from pack import IMAGE, container, maker


def unpacked(rpm, to):
    """The files of an rpm as a tar, named as the rpm"""
    tar = to / f"{rpm.name}.tar"
    with open(tar, "wb") as f:
        subprocess.run(
            [
                "ssh",
                "cachyos",
                f"docker run --rm -i {IMAGE} sh -c 'mkdir /x && cd /x && rpm2cpio | cpio -idm --quiet && tar c .'",
            ],
            input=rpm.read_bytes(),
            check=True,
            stdout=f,
        )
    return tar


if __name__ == "__main__":
    listed = [a for a in sys.argv[1:] if a.startswith("--list=")]
    packages = [Path(a) for a in sys.argv[1:] if not a.startswith("--list=")]
    if any(p.suffix == ".rpm" for p in packages):
        container()
    program = maker()
    with tempfile.TemporaryDirectory() as t:
        packages = [p if p.is_dir() else unpacked(p, Path(t)) for p in packages]
        # the copies of the phone's folders (stock-*) lie beside this repository's folders
        sys.exit(subprocess.run([program, "clean", HERE.parents[1], *listed, *packages], check=False).returncode)
