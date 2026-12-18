# /// script
# dependencies = ["pillow", "ziglang", "cargo-zigbuild"]
# ///
"""uv run raze.py [folder/]     makes sharan-raze-<version>.aarch64.rpm in build/package/rpms, or in the folder

Raze for Sailfish OS with the game launcher. The launcher lies beside this repository (../sharan_games) and is built here
by shared/check.py; Raze is built on ssh cachyos by ~/src/raze/sailfish/build.py, which puts it into
~/build/raze-sailfish/stage. Its license texts come from ~/src/raze and from the image it is built in. No game files
are in the package: the games' own files go into ~/games on the phone."""

import io
import re
import subprocess
import sys
import tarfile
from pathlib import Path

import apps
from PIL import Image

NAME, VERSION = "sharan-raze", "0.1.0"
FOLDER = apps.REPO.parent / "sharan_games"
STAGE = "build/raze-sailfish/stage"
IMAGE = "raze-sailfish-build"
PORT = "https://github.com/bdancer/raze"
LAUNCHER = "https://github.com/bdancer/sharan_games"
# what SDL2, OpenAL Soft and ZMusic open by name while Raze runs: the window, OpenGL ES, the sound, music files
OPENED = [
    "libwayland-client.so.0",
    "libwayland-egl.so.1",
    "libwayland-cursor.so.0",
    "libxkbcommon.so.0",
    "libEGL.so.1",
    "libGLESv2.so.2",
    "libpulse.so.0",
    "libdbus-1.so.3",
    "libmpg123.so.0",
    "libsndfile.so.1",
]
# license texts: their places in the build image (Raze's source at /src) and what they are about
RAZE = "/src"
ZMUSIC, OPENAL, SDL = "/deps/ZMusic-1.1.14", "/deps/openal-soft-1.24.3", "/deps/SDL2-2.30.10"
# whole files; (file, marker): from the marker to its end; (file, None): its first comment
PARTS = {
    "Raze: the code outside the Build engine and the games' scripts (GPL-2.0-or-later, some GPL-3.0-or-later)": [
        f"{RAZE}/wadsrc/static/zscript/zscript_license.txt"
    ],
    "Raze: Tabler icons in raze.pk3's touch controls": [f"{RAZE}/wadsrc/static/touch/LICENSE-Tabler.txt"],
    "Raze: Inter letters in raze.pk3's touch controls": [f"{RAZE}/wadsrc/static/touch/LICENSE-Inter.txt"],
    "Raze: ZWidget": [f"{RAZE}/libraries/ZWidget/LICENSE.md", f"{RAZE}/libraries/ZWidget/src/core/picopng/LICENSE.txt"],
    "Raze: libwebp": [f"{RAZE}/libraries/webp/COPYING", f"{RAZE}/libraries/webp/PATENTS"],
    "Raze: bzip2": [f"{RAZE}/libraries/bzip2/LICENSE"],
    "Raze: Discord RPC": [f"{RAZE}/libraries/discordrpc/LICENSE"],
    "Raze: libsmackerdec (LGPL-2.1-or-later)": [f"{RAZE}/source/common/thirdparty/libsmackerdec/COPYING"],
    "Raze: SFMT": [f"{RAZE}/source/common/thirdparty/sfmt/LICENSE.txt"],
    "Raze: utf8proc": [f"{RAZE}/source/common/thirdparty/utf8proc/LICENSE.md"],
    "Raze: libtess2": [(f"{RAZE}/libraries/libtess/Source/tess.c", None)],
    "Raze: LZMA SDK": [(f"{RAZE}/libraries/lzma/C/7zTypes.h", None)],
    "Raze and ZMusic: miniz": [
        (f"{RAZE}/libraries/miniz/miniz.c", "This is free and unencumbered software"),
        (f"{RAZE}/libraries/miniz/miniz.c", "Copyright 2013-2014 RAD Game Tools"),
    ],
    "Raze: RapidJSON": [(f"{RAZE}/source/common/thirdparty/rapidjson/rapidjson.h", None)],
    "Raze: earcut.hpp": [(f"{RAZE}/source/common/thirdparty/earcut.hpp", None)],
    "Raze: CTPL": [(f"{RAZE}/source/common/thirdparty/ctpl.h", None)],
    "Raze: stb_sprintf": [(f"{RAZE}/source/common/thirdparty/stb/stb_sprintf.h", "This software is available under 2")],
    "Raze: base64": [(f"{RAZE}/source/common/thirdparty/base64.cpp", None)],
    "Raze: MD5": [(f"{RAZE}/source/common/thirdparty/md5.cpp", None)],
    "Raze: MD4": [(f"{RAZE}/source/thirdparty/src/md4.cpp", "Copyright (C) 1990-2, RSA Data Security")],
    "Raze: strnatcmp": [(f"{RAZE}/source/common/thirdparty/strnatcmp.c", None)],
    "Raze: SuperFastHash": [(f"{RAZE}/source/common/thirdparty/superfasthash.cpp", "By Paul Hsieh")],
    "Raze: ReplayGain analysis (LGPL-2.1-or-later)": [(f"{RAZE}/source/common/thirdparty/gain_analysis.cpp", None)],
    "Raze: debugbreak": [(f"{RAZE}/source/thirdparty/include/debugbreak.h", None)],
    "lib/libSDL2-2.0.so.0: SDL 2.30.10 with Sailfish OS's wl_shell patch": [
        f"{SDL}/LICENSE.txt",
        f"{SDL}/src/hidapi/LICENSE.txt",
        f"{SDL}/src/hidapi/LICENSE-bsd.txt",
        f"{SDL}/src/video/yuv2rgb/LICENSE",
    ],
    "lib/libopenal.so.1: OpenAL Soft 1.24.3 (LGPL-2.0-or-later, see LGPL-2.0.txt), its parts": [
        f"{OPENAL}/BSD-3Clause",
        f"{OPENAL}/LICENSE-pffft",
        f"{OPENAL}/fmt-11.1.1/LICENSE",
    ],
    "lib/libzmusiclite.so.1: ZMusic Lite 1.1.14 (LGPL-2.1, see LGPL-2.1.txt), with FluidSynth, DUMB, Game_Music_Emu, "
    "libxmp and miniz": [
        f"{ZMUSIC}/licenses/zmusic.txt",
        f"{ZMUSIC}/licenses/legal.txt",
        f"{ZMUSIC}/licenses/bsd.txt",
        f"{ZMUSIC}/licenses/dumb.txt",
        f"{ZMUSIC}/thirdparty/game-music-emu/license.txt",
        (f"{ZMUSIC}/thirdparty/libxmp/src/control.c", None),
    ],
    "lib/libatomic.so.1: GCC's libatomic (GPL-3.0-or-later, see GPL-3.0.txt, with the GCC Runtime Library Exception)": [
        "/usr/share/licenses/libgcc/COPYING.RUNTIME"
    ],
}
WHOLE = {
    "GPL-2.0.txt": f"{RAZE}/package/common/gpl-2.0.txt",
    "GPL-3.0.txt": f"{ZMUSIC}/licenses/gplv3.txt",
    "LGPL-2.1.txt": f"{ZMUSIC}/licenses/lgplv21.txt",
    "LGPL-2.0.txt": f"{OPENAL}/COPYING",
    "BUILDLIC.TXT": f"{RAZE}/package/common/buildlic.txt",
}
LINE = "\n\n" + "=" * 78 + "\n\n"


