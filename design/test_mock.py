# /// script
# dependencies = ["playwright"]
# ///
"""Drives the mock with a real mouse in Chrome. Run: uv run test_mock.py [screenshot dir]"""

import sys
from pathlib import Path

from playwright.sync_api import sync_playwright

HERE = Path(__file__).parent
OUT = Path(sys.argv[1]) if len(sys.argv) > 1 else None

with sync_playwright() as pw:
    b = pw.chromium.launch(channel="chrome")
    p = b.new_page(viewport={"width": 1280, "height": 930})
    errors = []
    p.on("pageerror", lambda e: errors.append(str(e)))
    p.goto((HERE / "index.html").as_uri())
    box = p.locator("#screen").bounding_box()
    k = box["width"] / 387
    at = lambda x, y: (box["x"] + x * k, box["y"] + y * k)
    st = lambda: p.evaluate(
        "({view,under,pull,edit,page,recent:[...recent],cur,pages,dock,folders,notes:notes.length})"
    )

    def shot(name):
        if OUT:
            p.locator("#screen").screenshot(path=str(OUT / f"{name}.png"))

    def drag(x, y, X, Y, steps=10, hold=0, pause=0):
        p.mouse.move(*at(x, y))
        p.mouse.down()
        if pause:
            p.wait_for_timeout(pause)
        for i in range(1, steps + 1):
            p.mouse.move(*at(x + (X - x) * i / steps, y + (Y - y) * i / steps))
            p.wait_for_timeout(12)
        if hold:
            p.wait_for_timeout(hold)
        p.mouse.up()
        p.wait_for_timeout(520)

    def tap(x, y):
        p.mouse.click(*at(x, y))
        p.wait_for_timeout(520)

    p.wait_for_timeout(500)
    shot("lock")
    assert st()["view"] == "lock"
    drag(193, 780, 193, 400)
    assert st()["view"] == "home"
    shot("home")
    tap(236, 80)
    s = st()
    assert s["view"] == "app" and s["recent"] == ["gallery"], s
    shot("app")
    drag(193, 846, 193, 600)
    assert st()["view"] == "home"
    tap(236, 290)
    assert st()["recent"][0] == "settings"
    shot("settings")
    tap(100, 290)
    p.wait_for_timeout(200)
    assert p.locator(".win .pg").count() == 3
    shot("sub")
    drag(5, 430, 280, 430)
    assert p.locator(".win .pg").count() == 2
    drag(193, 846, 193, 540, hold=250)
    assert st()["view"] == "switcher"
    shot("switcher")
    drag(193, 480, 193, 200)
    s = st()
    assert s["recent"] == ["gallery"], s
    tap(193, 480)
    assert st()["view"] == "app"
    drag(330, 8, 330, 480)
    assert st()["pull"] == "cc"
    shot("cc")
    drag(193, 700, 193, 300)
    assert st()["pull"] is None
    drag(70, 8, 70, 480)
    assert st()["pull"] == "nc"
    shot("nc")
    drag(80, 260, 330, 260)
    assert st()["notes"] == 2
    drag(193, 846, 193, 500)
    assert st()["pull"] is None
    drag(193, 846, 193, 600)
    assert st()["view"] == "home"
    drag(193, 600, 193, 720)
    assert st()["under"] == "search"
    p.locator("#search input").fill("blue")
    shot("search")
    assert p.locator("#results .row").count() == 1
    p.keyboard.press("Escape")
    p.wait_for_timeout(400)
    assert st()["under"] is None
    tap(323, 290)
    assert st()["under"] == "folder"
    shot("folder")
    tap(193, 780)
    assert st()["under"] is None
    drag(330, 640, 60, 640)
    drag(330, 640, 60, 640)
    assert st()["page"] == 2
    shot("all")
    drag(60, 640, 330, 640)
    drag(60, 640, 330, 640)
    assert st()["page"] == 0
    drag(62, 80, 62, 80, steps=1, pause=600)
    shot("menu")  # hold an icon
    assert p.locator("#menu.on button").count() == 3
    tap(150, 138)
    assert st()["edit"]
    shot("edit")  # Edit home screen
    drag(62, 80, 330, 190, steps=25, hold=200)
    s = st()  # reorder or fold
    assert "calendar" not in s["pages"][0][:1], s
    drag(62, 80, 150, 81, steps=25, hold=450)
    s = st()  # drop on neighbour makes a folder
    assert len(s["folders"]) >= 2, s
    shot("folded")
    total = (
        sum(len(x) for x in s["pages"])
        + len(s["dock"])
        + sum(len(f["a"]) for f in s["folders"].values())
        - len(s["folders"])
    )
    assert total == 20, (total, s)  # no app lost or doubled
    tap(335, 15)
    assert not st()["edit"]
    for i in range(p.locator("#gest tr").count()):
        p.locator("#gest tr").nth(i).click()
        p.wait_for_function("!busy", timeout=9000)
        s = st()
        want = [
            ("view", "home"),
            ("view", "switcher"),
            ("view", "switcher"),
            ("view", "app"),
            ("view", "app"),
            ("pull", "nc"),
            ("pull", "cc"),
            ("under", "search"),
            ("view", "home"),
            ("page", len(s["pages"])),
            ("view", "home"),
        ][i]
        assert s[want[0]] == want[1], (i, want, s)
    if OUT:
        p.screenshot(path=str(OUT / "page.png"))
    assert not errors, errors
    print("ok")
    b.close()
