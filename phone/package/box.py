"""The Linux box (ssh name cachyos) runs the containers, and the release is signed and published there: the packages never
travel to another computer and back. On the box itself a command runs right there; from any other computer over ssh."""

import platform
import subprocess

IMAGE = "sharan-package"
ON_BOX = platform.node() == "cachyos64"


def box(command):
    """The command line that runs this shell command on the box"""
    return ["sh", "-c", command] if ON_BOX else ["ssh", "cachyos", command]


def container():
    subprocess.run(
        box(f"docker build -q -t {IMAGE} - 2> /dev/null"),
        input=b"FROM debian:trixie\nRUN apt-get update -qq && apt-get install -y --no-install-recommends -qq rpm cpio createrepo-c > /dev/null\n",
        check=True,
        stdout=subprocess.DEVNULL,
    )


def quoted(text):
    return "'" + text.replace("'", "'\\''") + "'"