def cachyos(command, data=None):
    return subprocess.run(["ssh", "cachyos", command], input=data, check=True, stdout=subprocess.PIPE).stdout


def first_comment(text):
    """The comment a file begins with: /* ... */ or // lines."""
    lines = text.lstrip().splitlines()
    if lines[0].startswith("/*"):
        end = next(i for i, x in enumerate(lines) if "*/" in x)
        return "\n".join(lines[: end + 1])
    return "\n".join(x for x in lines[: next(i for i, x in enumerate(lines) if not x.startswith("//"))])


def licenses(files, describe):
    """The texts for /usr/share/licenses/sharan-raze: of Raze and of what is built into it and beside it."""
    text = lambda p: files[p.lstrip("/")].decode("utf-8", errors="replace").strip()
    parts = []
    for who, places in PARTS.items():
        texts = []
        for p in places:
            if isinstance(p, str):
                texts.append(text(p))
            elif p[1] is None:
                texts.append(first_comment(text(p[0])))
            else:
                texts.append(text(p[0])[text(p[0]).rindex(p[1]) :].split("*/")[0].strip())
        assert all(t.strip() for t in texts), f"{who}: a license text is empty"
        parts.append(who + "\n\n" + "\n\n".join(texts))
    out = {name: text(p) + "\n" for name, p in WHOLE.items()}
    out["NOTICES"] = LINE.join(parts) + "\n"
    out["sharan-raze-launcher"] = (
        f"The launcher, /usr/bin/sharan-raze ({LAUNCHER})\n\n"
        + (FOLDER / "LICENSE").read_text(encoding="utf-8").strip()
        + LINE
        + apps.notices(FOLDER)
    )
    out["soundfonts-raze.sf2"] = """soundfonts/raze.sf2, Raze's default soundfont for MIDI music

It came with Raze's source (soundfont/raze.sf2) without a license of its own. Raze took it from "SC-55 Presets"
(https://www.vogons.org/viewtopic.php?f=9&t=45600); the file names itself "Sound Canvas Pure.sf2" and says
"Copyright 1996 Roland Corporation U.S.". It is the same file that Raze's own releases carry.
"""
    out["README"] = f"""sharan-raze: Raze for Sailfish OS, with touch controls and a game launcher

Raze {describe} (the source of Raze by the ZDoom team, with its port to Sailfish OS), in /usr/libexec/sharan-raze.
Its source is at {PORT}, branch sailfish, commit {describe.rsplit("-g", 1)[-1]}; sailfish/Dockerfile there names the
sources of the libraries in lib/ (SDL2, OpenAL Soft, ZMusic) and builds them; lib/libatomic.so.1 is GCC 13's, from
the Sailfish SDK's cross compiler (GCC 13.4, https://gcc.gnu.org). Raze's own code is under the GNU
General Public License (GPL-2.0.txt, GPL-3.0.txt). The Build engine's code in it is under Ken Silverman's Build license:

    // "Build Engine & Tools" Copyright (c) 1993-1997 Ken Silverman
    // Ken Silverman's official web site: "http://www.advsys.net/ken"
    // See the included license file "BUILDLIC.TXT" for license info.

lib/libopenal.so.1 (OpenAL Soft, LGPL-2.0.txt) and lib/libzmusiclite.so.1 (ZMusic Lite, LGPL-2.1.txt) can be replaced
by other builds of the same libraries. Their source: https://github.com/kcat/openal-soft (tag 1.24.3) and
https://github.com/ZDoom/ZMusic (tag 1.1.14). On request, for three years from this package's release, the
complete corresponding source of everything in this package under the GPL or the LGPL is available as well, for no
more than the cost of sending it: https://github.com/bdancer/sharan/issues.

The launcher, /usr/bin/sharan-raze, is under the MIT License: sharan-raze-launcher, with the licenses of its parts.
Its source is at {LAUNCHER}.

NOTICES has the licenses of the parts of Raze and of the libraries in lib/; soundfonts-raze.sf2 tells where the
soundfont comes from.

No game files come with this package. It is an independent project, not made or supported by the maker of Sailfish OS.
"""
    return out


