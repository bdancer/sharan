# /// script
# dependencies = ["websockets"]
# ///
"""uv run narrow.py <address of the site, ending in /> <folder for pictures> [page ...]

Opens each page as a phone does (Chrome's phone emulation, four widths) and says what is wider than the screen or scrolls
sideways. It ends with the number of pages and widths where it found something, so 0 is good. The pictures are whole pages at 360 units."""

import asyncio
import base64
import json
import subprocess
import sys
import tempfile
import time
import urllib.request
from pathlib import Path

import websockets

CHROME = r"C:\Program Files\Google\Chrome\Application\chrome.exe"
AGENT = "Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Mobile Safari/537.36"
# what reaches beyond the screen, and what scrolls sideways inside the page
FIND = """(() => { const out = [document.documentElement.scrollWidth];
for (const e of document.querySelectorAll('body *')) { const r = e.getBoundingClientRect();
  if (e.scrollWidth > e.clientWidth + 1 && /auto|scroll/.test(getComputedStyle(e).overflowX)) out.push(e.tagName + ' scrolls sideways');
  if (r.width > 0 && (r.right > WIDTH + 0.5 || r.left < -0.5)) { let a = e, clipped = false;
    while ((a = a.parentElement) && a !== document.body) if (getComputedStyle(a).overflowX !== 'visible') clipped = true;
    if (!clipped) out.push(e.tagName + ' "' + (e.textContent || '').trim().slice(0, 40) + '" ' + Math.round(r.left) + '..' + Math.round(r.right)); } }
return JSON.stringify(out); })()"""


async def main(tab, base, out, pages):
    async with websockets.connect(tab, max_size=None) as ws:
        n = 0

        async def call(method, **params):
            nonlocal n
            n += 1
            await ws.send(json.dumps({"id": n, "method": method, "params": params}))
            while (answer := json.loads(await ws.recv())).get("id") != n:
                pass
            return answer.get("result", {})

        await call("Emulation.setTouchEmulationEnabled", enabled=True)
        await call("Emulation.setUserAgentOverride", userAgent=AGENT)
        bad = 0
        for page in pages or ["", "install.html", "nothing-here"]:
            for width in (280, 320, 344, 360, 387, 412, 480, 516, 600, 601, 700, 820, 900):
                await call(
                    "Emulation.setDeviceMetricsOverride",
                    width=width,
                    height=800,
                    deviceScaleFactor=2,
                    mobile=True,
                )
                await call("Page.navigate", url=base + page)
                await asyncio.sleep(2.5)
                found = await call("Runtime.evaluate", expression=FIND.replace("WIDTH", str(width)))
                found = json.loads(found["result"]["value"])
                bad += found[0] > width or len(found) > 1
                print(f"{page or 'index'} at {width}: the page is {found[0]} wide", *found[1:], sep="\n    ")
                if width == 360:
                    await call("Runtime.evaluate", expression="for (const i of document.images) i.loading = 'eager'")
                    await asyncio.sleep(1.5)
                    shot = await call("Page.captureScreenshot", format="png", captureBeyondViewport=True)
                    name = f"{(page or 'index').split('.')[0]}-{width}.png"
                    Path(out, name).write_bytes(base64.b64decode(shot["data"]))
        return bad


with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as profile:
    words = [CHROME, "--headless", "--disable-gpu", "--remote-debugging-port=9334", f"--user-data-dir={profile}"]
    chrome = subprocess.Popen([*words, "about:blank"], stderr=subprocess.DEVNULL)
    try:
        for _ in range(50):
            try:
                tabs = json.load(urllib.request.urlopen("http://127.0.0.1:9334/json"))
                break
            except OSError:
                time.sleep(0.2)
        tab = next(t for t in tabs if t["type"] == "page")["webSocketDebuggerUrl"]
        bad = asyncio.run(main(tab, sys.argv[1], sys.argv[2], sys.argv[3:]))
    finally:
        chrome.terminate()
raise SystemExit(bad)
