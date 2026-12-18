"""uv run --no-project python sign.py <rpm or repomd.xml ...>      signs each file with the key "Sharan Packages"
uv run --no-project python sign.py --check <file ...>           says whose signature each one carries

An rpm gets the signature of its header into itself, as rpmsign does it (the header holds the sum of the contents); every other
file gets <file>.asc beside it. The key lies on this computer and the Linux box only, in the folder KEY: the web server serves
what it is given and can sign nothing, so a break-in there cannot hand software to phones. The phones check with the public half, which comes
with the package sharan (helper) and lies on the website."""

import os
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

# GNUPGHOME: ~/.sharan-key, on this computer and on the Linux box. Another one in SHARAN_KEY (the test of a wrong signature
# uses one), or named in phone/build/key.txt, a file that is not in the repository
NAMED = Path(__file__).parents[2] / "phone/build/key.txt"
KEY = os.environ.get("SHARAN_KEY") or (
    NAMED.read_text().strip() if NAMED.exists() else str(Path.home() / ".sharan-key")
)
FINGERPRINT = "D8D28B27F264CDA33D8D4BF55DE61F3EEC948598"
PUBLIC = Path(__file__).with_name("sharan-packages.asc")
LEAD, ENTRY, HEAD = 96, struct.Struct(">IIiI"), struct.Struct(">4s4xII")
SIGNATURES, RSA, RESERVED, BIN = 62, 268, 1008, 7  # tags of the signature header, and the kind "bytes"
PAYLOAD = 5092  # in the main header: the sum of the contents
REPLACED = {SIGNATURES, RSA, RESERVED, 267, 1002, 1005}  # the old frame, old signatures, room kept for them
WIDTH = {3: 2, 4: 4, 5: 8}  # numbers start at a multiple of their size


def gpg(*words, data=None):
    return subprocess.run(
        ["gpg", "--homedir", KEY, "--batch", "--no-tty", *words], input=data, check=True, capture_output=True
    ).stdout


def signature(data, armor=False):
    """Of these bytes, apart from them"""
    kind = ["--armor"] if armor else []
    return gpg(
        "--local-user", FINGERPRINT, "--digest-algo", "SHA256", *kind, "--detach-sign", "--output", "-", data=data
    )


def signer(data, sign):
    """The fingerprint of the key whose signature of data this is, or None"""
    with tempfile.TemporaryDirectory() as t:
        Path(t, "s").write_bytes(sign)
        Path(t, "d").write_bytes(data)
        said = subprocess.run(
            ["gpg", "--homedir", KEY, "--batch", "--no-tty", "--status-fd", "1", "--verify", "s", "d"],
            cwd=t,
            check=False,
            capture_output=True,
            text=True,
        ).stdout
    return next((line.split()[-1] for line in said.splitlines() if line.startswith("[GNUPG:] VALIDSIG ")), None)


def block(data, at):
    """A header of an rpm at this place: its entries (tag, kind, offset, count), its bytes, and where it ends"""
    magic, count, size = HEAD.unpack_from(data, at)
    assert magic == b"\x8e\xad\xe8\x01", "not a header of an rpm"
    first = at + HEAD.size
    entries = [ENTRY.unpack_from(data, first + ENTRY.size * i) for i in range(count)]
    store = first + ENTRY.size * count
    return entries, data[store : store + size], store + size


def size(kind, count, raw):
    """How many bytes an entry of this kind has"""
    if kind in WIDTH:
        return count * WIDTH[kind]
    if kind in (6, 8, 9):  # texts, each one ends with a zero byte
        end = 0
        for _ in range(count):
            end = raw.index(b"\0", end) + 1
        return end
    return count


def parts(data):
    """The entries of the signature header with their bytes, everything behind it, and of that the header that is signed"""
    assert data[:4] == b"\xed\xab\xee\xdb", "not an rpm"
    entries, store, end = block(data, LEAD)
    held = [(tag, kind, count, store[at : at + size(kind, count, store[at:])]) for tag, kind, at, count in entries]
    rest = data[end + -end % 8 :]
    return held, rest, rest[: block(rest, 0)[2]]


def signed(data, sign=True):
    """The same rpm with our signature of its header in the place of whatever signatures it had; sign=False: with none"""
    held, rest, header = parts(data)
    # the signature is over the header only: that must hold the sum of the contents (rpm 4.14 and newer write it)
    assert any(tag == PAYLOAD for tag, *_ in block(rest, 0)[0]), (
        "this rpm's header does not hold the sum of its contents"
    )
    mark = signature(header) if sign else b""
    index, store = b"", b""
    for tag, kind, count, value in sorted(
        [e for e in held if e[0] not in REPLACED] + [(RSA, BIN, len(mark), mark)] * sign
    ):
        store += b"\0" * (-len(store) % WIDTH.get(kind, 1))
        index += ENTRY.pack(tag, kind, len(store), count)
        store += value
    # the frame: one entry in front that points to its twin at the end, which says how many entries lie before it
    count = len(index) // ENTRY.size + 1
    index = ENTRY.pack(SIGNATURES, BIN, len(store), ENTRY.size) + index
    store += ENTRY.pack(SIGNATURES, BIN, -ENTRY.size * count, ENTRY.size)
    head = HEAD.pack(b"\x8e\xad\xe8\x01", count, len(store)) + index + store
    return data[:LEAD] + head + b"\0" * (-len(head) % 8) + rest


def whose(file):
    """The fingerprint of the key that signed this file (an rpm: its header; another file: by <file>.asc beside it), or None"""
    data = file.read_bytes()
    if file.suffix != ".rpm":
        other = file.with_name(file.name + ".asc")
        return signer(data, other.read_bytes()) if other.exists() else None
    held, _, header = parts(data)
    return next((signer(header, value) for tag, _, _, value in held if tag == RSA), None)


def main(files):
    for f in files:
        if f.suffix == ".rpm":
            f.write_bytes(signed(f.read_bytes()))
        else:
            f.with_name(f.name + ".asc").write_bytes(signature(f.read_bytes(), armor=True))


if __name__ == "__main__":
    named = [Path(a) for a in sys.argv[1:] if a != "--check"]
    if "--check" in sys.argv:
        for f in named:
            print(whose(f) or "NO VALID SIGNATURE", f.name)
    else:
        main(named)
