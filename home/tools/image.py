# /// script
# dependencies = []
# ///
"""uv run tools/image.py      makes the image "sharan-home-build" on the Linux box (ssh cachyos), once for each version of the SDK.

It takes the public Sailfish SDK from releases.sailfishos.org: the cross compilers, the systems of the phone (aarch64) and of the emulator
(i486), and the emulator's software OpenGL. From GitHub come the headers of the open library Lipstick and {fmt}. All this stays in the
image: nothing of it goes into the repository or the package."""

import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent
SDK = "https://releases.sailfishos.org/sdk"
LIPSTICK, FMT = "0.37.6.2", "11.2.0"
EMULATOR = "5.1.0.11"
SCRIPT = f"""
set -e
mkdir -p "$HOME/sharan-home-image" && cd "$HOME/sharan-home-image" && mkdir -p dl
fetch() {{ [ -s "dl/$2" ] || {{ curl -fL --retry 3 -o "dl/$2.part" "$1/$2" && mv "dl/$2.part" "dl/$2"; }}; }}
for t in Tooling-i486 Target-i486 Target-aarch64; do fetch {SDK}/targets "Sailfish_OS-latest-Sailfish_SDK_$t.tar.7z"; done
fetch {SDK}/emulators "Sailfish_OS-{EMULATOR}-Sailfish_SDK_Emulator.7z"
unpack() {{ docker run --rm -i -v "$PWD/dl:/dl:ro" fedora:43 sh -c "dnf -y -q install 7zip >/dev/null 2>&1; 7z x -so '/dl/$1'"; }}
have() {{ docker image inspect "$1" >/dev/null 2>&1; }}
have sharan-home-tooling || unpack Sailfish_OS-latest-Sailfish_SDK_Tooling-i486.tar.7z | docker import --platform linux/386 - sharan-home-tooling
have sharan-home-i486 || unpack Sailfish_OS-latest-Sailfish_SDK_Target-i486.tar.7z | docker import --platform linux/386 - sharan-home-i486
have sharan-home-target || unpack Sailfish_OS-latest-Sailfish_SDK_Target-aarch64.tar.7z | docker import --platform linux/arm64 - sharan-home-target
# the OpenGL that needs no graphics card is only in the emulator's disk
[ -s gl/swrast_dri.so ] || {{ mkdir -p gl; docker run --rm --privileged -v "$PWD/dl:/dl:ro" -v "$PWD/gl:/gl" fedora:43 sh -c '
    dnf -y -q install 7zip qemu-img >/dev/null 2>&1; mkdir /e /m; cd /e; 7z x -y /dl/*Emulator.7z >/dev/null
    qemu-img convert -O raw sailfishos.vdi disk; mount -o loop,ro,offset=512 disk /m; cp /m/usr/lib/dri/swrast_dri.so /gl/'; }}
[ -d lipstick ] || git clone -q --depth 1 --branch {LIPSTICK} https://github.com/sailfishos/lipstick lipstick
[ -d fmt ] || git clone -q --depth 1 --branch {FMT} https://github.com/fmtlib/fmt fmt
cat > Dockerfile
DOCKER_BUILDKIT=0 docker build -t sharan-home-build .
"""

if __name__ == "__main__":
    command = ["ssh", "cachyos", "bash -c " + "'" + SCRIPT.replace("'", "'\\''") + "'"]
    sys.exit(subprocess.run(command, check=False, input=(HERE / "Dockerfile").read_bytes()).returncode)
