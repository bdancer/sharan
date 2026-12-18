# /// script
# dependencies = ["pillow", "ziglang", "cargo-zigbuild"]
# ///
"""uv run apps.py [camera] [gallery] [folder/]     makes sharan-camera-<version>.aarch64.rpm and sharan-gallery-... in
build/package/rpms, or in the folder (named with a / at its end)

Their folders lie beside this repository: ../sharan_camera, ../sharan_gallery. The version is the one in their Cargo.toml.
Built by shared/check.py, without the switches for tests; the rpm in the same container as server.py uses."""

import hashlib
import io
import json
import re
import subprocess
import sys
import tarfile
import time
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
OUT = HERE.parent / "build/package/rpms"
TARGET = "aarch64-unknown-linux-gnu"
# The Camera keeps a program in the background for some minutes after its use: after an update that would be the old one
SCRIPTS = {"camera": '%post\nif [ "$1" = 2 ]; then pkill -TERM -x sharan-camera || :; fi\n'}
ABOUT = {
    "camera": ("Camera", "Photos, videos and manual controls for Sailfish OS"),
    "gallery": ("Gallery", "Your photos by day and by album for Sailfish OS"),
}
SPEC = """%global debug_package %{{nil}}
%global __os_install_post %{{nil}}
%global _build_id_links none
%global _binary_payload w6.xzdio
AutoReqProv: no
Name:       {name}
Summary:    {summary}
Version:    {version}
Release:    1
License:    {license}
URL:        https://sailfish.bnblab.io/
Vendor:     Sharan
Packager:   Sharan (https://github.com/bdancer/sharan/issues)
Requires:   glibc >= 2.28, sailjail, libjpeg-turbo >= 3
{requires}
%description
Part of Sharan. It also works without it.
%install
cp -a /work/root/. %{{buildroot}}/
{scripts}%files
%defattr(-,root,root,-)
%dir /usr/share/licenses/{name}
{files}
"""


