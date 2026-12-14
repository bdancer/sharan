"""Make a test copy of the phone's lipstick that loads its QML from the home folder instead of /usr/share."""

import sys
from pathlib import Path

src, dst = sys.argv[1:3]
OLD, NEW = "/usr/share/lipstick-jolla-home-qt5/", "/home/defaultuser/phone-home/ui"
NEW = NEW + "/" * (len(OLD) - len(NEW))
d = Path(src).read_bytes()
n = 0
for enc in ("latin1", "utf-16le"):
    n += d.count(OLD.encode(enc))
    d = d.replace(OLD.encode(enc), NEW.encode(enc))
assert n, "path not found"
Path(dst).write_bytes(d)
print(n, NEW)
