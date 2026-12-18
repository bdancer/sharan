"""uv run --no-project python publish.py <folder made by phone/package/server.py> [ssh name and folder of a server to try it on]
uv run --no-project python publish.py <the same folder> --show <folder>     only writes the pages there, to look at them first
uv run --no-project python publish.py <the same folder> --packages     only the packages and their lists: the pages stay as they are
The build for one phone: the newest folder device-<phone>-<version> beside the release, made by server.py. The pages offer its
file from device/<phone>/; device.py puts it there, and here nothing of it is deleted.
Runs on the Linux box, where the releases are (../phone/package/all.py).

Puts the pages, the packages and the public half of the key that signed them on the server, each file in one step and the lists
after the packages, so that a phone that looks at the same time never finds a list without its files. What is outdated there is
deleted at the end, each file by its name. Then it reads everything back over the web. Nothing goes up that our key has not
signed, see phone/package/sign.py.
The ssh name of the real server is in phone/build/host.txt. Only after a yes: what is there can be downloaded by anyone."""

import hashlib
import html
import io
import re
import subprocess
import sys
import tarfile
import time
import urllib.error
import urllib.request
from pathlib import Path

HERE = Path(__file__).parent
sys.path.insert(0, str(HERE.parent / "phone/package"))
import sign

SITE = base = "https://sailfish.bnblab.io"
show = Path(sys.argv.pop()) if "--show" in sys.argv else None
packages_only = "--packages" in sys.argv
sys.argv = [a for a in sys.argv if a not in ("--show", "--packages")]
packages = Path(sys.argv[1])
other = len(sys.argv) > 2  # a server to try it on
host, folder = (
    sys.argv[2:4] if other else ((HERE.parent / "phone/build/host.txt").read_text().strip(), "/var/www/sailfish")
)
files = {f.relative_to(packages).as_posix(): f.read_bytes() for f in packages.rglob("*") if f.is_file()}
assert {"latest", "repodata/repomd.xml"} <= files.keys(), "that is not a folder of server.py"
# one package sharan for everybody: the build without root's part (release 0.home) is never published
assert b"sharan@.service" in files["sharan.rpm"] and b"0.home" not in files["latest"], "not the whole package"
for n in files:
    if n.endswith(".rpm") or n == "repodata/repomd.xml":
        assert sign.whose(packages / n) == sign.FINGERPRINT, (
            f"{n} is not signed with our key: run phone/package/server.py"
        )
files |= {
    f.name: f.read_bytes()
    for p in ("*.html", "*.css", "*.txt", "*.sh", "*.png", "*.webp", "*.woff2")
    for f in HERE.glob(p)
    if not packages_only
}
files[sign.PUBLIC.name] = sign.PUBLIC.read_bytes()  # the public half of the key, which install.html tells how to check
assert b"PUBLIC KEY BLOCK" in files[sign.PUBLIC.name] and b"PRIVATE" not in files[sign.PUBLIC.name]
files |= {
    f"preview/{f.name}": f.read_bytes() for f in (HERE / "preview").iterdir() if not packages_only
}  # a page that nothing links to


def offer(latest, read, at=""):  # the file of each program, where the page asks for it
    global files
    for name, _, size, sha, file in (line.split() for line in latest.splitlines()):
        data = read(file)
        assert hashlib.sha256(data).hexdigest() == sha, f"{file} is not the file that the list names"
        link = (
            f'<p class="file"><a href="{at}{file}">{file}</a><span>{int(size) / 1e6:.{int(size) < 1e7:d}f} MB</span>'
            f'<span data-package="{name}"></span>'  # how often it was downloaded, filled in by the page
            f"<code>MD5 {hashlib.md5(data).hexdigest()}</code></p>"
        )
        files = {
            n: d.replace(f"{{{{{name}}}}}".encode(), link.encode()) if n.endswith(".html") else d
            for n, d in files.items()
        }


def shell(text):  # a shell script as HTML, colored as in an editor: comments, strings, $variables, keywords, functions
    parts = re.finditer(
        r"(?P<c>#[^\n]*)|(?P<s>\"(?:\\.|[^\"\\])*\"|'[^']*')|(?P<v>\$(?:\w+|\{[^}]*\}|\(|[?@#$]))"
        r"|(?P<k>\b(?:if|then|else|elif|fi|for|while|until|do|done|case|esac|in)\b)|(?P<f>^\w+(?=\(\)))|(?P<t>\w+|[^\w#\"'$]+|.)",
        text,
        re.MULTILINE,
    )
    return "".join(
        html.escape(m[0], quote=False)
        if m.lastgroup == "t"
        else f'<span class="{m.lastgroup}">{html.escape(m[0], quote=False)}</span>'
        for m in parts
    )