def notices(folder):
    """The licenses of everything that is built in, once each; a part without one stops the build."""
    meta = json.loads(
        subprocess.run(
            ["cargo", "metadata", "--format-version=1", "--locked", "--filter-platform", TARGET],
            cwd=folder,
            check=True,
            stdout=subprocess.PIPE,
        ).stdout
    )
    packages, nodes = {p["id"]: p for p in meta["packages"]}, {n["id"]: n for n in meta["resolve"]["nodes"]}
    todo, seen = [meta["resolve"]["root"]], set()
    while todo:
        if (i := todo.pop()) not in seen:
            seen.add(i)
            todo += [d["pkg"] for d in nodes[i]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
    texts, names = {}, set()
    for p in sorted((packages[i] for i in seen if packages[i]["source"]), key=lambda p: p["name"]):
        found = [
            f
            for f in sorted(Path(p["manifest_path"]).parent.iterdir())
            if f.is_file() and re.match(r"(?i)(licen[cs]e|copying|notice|copyright)", f.name)
        ]
        assert found, f"{p['name']} {p['version']} ({p['license']}) has no license file"
        names.add(p["license"])
        for f in found:
            texts.setdefault(f.read_text(encoding="utf-8", errors="replace").strip(), []).append(
                f"{p['name']} {p['version']} ({p['license']})"
            )
    for f in sorted((REPO / "shared/ui/assets").glob("LICENSE-*.txt")):
        texts.setdefault(f.read_text(encoding="utf-8").strip(), []).append(f.stem.split("-")[1])
    print("licenses of the parts:", ", ".join(sorted(names)))
    return ("\n\n" + "=" * 78 + "\n\n").join(
        "\n".join(sorted(set(who))) + "\n\n" + text for text, who in texts.items()
    ) + "\n"


def make(app):
    folder, name = REPO.parent / f"sharan_{app}", f"sharan-{app}"
    _title, summary = ABOUT[app]
    version = re.search(r'^version = "(.+)"', (folder / "Cargo.toml").read_text(encoding="utf-8"), re.MULTILINE)[1]
    # no --features: the switches for tests and the profiler are never in a package
    subprocess.run([sys.executable, REPO / "shared/check.py", "build", "--release", "--locked"], cwd=folder, check=True)
    # the same files as for an install by hand, with the places of a package
    moved = lambda f: re.sub(
        r"^#.*\n", "", (folder / "install" / f).read_text(encoding="utf-8"), flags=re.MULTILINE
    ).replace(f"/home/defaultuser/{app}/{app}", f"/usr/bin/sailjail -p {name}.desktop /usr/bin/{name}")
    root = {
        f"usr/bin/{name}": (folder / f"target/{TARGET}/release/{app}").read_bytes(),
        f"usr/share/applications/{name}.desktop": re.sub(
            r"^Icon=.*", f"Icon={name}", moved(f"{app}.desktop"), flags=re.MULTILINE
        ).encode(),
        f"etc/sailjail/permissions/{name}.profile": (folder / f"install/{name}.profile").read_bytes(),
        f"usr/share/licenses/{name}/LICENSES": (
            f"{name}\n\n"
            + (folder / "LICENSE").read_text(encoding="utf-8")
            + "\n"
            + "=" * 78
            + "\n\n"
            + notices(folder)
        ).encode(),
    }
    for f in (folder / "install").glob("*.service"):
        root[f"usr/share/dbus-1/services/{f.name}"] = moved(f.name).encode()
    for size in (108, 172):
        b = io.BytesIO()
        Image.open(REPO / f"site/{app}.png").convert("RGBA").resize((size, size), Image.LANCZOS).save(
            b, "PNG", optimize=True
        )
        root[f"usr/share/icons/hicolor/{size}x{size}/apps/{name}.png"] = b.getvalue()
    assert not any(b"/home/defaultuser" in d for n, d in root.items() if not n.startswith("usr/bin")), (
        "a place of an install by hand"
    )
    program = root[f"usr/bin/{name}"]
    assert str(Path.home()).encode() not in program, "the folders of this computer are in the program"
    # the libraries that it opens by name while it runs, of which rpm knows nothing: a phone without one says so at once.
    # Android's own (no number behind .so) belong to no package.
    opened = sorted({m[0].decode() for m in re.finditer(rb"lib[\w+-]+\.so(?:\.\d+)+", program)})
    print("libraries:", " ".join(opened))
    spec = SPEC.format(
        name=name,
        summary=summary,
        version=version,
        license="MIT AND Apache-2.0 AND BSD-2-Clause AND ISC AND Zlib AND Unicode-3.0 AND OFL-1.1",
        files="\n".join("/" + n for n in root),
        requires="\n".join(f"Requires:   {n}()(64bit)" for n in opened),
        scripts=SCRIPTS.get(app, ""),
    )
    rpm(name, version, spec, root)


def rpm(name, version, spec, root, executable=()):
    """Makes the rpm of the files in root (their place: their bytes) by spec, in the same container as server.py uses,
    into OUT; the files in /bin/ and those in executable can be run."""
    buf = io.BytesIO()
    with tarfile.open(fileobj=buf, mode="w") as tar:
        files = [(f"root/{n}", d, "/bin/" in n or n in executable) for n, d in root.items()]
        for n, data, runs in [("app.spec", spec.encode(), False), *files]:
            t = tarfile.TarInfo(n)
            t.size, t.mode, t.mtime = len(data), 0o755 if runs else 0o644, int(time.time())
            tar.addfile(t, io.BytesIO(data))
    command = (
        'mkdir -p /work/out && cd /work && tar x && rpmbuild -bb --quiet --target aarch64 --define "_topdir /work/rpm" --define "_rpmdir /work/out" --define "_buildhost localhost" '
        '--define "_build_name_fmt %{NAME}-%{VERSION}-%{RELEASE}.%{ARCH}.rpm" --define "_dbpath /work/db" app.spec >&2 && cat out/*.rpm'
    )
    data = subprocess.run(
        ["ssh", "cachyos", f"docker run --rm -i sharan-package sh -c '{command}'"],
        input=buf.getvalue(),
        check=True,
        stdout=subprocess.PIPE,
    ).stdout
    OUT.mkdir(parents=True, exist_ok=True)
    file = OUT / f"{name}-{version}-1.aarch64.rpm"
    file.write_bytes(data)
    print(f"{name} {version}-1 {len(data)} {hashlib.sha256(data).hexdigest()} {file.name}")
    return file


if __name__ == "__main__":
    OUT = next((Path(a) for a in sys.argv[1:] if a.endswith("/")), OUT)
    for a in [a for a in sys.argv[1:] if not a.endswith("/")] or ABOUT:
        make(a)
