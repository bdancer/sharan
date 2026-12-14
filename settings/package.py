# /// script
# dependencies = ["pillow", "ziglang", "cargo-zigbuild"]
# ///
"""uv run package.py      puts the files of the Settings app into build/, as they lie on the phone

`uv run ../home/check.py package` takes them into the package of the home screen. The license texts come from ../phone/package/apps.py."""

import io
import json
import os
import re
import subprocess
import sys
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
SHARAN = HERE.parent
sys.path.insert(0, str(SHARAN / "phone/package"))
import apps

TARGET, NAME = "aarch64-unknown-linux-gnu", "sharan-settings"
version = re.search(r'^version = "(.+)"', (HERE / "Cargo.toml").read_text(encoding="utf-8"), re.MULTILINE)[1]
# check.py hides the folder above this repository's own files; shared/ is beside the repository, one further up
remap = f"target.{TARGET}.rustflags={json.dumps([f'--remap-path-prefix={HERE.parents[1]}=src'])}"
subprocess.run(
    [sys.executable, SHARAN / "shared/check.py", "build", "--release", "--locked", "--config", remap],
    cwd=HERE,
    check=True,
    # the page About shows the version of the package that the program comes in
    env=os.environ | {"SHARAN_VERSION": (SHARAN / "home/VERSION").read_text(encoding="utf-8").strip()},
)
text = lambda f: re.sub(r"^#.*\n", "", (HERE / "install" / f).read_text(encoding="utf-8"), flags=re.MULTILINE).encode()
licenses = (
    f"{NAME}\n\n"
    + (HERE.parent / "LICENSE").read_text(encoding="utf-8")
    + "\n"
    + "=" * 78
    + "\n\n"
    + apps.notices(HERE)
)
root = {
    f"usr/bin/{NAME}": (HERE / f"target/{TARGET}/release/settings").read_bytes(),
    f"usr/share/applications/{NAME}.desktop": text("settings.desktop"),
    f"etc/sailjail/permissions/{NAME}.profile": text("sharan-settings.profile"),
    "usr/share/licenses/sharan-home/Settings.txt": licenses.encode(),
}
for size in (108, 172):
    b = io.BytesIO()
    Image.open(HERE / "install/settings.png").convert("RGBA").resize((size, size), Image.LANCZOS).save(
        b, "PNG", optimize=True
    )
    root[f"usr/share/icons/hicolor/{size}x{size}/apps/{NAME}.png"] = b.getvalue()
assert not any(str(f).encode() in root[f"usr/bin/{NAME}"] for f in (Path.home(), HERE.parents[1])), (
    "the folders of this computer are in the program"
)
for n, data in root.items():
    (HERE / "build" / n).parent.mkdir(parents=True, exist_ok=True)
    (HERE / "build" / n).write_bytes(data)
print(f"Settings {version}: {sum(map(len, root.values()))} bytes in build/")