def main():
    # the launcher, built as for the camera and the gallery
    subprocess.run(
        [sys.executable, apps.REPO / "shared/check.py", "build", "--release", "--locked"], cwd=FOLDER, check=True
    )
    launcher = (FOLDER / f"target/{apps.TARGET}/release/sharan-games").read_bytes()
    assert str(Path.home()).encode() not in launcher, "the folders of this computer are in the program"
    # Raze's source must be the commit that was built, with nothing changed beside it
    assert not cachyos("git -C src/raze status --porcelain --untracked-files=no").strip(), "~/src/raze has changes"
    describe = cachyos("git -C src/raze describe --tags").decode().strip()
    names = ["raze", "raze.pk3", "run.sh", "raze.ini", "soundfonts/raze.sf2", "lib"]
    with tarfile.open(fileobj=io.BytesIO(cachyos(f"tar c -C {STAGE} {' '.join(names)}"))) as tar:
        stage = {m.name: tar.extractfile(m).read() for m in tar if m.isfile()}
    assert describe.encode() in stage["raze"], f"the staged Raze is not {describe}: run sailfish/build.py"
    bundled = {Path(n).name for n in stage if n.startswith("lib/")}
    # the libraries asked for by name, with the newest versions of their symbols; the launcher comes in on stdin
    elves = " ".join(f"/s/{n}" for n in stage if n == "raze" or n.startswith("lib/"))
    readelf = f"/opt/cross/bin/aarch64-meego-linux-gnu-readelf -d -V /tmp/launcher {elves}"
    found = cachyos(
        f"docker run --rm -i -v $HOME/{STAGE}:/s:ro {IMAGE} sh -c 'cat > /tmp/launcher && {readelf}'", launcher
    ).decode()
    needed = set(re.findall(r"\(NEEDED\).*\[(.+)\]", found)) - bundled
    newest = {}
    for lib, block in re.findall(r"Version: \d+\s+File: (\S+)\s+Cnt: \d+\n((?:\s+0x\w+:\s+Name: .*\n)+)", found):
        for tag, number in re.findall(r"Name: ([A-Z]+)_([\d.]+)", block):
            v = tuple(map(int, number.split(".")))
            newest[lib, tag] = max(newest.get((lib, tag), v), v)
    versions = sorted(f"{lib}({tag}_{'.'.join(map(str, v))})" for (lib, tag), v in newest.items() if lib not in bundled)
    everything = launcher + b"".join(stage.values())
    missing = [n for n in OPENED if n.encode() not in everything]
    assert not missing, f"no longer opened by name: {missing}"
    opened = {m[0].decode() for m in re.finditer(rb"lib[\w+-]+\.so(?:\.\d+)+", launcher)}
    requires = sorted(needed | set(OPENED) | opened) + versions
    print("requires:", " ".join(requires))
    # the licenses of the parts, from Raze's source and the build image
    places = sorted({p if isinstance(p, str) else p[0] for v in PARTS.values() for p in v} | set(WHOLE.values()))
    with tarfile.open(
        fileobj=io.BytesIO(
            cachyos(f"docker run --rm -v $HOME/src/raze:/src:ro {IMAGE} tar c --dereference {' '.join(places)}")
        )
    ) as tar:
        files = {m.name: tar.extractfile(m).read() for m in tar if m.isfile()}
    desktop = (FOLDER / "install/raze.desktop").read_text(encoding="utf-8")
    desktop = re.sub(r"^X-Sharan-Replaces=.*\n", "", desktop, flags=re.MULTILINE)
    desktop = re.sub(r"^Icon=.*", f"Icon={NAME}", desktop, flags=re.MULTILINE)
    desktop = re.sub(r"^Exec=.*", f"Exec=/usr/bin/{NAME}", desktop, flags=re.MULTILINE)
    root = {f"usr/bin/{NAME}": launcher}
    root |= {f"usr/libexec/{NAME}/{n}": d for n, d in stage.items()}
    root[f"usr/share/applications/{NAME}.desktop"] = desktop.encode()
    for size in (108, 172):
        b = io.BytesIO()
        Image.open(FOLDER / "install/raze.png").convert("RGBA").resize((size, size), Image.LANCZOS).save(
            b, "PNG", optimize=True
        )
        root[f"usr/share/icons/hicolor/{size}x{size}/apps/{NAME}.png"] = b.getvalue()
    root |= {f"usr/share/licenses/{NAME}/{n}": t.encode() for n, t in licenses(files, describe).items()}
    binary = lambda n: n.startswith("usr/bin/") or n.endswith(("/raze", ".so.0", ".so.1", ".pk3", ".sf2"))
    assert not any(b"/home/defaultuser" in d for n, d in root.items() if not binary(n)), "a place of an install by hand"
    spec = f"""%global debug_package %{{nil}}
%global __os_install_post %{{nil}}
%global _build_id_links none
%global _binary_payload w6.xzdio
AutoReqProv: no
Name:       {NAME}
Summary:    Build engine games for Sailfish OS: Duke Nukem 3D, Blood, Redneck Rampage, Shadow Warrior and more, with touch controls
Version:    {VERSION}
Release:    1
License:    GPL-3.0-or-later AND GPL-2.0-or-later AND LicenseRef-BUILDLIC AND LGPL-2.1-or-later AND LGPL-2.0-or-later AND Zlib AND MIT AND BSD-2-Clause AND BSD-3-Clause AND ISC AND Apache-2.0 AND Unicode-3.0 AND SGI-B-2.0 AND OFL-1.1 AND GPL-3.0-or-later WITH GCC-exception-3.1
URL:        https://sailfish.bnblab.io/
Vendor:     Sharan
Packager:   Sharan (https://github.com/bdancer/sharan/issues)
Requires:   glibc >= 2.38, libjpeg-turbo >= 3
{chr(10).join(f"Requires:   {n}(64bit)" if "(" in n else f"Requires:   {n}()(64bit)" for n in requires)}
%description
Raze, the Build engine games' port by the ZDoom team, built for Sailfish OS with touch controls, and a launcher that
puts your games from ~/games on a shelf. No game files come with it.
Raze {describe}: {PORT}, branch sailfish. The launcher: {LAUNCHER}.
Part of Sharan. It also works without it.
%install
cp -a /work/root/. %{{buildroot}}/
%files
%defattr(-,root,root,-)
/usr/bin/{NAME}
/usr/libexec/{NAME}
/usr/share/applications/{NAME}.desktop
/usr/share/icons/hicolor/108x108/apps/{NAME}.png
/usr/share/icons/hicolor/172x172/apps/{NAME}.png
/usr/share/licenses/{NAME}
"""
    runs = {f"usr/libexec/{NAME}/{n}" for n in stage if n in ("raze", "run.sh") or n.startswith("lib/")}
    apps.rpm(NAME, VERSION, spec, root, runs)


if __name__ == "__main__":
    apps.OUT = next((Path(a) for a in sys.argv[1:] if a.endswith("/")), apps.OUT)
    main()
