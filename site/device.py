"""uv run --no-project python device.py <folder made by server.py> <phone>     the build for one phone, at
https://sailfish.bnblab.io/device/<phone>/: the packages first, the lists last, then every file read back over the web.

A phone's build (the browser for a port whose system lacks something, like miami) has a source of its own. On the Linux box:
build it in its repository (package.py ... <phone>), sign it with ../phone/package/server.py into
../phone/build/package/device-<phone>-<version>, put it there with this, then publish.py, whose pages offer the newest one."""

import hashlib
import io
import subprocess
import sys
import tarfile
import time
import urllib.request
from pathlib import Path

src, device = Path(sys.argv[1]), sys.argv[2]
assert device.isalnum(), device
host = (Path(__file__).parents[1] / "phone/build/host.txt").read_text().strip()
folder = f"/var/www/sailfish/device/{device}"
files = {f.relative_to(src).as_posix(): f.read_bytes() for f in src.rglob("*") if f.is_file()}
sys.path.insert(0, str(Path(__file__).parents[1] / "phone/package"))
import sign

for n in files:  # nothing goes up that our key has not signed
    if n.endswith(".rpm") or n == "repodata/repomd.xml":
        assert sign.whose(src / n) == sign.FINGERPRINT, f"{n} is not signed with our key: run server.py"
last = ["repodata/repomd.xml", "repodata/repomd.xml.asc", "latest"]
order = sorted(files.keys() - set(last), key=lambda n: (not n.endswith(".rpm"), n)) + last
buf = io.BytesIO()
with tarfile.open(fileobj=buf, mode="w") as tar:
    for n in order:
        t = tarfile.TarInfo(n)
        t.size, t.mtime = len(files[n]), int(time.time())
        tar.addfile(t, io.BytesIO(files[n]))
steps = (
    f"set -e; umask 022; mkdir -p {folder}/repodata; new=$(mktemp -d {folder}.new.XXXXXX); "
    "tar xf - -C $new --no-same-owner\n"
    + "".join(f"mv -f $new/{n} {folder}/{n}\n" for n in order)
    + "rm -d $new/repodata $new\n"
)
subprocess.run(["ssh", host, steps], input=buf.getvalue(), check=True)
for n in order:
    req = urllib.request.Request(
        f"https://sailfish.bnblab.io/device/{device}/{n}", headers={"User-Agent": "sharan-publish"}
    )
    with urllib.request.urlopen(req) as r:
        assert hashlib.sha256(r.read()).hexdigest() == hashlib.sha256(files[n]).hexdigest(), n
    print("ok", n)
