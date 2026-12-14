# /// script
# dependencies = ["numpy"]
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
"""

import hashlib
import io
import itertools
import re
import subprocess
import sys
import tarfile
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from pack import IMAGE, container

N = 40
# file names in the package, each with its reason
ALLOWED = (
    r"^usr/share/sharan/recipes$",
)  # it holds sums, numbers and the names of the phone's files that the look is made from
# The home screen's own pages and keyboard, written by us for the same system as the originals: they share what every program
# in this language shares with every other (the lines that name the modules, "anchors { ... }", names of the system's services).
# They are counted and shown, so that a rise is seen. A copy would show as a long piece: LONGEST is where it becomes a finding.
OWN, LONGEST = r"^usr/share/sharan-home/", 200
squeezed = lambda data: re.sub(rb"\s+", b" ", data)


def hashes(data):
    """A number for every run of N bytes"""
    a = np.frombuffer(data, dtype=np.uint8).astype(np.uint64)
    if len(a) < N:
        return np.empty(0, np.uint64)
    h = np.zeros(len(a) - N + 1, np.uint64)
    for i in range(N):  # wraps around on purpose
        h = h * np.uint64(1099511628211) + a[i : len(a) - N + 1 + i]
    return h


def found(numbers, known):
    """The places of the numbers that are among the known ones (which are in order)"""
    at = np.minimum(np.searchsorted(known, numbers), len(known) - 1)
    return np.flatnonzero(known[at] == numbers)


def originals():
    """The sums of all original files, and the numbers of their texts"""
    sums, texts = set(), []
    for f in (f for top in sorted(HERE.parents[1].glob("stock-*")) for f in top.rglob("*") if f.is_file()):
        data = f.read_bytes()
        sums.add(hashlib.sha256(data).digest())
        if b"\0" not in data:
            texts.append(squeezed(data))
    assert texts, "the copies of the phone's folders (stock-*) are not here"
    return sums, np.unique(np.concatenate([hashes(t) for t in texts]))


def max_run(hit):
    """The longest row of places that follow each other"""
    best = now = 1
    for a, b in itertools.pairwise(hit):
        now = now + 1 if b - a == 1 else 1
        best = max(best, now)
    return best


def unpacked(rpm):
    if rpm.is_dir():
        return {f.relative_to(rpm).as_posix(): f.read_bytes() for f in rpm.rglob("*") if f.is_file()}
    said = subprocess.run(
        [
            "ssh",
            "cachyos",
            f"docker run --rm -i {IMAGE} sh -c 'mkdir /x && cd /x && rpm2cpio | cpio -idm --quiet && tar c .'",
        ],
        input=rpm.read_bytes(),
        check=True,
        capture_output=True,
    ).stdout
    with tarfile.open(fileobj=io.BytesIO(said)) as tar:
        return {m.name[2:]: tar.extractfile(m).read() for m in tar if m.isfile()}


def shared(data, known):
    """The pieces of this text that stand in an original one: how many, how long the longest is, and how many more are single names"""
    data = squeezed(data)
    # (two different pieces with the same number: once in more files than there are atoms. Then it says so for nothing.)
    hit = found(hashes(data), known).tolist()
    rows, first = [], None
    for at, after in zip(hit, [*hit[1:], None]):
        first = at if first is None else first
        if after != at + 1:
            rows.append(data[first : at + N])
            first = None
    rows = [r for r in rows if len(set(r)) > 4]  # a line of = or -
    names = sum(b" " not in r.strip() for r in rows)  # a path, a key, the id of a page: how the system calls a thing
    texts = [r for r in rows if b" " in r.strip()]
    return len(texts), max(map(len, texts), default=0), names


if __name__ == "__main__":
    names = [a for a in sys.argv[1:] if not a.startswith("--list=")]
    listed = next((Path(a.removeprefix("--list=")) for a in sys.argv[1:] if a.startswith("--list=")), None)
    if any(Path(a).suffix == ".rpm" for a in names):
        container()
    sums, all_known = originals()
    bad, lines = 0, []
    for rpm in map(Path, names):
        files, own, named = unpacked(rpm), [], []
        # what the package's own license texts say is not the phone maker's, wherever it stands
        licenses = [hashes(squeezed(d)) for n, d in files.items() if n.startswith("usr/share/licenses/")]
        known = np.setdiff1d(all_known, np.concatenate(licenses)) if licenses else all_known
        for name, data in sorted(files.items()):
            if hashlib.sha256(data).digest() in sums and data.strip():
                bad += 1
                print(f"{rpm.name}: {name} is an original file")
                continue
            pieces, longest, names = shared(data, known)
            if any(re.search(a, name) for a in ALLOWED):
                continue
            if names:
                named.append(f"{rpm.name}: {name}: {names} name(s) of the system's files, keys or pages")
            if not pieces:
                continue
            # the lines that name the modules can be written in one way only: a long row of them is no copied block
            if (
                re.search(OWN, name)
                and shared(re.sub(rb"(?m)^\s*\.?(import|pragma)\b[^\n]*$", b"\0", data), known)[1] < LONGEST
            ):
                own.append((longest, pieces, name))
                continue
            bad += 1
            print(
                f"{rpm.name}: {name} holds {pieces} piece(s) of an original text, the longest of {longest} characters",
                flush=True,
            )
        if own:
            lines += [
                f"{rpm.name}: {name}: {pieces} piece(s), the longest of {longest} characters"
                for longest, pieces, name in own
            ]
            print(
                f"{rpm.name}: {len(own)} of our own pages share {sum(o[1] for o in own)} short pieces with original texts, the"
                f" longest of {max(own)[0]} characters in {max(own)[2]}: counted, not a finding (see OWN)"
            )
        lines += named
        print(
            f"{rpm.name}: {len(named)} files hold names that the system has for its files, keys and pages: counted, not a finding"
        )
        print(f"{rpm.name}: {len(files)} files looked at", flush=True)
    if listed:
        listed.write_text("\n".join(lines) + "\n", encoding="utf-8")
    sys.exit(1 if bad else 0)
