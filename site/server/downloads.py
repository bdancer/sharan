#!/usr/bin/env python3
"""downloads.py <log of the web server> <downloads.json>     how often each of our packages was downloaded, for the page

Runs on the server every five minutes (see downloads.cron). Builds for one phone are under device/<phone>/. The log has only our packages in it, and nothing about who
took them: see caddy.conf. A download counts once: whole, or the first piece of one that comes in pieces."""

import json
import re
import sys
from collections import Counter

PROGRAMS = (
    "sharan",
    "sharan-browser",
    "sharan-browser-miami",
    "sharan-camera",
    "sharan-gallery",
    "sharan-settings",
    "sharan-home",
    "raze",
)


def count(lines):
    sums = Counter()
    for line in lines:
        try:
            r = json.loads(line)
        except ValueError:  # the last line while it is written
            continue
        name = re.fullmatch(r"/(?:device/[a-z0-9]+/)?([a-z-]+?)(-\d[^/]*)?\.rpm", r["request"]["uri"].split("?")[0])
        piece = "".join(r.get("resp_headers", {}).get("Content-Range", []))
        if (
            name
            and name[1] in PROGRAMS
            and r["request"]["method"] == "GET"
            and (r["status"] == 200 or r["status"] == 206 and piece.startswith("bytes 0-"))
        ):
            sums[name[1]] += 1
    return {p: sums[p] for p in PROGRAMS}


def test():
    line = lambda uri, status=200, method="GET", **h: json.dumps(
        {"request": {"method": method, "uri": uri}, "status": status, "resp_headers": h}
    )
    assert count(
        [
            line("/sharan.rpm"),
            line("/sharan-0.1.13-1.aarch64.rpm"),
            line("/sharan-camera.rpm?x"),
            line("/sharan.rpm", 304),
            line("/sharan.rpm", 200, "HEAD"),
            line("/sharan-browser.rpm", 206, **{"Content-Range": ["bytes 0-9/99"]}),
            line("/sharan-browser.rpm", 206, **{"Content-Range": ["bytes 10-98/99"]}),
            line("/device/miami/sharan-browser-miami-0.1.22-1.aarch64.rpm"),
            line("/other.rpm"),
            '{"req',
        ]
    ) == {
        "sharan": 2,
        "sharan-browser": 1,
        "sharan-browser-miami": 1,
        "sharan-camera": 1,
        "sharan-gallery": 0,
        "sharan-settings": 0,
        "sharan-home": 0,
    }


if __name__ == "__main__":
    test()
    with open(sys.argv[1], encoding="utf-8") as f:
        now = json.dumps(count(f))
    with open(sys.argv[2], "w", encoding="utf-8") as f:
        f.write(now)
