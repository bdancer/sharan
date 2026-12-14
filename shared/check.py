# /// script
# dependencies = ["ziglang", "cargo-zigbuild"]
# ///
"""Every check before a step counts as done: uv run check.py

Formatter, static analysis for the phone and for this computer, licenses and known security problems, the tests on
the phone (ssh jolla; --no-phone leaves them out, --emulated runs them in the image sharan-arm64 on ssh cachyos: a
Debian with qemu-user-static, libc and EGL for arm64), and the release build for the phone.
Other uses: uv run check.py build [cargo arguments] builds for the phone only.
It works on the folder it is started in: the camera and the gallery use it too, as uv run ../sharan/shared/check.py
"""

import json
import os
import subprocess
import sys
from pathlib import Path

import ziglang

ROOT = Path.cwd()
TARGET = "aarch64-unknown-linux-gnu"
GLIBC = "2.28"  # the phone has 2.41
# the program must not tell where it was built: the folders of this computer are in its messages otherwise
REMAP = json.dumps([f"--remap-path-prefix={Path.home()}=~", f"--remap-path-prefix={ROOT.parent}=src"])
ZIG = ["cargo", "zigbuild", "--config", f"target.{TARGET}.rustflags={REMAP}", "--target", f"{TARGET}.{GLIBC}"]
ENV = os.environ | {
    "CARGO_ZIGBUILD_ZIG_PATH": str(Path(ziglang.__file__).with_name("zig.exe" if os.name == "nt" else "zig"))
}


def run(*command, **more):
    print("$", *command, flush=True)
    done = subprocess.run(command, check=False, cwd=ROOT, env=ENV, **more)
    if done.returncode:
        sys.exit(f"FAILED: {' '.join(map(str, command))}")
    return done


def tests(emulated):
    """Builds the tests for the phone and runs each program there, in ~/camera/tests."""
    out = run(*ZIG, "--workspace", "--tests", "--message-format=json", stdout=subprocess.PIPE).stdout
    programs = [
        m
        for line in out.splitlines()
        if line.startswith(b"{") and (m := json.loads(line)).get("executable") and m["profile"]["test"]
    ]
    for m in programs:
        name = f"{m['target']['name']}-{m['target']['kind'][0]}"
        there = f"camera/tests/{name}"
        with open(m["executable"], "rb") as f:
            if emulated:
                run(
                    "ssh",
                    "cachyos",
                    "docker run --rm -i --entrypoint sh sharan-arm64 -c 'cd /tmp && cat > t && chmod +x t && exec qemu-aarch64-static ./t -q'",
                    stdin=f,
                )
            else:
                run(
                    "ssh",
                    "jolla",
                    # the program does not stay on the phone
                    f"mkdir -p camera/tests && cat > {there} && chmod +x {there} && ./{there} -q; r=$?; rm -f {there}; exit $r",
                    stdin=f,
                )


if sys.argv[1:2] == ["build"]:
    run(*ZIG, *sys.argv[2:])
    sys.exit()
run("cargo", "fmt", "--all", "--check")
# here only what is not bound to Linux
for where in [["--workspace", "--target", TARGET]] + [["-p", "ui", "-p", "library"]] * (ROOT / "ui").exists():
    run("cargo", "clippy", *where, "--all-targets", "--all-features", "--", "-D", "warnings")
run("cargo", "deny", "--log-level", "error", "check")
if "--no-phone" not in sys.argv:
    tests("--emulated" in sys.argv)
run(*ZIG, "--release", "--workspace")
print("all checks passed")