assert (
    shell('f() { echo "$a" # x\n')
    == '<span class="f">f</span>() { echo <span class="s">"$a"</span> <span class="c"># x</span>\n'
)
assert (
    shell("x=$HOME; if a; then b; fi")
    == 'x=<span class="v">$HOME</span>; <span class="k">if</span> a; <span class="k">then</span> b; <span class="k">fi</span>'
)
offer(files["latest"].decode(), files.get)
script = (HERE / "browser-report.sh").read_text(encoding="utf-8")
files = {
    n: d.replace(b"{{browser-report.sh}}", shell(script).encode()) if n.endswith(".html") else d
    for n, d in files.items()
}
devices = {}  # the newest build of each phone
for place in sorted(packages.parent.glob("device-*"), key=lambda f: [int(n) for n in re.findall(r"\d+", f.name)]):
    phone = re.fullmatch(r"device-([a-z0-9]+)-[\d.]+", place.name)
    if phone and (place / "latest").exists():
        devices[phone[1]] = place
for phone, place in devices.items():
    offer((place / "latest").read_text(), lambda f, d=place: (d / f).read_bytes(), f"device/{phone}/")


# a browser keeps a picture for days: a new one under an old name gets another address
def fresh(m):
    return (
        m[0]
        if m[2].decode() not in files
        else m[1] + m[2] + b"?" + hashlib.md5(files[m[2].decode()]).hexdigest()[:8].encode() + b'"'
    )


files = {
    n: re.sub(rb'((?:src|srcset|href)=")([\w.-]+\.(?:png|webp|css))"', fresh, d)
    if n.endswith(".html") and "/" not in n
    else d
    for n, d in files.items()
}
assert not any(b"{{" in d for n, d in files.items() if n.endswith(".html")), "a program of the page is not there"
if show:
    for n, d in files.items():
        if not n.endswith(".rpm") and "/" not in n:
            (show / n).write_bytes(d)
    raise SystemExit
last = ["repodata/repomd.xml", "repodata/repomd.xml.asc", "latest"]
order = sorted(files.keys() - set(last), key=lambda n: (n.endswith(".html"), not n.endswith(".rpm"), n)) + last


def there(n, tries=3):
    try:
        with urllib.request.urlopen(
            urllib.request.Request(f"{base}/{n}", headers={"User-Agent": "sharan-publish"}), timeout=120
        ) as r:  # is not counted as a download
            return hashlib.sha256(r.read()).hexdigest()
    except urllib.error.HTTPError as e:
        assert e.code == 404, e
    except (TimeoutError, urllib.error.URLError):  # a read that stalls once hung here for good
        if tries == 1:
            raise
        return there(n, tries - 1)


sums = {n: hashlib.sha256(files[n]).hexdigest() for n in order}
if not other:  # phones that have a version never get another one with the same number
    for n in order:
        assert not re.fullmatch(r"[a-z-]+-\d.*\.rpm", n) or there(n) in (None, sums[n]), (
            f"{n} is there with other contents: it needs a new version"
        )
buf = io.BytesIO()
with tarfile.open(fileobj=buf, mode="w") as tar:
    for n in order:
        t = tarfile.TarInfo(n)
        t.size, t.mtime = len(files[n]), int(time.time())
        tar.addfile(t, io.BytesIO(files[n]))
folders = sorted({n.split("/")[0] for n in order if "/" in n})
steps = (
    f"set -e; umask 022; new=$(mktemp -d {folder}.new.XXXXXX); tar xf - -C $new --no-same-owner; mkdir -p "
    + " ".join(f"{folder}/{d}" for d in folders)
    + "\n"
)
steps += (
    "".join(f"mv -f $new/{n} {folder}/{n}\n" for n in order)
    + "rm -d "
    + " ".join(f"$new/{d}" for d in folders)
    + " $new\n"
)
subprocess.run(["ssh", host, steps], input=buf.getvalue(), check=True)

if not other:
    for n in order:
        assert there(n) == sums[n], f"{n} is different on the web"
else:
    there = subprocess.run(
        ["ssh", host, f"cd {folder} && sha256sum " + " ".join(order)], check=True, capture_output=True, text=True
    ).stdout
    assert dict(reversed(line.split()) for line in there.splitlines()) == sums
find = f"cd {folder} && find . repodata preview -maxdepth 1 -type f 2>/dev/null | sed 's#^\\./##' | sort -u"
old = [
    n
    for n in subprocess.run(["ssh", host, find], check=False, capture_output=True, text=True).stdout.split()
    if n not in files and n != "downloads.json" and not packages_only  # the pages there name the files they offer
]
assert all(re.fullmatch(r"(?:repodata/|preview/)?[\w.+-]+", n) for n in old), old
if old:
    subprocess.run(["ssh", host, f"cd {folder} && rm -- " + " ".join(old)], check=True)
    print("deleted there:", *old, sep="\n  ")
print(f"{len(order)} files, {sum(map(len, files.values())) >> 20} MB on {host}:{folder}, all as here")
