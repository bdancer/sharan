"""uv run server.py <folder with rpms> <new folder>     everything that https://sailfish.bnblab.io/ needs of our packages

Beside the rpm files: <name>.rpm, always the newest; "latest", the list that the phones read (name, version, size,
sha256, file); repodata, the list for pkcon and zypper; and the public half of the key that signed them. Every rpm is
signed first, and the list of repodata afterwards (repomd.xml.asc), where this runs: on the Linux box, so the packages stay
there (box.py, whose container makes the lists). The key never goes to the web server, see sign.py. The folder with the
rpms is not changed.
"""

import io
import subprocess
import sys
import tarfile
from pathlib import Path

import sign
from box import IMAGE, box, container, quoted

MAKE = r"""mkdir /work /work/out && cd /work/out && tar x && chmod 644 *.rpm
rpm -qp --qf '%{NAME} %{VERSION}-%{RELEASE} %{NAME}-%{VERSION}-%{RELEASE}.%{ARCH}.rpm\n' *.rpm 2> /dev/null | sort -V > /work/all
while read -r name version file; do [ -f "$file" ] || { echo "$file has another name" >&2; exit 1; }; done < /work/all
createrepo_c --quiet --general-compress-type=gz --no-database . >&2 || exit 1
for name in $(cut -d' ' -f1 /work/all | uniq); do
    set -- $(grep "^$name " /work/all | tail -n 1)
    echo "$1 $2 $(stat -c %s "$3") $(sha256sum "$3" | cut -d' ' -f1) $3"
    cp "$3" "$name.rpm"
done > latest
cat latest >&2; tar c ."""


def main(rpms, out):
    if out.exists():
        raise SystemExit(f"{out} is there already")
    buf = io.BytesIO()
    with tarfile.open(fileobj=buf, mode="w") as tar:
        for f in sorted(rpms.glob("*-*-*.rpm")):
            # one that is on the website already stays as it is there: a new signature would make it another file
            data = f.read_bytes() if sign.whose(f) == sign.FINGERPRINT else sign.signed(f.read_bytes())
            t = tarfile.TarInfo(f.name)
            t.size, t.mtime = len(data), int(f.stat().st_mtime)
            tar.addfile(t, io.BytesIO(data))
    container()
    data = subprocess.run(
        box(f"docker run --rm -i {IMAGE} sh -c {quoted(MAKE)}"),
        input=buf.getvalue(),
        check=True,
        stdout=subprocess.PIPE,
    ).stdout
    out.mkdir(parents=True)
    with tarfile.open(fileobj=io.BytesIO(data)) as tar:
        tar.extractall(out, filter="data")
    sign.main([out / "repodata/repomd.xml"])
    (out / sign.PUBLIC.name).write_bytes(sign.PUBLIC.read_bytes())  # the public half of the key, for the website
    for f in [*out.glob("*.rpm"), out / "repodata/repomd.xml"]:
        assert sign.whose(f) == sign.FINGERPRINT, f"{f.name} is not signed"


if __name__ == "__main__":
    main(Path(sys.argv[1]), Path(sys.argv[2]))
