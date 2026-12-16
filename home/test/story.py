"""What a person does with the home screen, step by step, with a picture after most steps. See phone.py. All names are made up."""

import sys
import time


def tell(p, out, say, finding):

    def shot(name):
        if not p.test.shot(str(out / f"{name}.png"), timeout=60):
            finding("interface", f"no picture {name}")

    def check(what, words, want="true", seconds=3):
        end = time.time() + seconds
        while (got := p.ask(words)) != want and time.time() < end:
            time.sleep(0.1)
        if got != want:
            finding("interface", f"{what}: {words} is {got}, not {want}")

    def reads(words):
        end = time.time() + 4
        while not str(p.test.where(words)):
            if time.time() > end:
                return finding("interface", f"nothing says {words!r}")
            time.sleep(0.1)

    def part(tell_it):
        """One chapter: what goes wrong in it is said, and the next one begins at the home screen"""
        try:
            tell_it()
        except Exception as e:
            shot("lost-" + tell_it.__name__)
            finding("interface", f"{tell_it.__name__}: {type(e).__name__}: {e}")
            if p.program.poll() is not None:
                raise
        p.ask("shade.hide(true)")
        p.ask("lock.asking = false")
        p.ask("goHome()")
        p.ask("home.reset()")
        time.sleep(0.4)

    def home():
        time.sleep(1.5)
        check("starts at home", "homeShown && home.page === 0")
        shot("home")
        # an app of ours has two names: the short one is for the home screen, see X-Sharan-Name
        check(
            "our app under its short name",
            "home.keys.map(function (k) { return home.nameOf(home.apps[k]) }).filter(function (n) { return /Settings/.test(n) }).join()",
            "Settings,Settings",
        )
        p.swipe(0.8, 0.5, 0.2, 0.5, 400)
        shot("home-next")
        check("swiped to the next page", "home.page", "1")
        p.swipe(0.2, 0.5, 0.8, 0.5, 150)
        check("and back", "home.page", "0")
        x, y = map(float, str(p.test.where("Calculator")).split())
        p.swipe(x, y, x, y - 0.02, 120)
        check("a finger that goes on starts no app", "windows.starting === '' && homeShown")
        p.swipe(0.8, 0.5, 0.2, 0.5, 150)
        p.swipe(0.15, 0.93, 0.15, 0.6, 160)
        check("a swipe up from the dock starts no app", "windows.starting === '' && homeShown")
        check("and is a step back", "home.page", "0")
        p.swipe(0.8, 0.5, 0.2, 0.5, 150)
        p.swipe(0.3, 0.5, 0.7, 0.5, 150, wait_for=0)
        begin, last, still = time.time(), "", 0
        while still < 5 and time.time() < begin + 3:
            now = str(p.test.where("Calculator"))
            last, still = now, still + 1 if now and now == last else 0
            time.sleep(0.01)
        say(f"after a swipe the page stood still within {(time.time() - begin) * 1000:.0f} ms")
        p.press("Search")
        shot("search")
        check("search", "home.searching")

    def slow():
        p.ask(
            "home.launch({ title: 'Slow', filePath: '/x/slow.desktop', iconId: '/usr/share/icons/hicolor/86x86/apps/sharan-browser.png#serial=1',"
            " readValue: function () { return '' }, launchApplication: function () {} }, home)"
        )
        time.sleep(1.5)
        shot("slow")
        p.client("Allow Slow to use the camera?", category="dialog", answer=1500, life=4500)
        check("the question is above it", "!!dialogs.front", seconds=8)
        check("answered", "!dialogs.front", seconds=2.4)
        time.sleep(1.2)
        shot("slow-answered")
        p.ask("windows.starting = ''")

    def menu():
        p.press("Calculator", hold=900)
        shot("menu")
        check("menu of an app", "home.menuKey !== ''")

    def folder():
        p.ask("home.layout.folders['folder:1'] = { name: 'Tools', apps: home.keys.slice(0, 5) }")
        p.ask("home.openFolder = Object.keys(home.layout.folders)[0]")
        time.sleep(0.6)
        shot("folder")

    def apps():
        p.press("Notes")
        check("the app's window", "windows.list.count", "1", 10)
        time.sleep(0.8)
        shot("app")
        check("in front", "!!windows.frame && windows.frame.path.split('/').pop()", "jolla-notes.desktop")
        p.tap(0.5, 0.5)
        p.home()
        check("home by a swipe", "homeShown")
        for n, (title, color, cover) in enumerate((("Atlas", "#1a1b26", "cover"), ("Trains", "#3b2f4a", "late-cover"))):
            p.client(title, color=color, **{cover: 1})
            check("another window", "windows.list.count", str(n + 2), 10)
            covers = "[].filter.call(windows.frame.window.children, function (c) { return c.title === '_CoverWindow' })"
            check(
                "its cover is there, and not to be seen",
                f"{covers}.map(function (c) {{ return c.visible }}).join()",
                "false",
                6,
            )
            time.sleep(0.4)
        # up, and a pause: the cards
        p.swipe(0.5, 0.995, 0.5, 0.6, 300, hold=500, wait_for=0.9)
        shot("cards")
        check("cards", "home.cardsOpen")
        p.swipe(0.5, 0.5, 0.5, 0.05, 150, wait_for=1.2)
        check("a card swiped up closes its window", "windows.list.count", "2", 6)
        p.swipe(0.3, 0.5, 0.9, 0.5, 200)
        shot("cards-next")
        p.tap(0.5, 0.5, wait_for=1)
        check("a card opens its app", "!!windows.frame")
        p.home()

    def closing():
        """Windows go in every way a program can end, and the home screen stays: it holds every other app's window. The programs are
        Qt ones and ones of another kind, as a browser is (xdg.py); "Radio" is one app of which two programs run at a time."""
        base = [int(p.ask("windows.list.count"))]  # what the chapters before have left open
        qt = lambda **options: p.client("Radio", **options)
        other = lambda *options: p.foreign("test-radio", *options)
        front = "windows.front === windows.list.get(0).windowId"

        def count(n, what, seconds=10):
            try:
                check(what, "windows.list.count", str(base[0] + n), seconds)
            except Exception:
                time.sleep(1)  # a home screen that fell does not answer: alive() says so
                if p.program.poll() is None:
                    raise

        def alive(what):
            if p.program.poll() is None:
                return
            finding("interface", f"the home screen ended with {p.program.returncode}: {what}")
            say(p.said().rpartition("sharan-home fell")[2][:6000])
            p.again()  # what comes after it is still worth knowing
            base[0] = 0

        def two(what, first, second, between=lambda: None, end=True, settle=0.6, comes=True):
            """Two programs of one app, and the one in front goes"""
            behind = first()
            count(1, f"{what}: a program of the app")
            ahead = second()
            count(2, f"{what}: a second one")
            between()
            if end:
                time.sleep(settle)
                ahead.kill()
            count(1, f"{what}: the one in front ends")
            alive(what)
            if comes:
                check(f"{what}: the other one comes to the front", front)
            time.sleep(0.6)
            behind.kill()
            count(0, f"{what}: and ends too")
            alive(what + ", the last one")

        two("left by itself", qt, lambda: qt(life=2000), end=False)
        two("killed", qt, qt)
        two("killed as a card", qt, qt, lambda: p.swipe(0.5, 0.995, 0.5, 0.6, 300, hold=500, wait_for=0.9), comes=False)
        p.ask("home.reset()")
        kinds = (("Qt", qt), ("another kind", other))[: 2 if p.foreigner else 1]
        if p.foreigner:
            two("another kind, killed", other, other)
            two("another kind, gone at once", other, lambda: other("--life", "1500"), end=False)
            two("another kind, tidy", other, lambda: other("--life", "1500", "--tidy"), end=False)
            two("another kind behind", other, qt)
            two("another kind in front", qt, other)
            two("with something copied", other, lambda: other("--copied"))
        # while the keyboard is open the window in front is smaller, and is told so
        board = p.client("keyboard", category="overlay")
        check("a keyboard", "keyboard > 0", seconds=8)
        if p.foreigner:
            two("with the keyboard open", other, other)  # this one made the home screen fall: see Windows.qml, drop()
        two("with the keyboard open, Qt", qt, qt)
        for kind, make in kinds:
            alone = make()
            count(1, f"{kind}: alone above the keyboard")
            time.sleep(0.6)
            alone.kill()
            count(0, f"{kind}: killed above the keyboard")
            alive(f"{kind}: a program killed while its window is in front and the keyboard open")
        board.kill()
        check("the keyboard is gone", "!keyboards.front", seconds=8)
        # a card keeps the picture of a window for a moment after it left the front: it ends in that moment
        for kind, make in kinds:
            for pause in (0, 0.1, 0.3):
                what = f"{kind}, ended {pause} s after it left the front"
                two(what, make, make, lambda: (time.sleep(0.6), p.ask("goHome()")), settle=pause, comes=False)
                what = f"{kind}, ended {pause} s after the other one came to the front"
                behind = make()
                count(1, what)
                ahead = make()
                count(2, what)
                time.sleep(0.6)
                p.ask("windows.activate(windows.list.get(1).windowId)")
                time.sleep(pause)
                ahead.kill()
                count(1, what)
                alive(what)
                behind.kill()
                count(0, what)
                what = f"{kind}, ended {pause} s after it came"
                behind = make()
                count(1, what)
                time.sleep(0.6)
                ahead = make()
                count(2, what, 15)
                time.sleep(pause)
                ahead.kill()
                count(1, what)
                alive(what)
                behind.kill()
                count(0, what)
        # at every moment of its start, and alone
        for kind, make in kinds:
            for pause in (0, 0.06, 0.12, 0.2, 0.3, 0.45, 0.7):
                opening = make()
                time.sleep(pause)
                opening.kill()
                opening.wait()
            (qt(life=1) if make is qt else other("--life", "1")).wait()  # gone right after its first picture
            count(0, f"{kind}: none of those that ended while they started stays")
            alive(f"{kind}: programs that end while their windows open")
            alone = make()
            count(1, f"{kind}: alone")
            time.sleep(0.6)
            alone.kill()
            count(0, f"{kind}: killed in front")
            check(f"{kind}: home, because its app has no other window", "homeShown")
            alive(f"{kind}: a program killed while its window is in front")

    def dialogs():
        p.client("Allow Trains to use your location?", category="dialog", life=3500)
        check("a question of another program", "!!dialogs.front", seconds=8)
        time.sleep(0.5)
        shot("dialog")
        check("and it goes", "!dialogs.front", seconds=8)
        p.client("Allow Atlas to use the camera?", category="dialog", answer=1500, life=6500)
        check("a question that is answered", "!!dialogs.front", seconds=8)
        check("goes with the answer, before its window is hidden", "!dialogs.front", seconds=2.4)
        check("the next question in the same window", "!!dialogs.front", seconds=5)
        check("and it goes too", "!dialogs.front", seconds=8)

    def notes():
        p.notify(
            "Messages",
            "Maya",
            "See you at the station at six",
            x_nemo_preview_summary="Maya",
            x_nemo_preview_body="See you at the station at six",
            actions=["default", "", "reply", "Reply"],
        )
        time.sleep(1)
        shot("banner")
        p.notify("Calendar", "Dentist", "Tomorrow, 9:30")
        p.notify("Email", "Lina Berg", "The plan for the weekend")
        time.sleep(7)
        p.swipe(0.25, 0.003, 0.25, 0.6, 220)
        shot("notifications")
        check("pulled down on the left: notifications", "shade.shown && shade.page === 0")
        p.swipe(0.5, 0.995, 0.5, 0.4, 200)
        check("pushed up again", "!shade.shown")

    def controls():
        p.swipe(0.75, 0.003, 0.75, 0.6, 220)
        shot("controls")
        check("pulled down on the right: controls", "shade.shown && shade.page === 1")
        p.press("dnd")
        check("do not disturb", "system.controls.dnd.on")
        p.press("dnd")
        p.press("rot")
        check("rotation", "orientationLock", "portrait")
        p.press("rot")
        p.press("Power Off")
        shot("power-off")
        p.press("Tap Again")
        time.sleep(0.3)
        if "shutdown" not in list(p.fake.heard()):
            finding("interface", "power off was not asked for")

    def power_key():
        p.fake.power("power-key-menu")
        check("the power key opens the controls", "shade.shown && shade.page === 1")

    def volume():
        p.ask("volumeControl.windowVisible = true")
        time.sleep(0.6)
        shot("volume")
        time.sleep(1.6)  # its bar goes after 1.5 s
        p.ask("shade.show(0)")
        time.sleep(0.6)
        p.ask("volumeControl.windowVisible = true")
        check(
            "over the open controls, with their own slider, the volume bar stays away", "!volumeControl.windowVisible"
        )
        was = p.ask("volumeControl.volume")
        p.ask("volumeControl.volumeKeyPressed(Qt.Key_VolumeUp)")
        p.ask("volumeControl.volumeKeyReleased(Qt.Key_VolumeUp)")
        time.sleep(0.3)
        check("a key there: no bar either", "!volumeControl.windowVisible")
        check("and it moves their slider", f"volumeControl.volume !== {was} || volumeControl.maximumVolume === 0")
        p.ask("shade.hide()")
        time.sleep(1.6)
        p.ask("volumeControl.volumeKeyPressed(Qt.Key_VolumeDown)")
        p.ask("volumeControl.volumeKeyReleased(Qt.Key_VolumeDown)")
        check("a volume key changes the volume and shows its bar", "volumeControl.windowVisible")
        time.sleep(1.6)

    def calls():
        p.set("/test/call", "true")
        time.sleep(0.5)
        shot("call-bar")
        p.client("Call from Maya", category="call", color="#1f3d2f", life=4000)
        check("a call is in front", "!!alarms.front", seconds=8)
        time.sleep(0.4)
        shot("call")
        p.home()
        check("swiped away it goes on", "alarms.lowered")
        p.press("Return to Call")
        check("and comes back", "!alarms.lowered")
        check("over", "!alarms.front", seconds=8)
        p.set("/test/call", "false")

    def keyboard():
        p.client("Notes of Today")
        check("an app", "!!windows.frame", seconds=8)
        p.client("keyboard", category="overlay", life=3500)
        check("the keyboard", "!!keyboards.front", seconds=8)
        time.sleep(0.6)
        shot("keyboard")
        check("gone", "!keyboards.front", seconds=8)
        p.client("keyboard", category="overlay", again=1200, life=5500)
        check("the keyboard", "!!keyboards.front && keyboard > 0", seconds=8)
        check("hidden", "!keyboards.front", seconds=3)
        check("and shown again", "!!keyboards.front && keyboard > 0", seconds=3)
        check("gone for good", "!keyboards.front", seconds=8)

    def turned():
        p.client("Atlas Turned", color="#24483e", turned="")
        check("an app", "!!windows.frame", seconds=8)
        p.set("/lipstick/orientationLock", "'landscape'")
        time.sleep(1)
        p.notify("Messages", "Maya", "Turned", x_nemo_preview_summary="Maya", x_nemo_preview_body="Turned")
        time.sleep(1)
        shot("landscape")
        time.sleep(5)
        p.swipe(0.997, 0.25, 0.4, 0.25, 220)  # the upper edge is at the right now
        check("pulled from its own upper edge: notifications", "shade.shown && shade.page === 0 && shade.wide")
        shot("landscape-notifications")
        p.ask("shade.hide(true)")
        p.swipe(0.997, 0.75, 0.4, 0.75, 220)
        check("and controls", "shade.shown && shade.page === 1")
        shot("landscape-controls")
        p.swipe(0.005, 0.5, 0.6, 0.5, 200)
        check("pushed up again", "!shade.shown")
        p.set("/lipstick/orientationLock", "'dynamic'")

    def locked():
        p.client("Secret")
        check("an app", "!!windows.frame", seconds=8)
        p.fake.lock(1)
        check("the lock", "lock.shown && locked")
        p.notify(
            "Messages", "Maya", "Are you there?", x_nemo_preview_summary="Maya", x_nemo_preview_body="Are you there?"
        )
        time.sleep(1)
        shot("lock")
        reads("Are you there?")
        check("no app under the lock", "appLayer.visible", "false")
        p.swipe(0.5, 0.93, 0.5, 0.5, 200)
        check("asks for the code", "lock.asking")
        p.press("Cancel")
        check("not any more", "!lock.asking")
        p.press("Are you there?")  # a tap on a notification asks too, and is done after the code
        check("asks for the code", "lock.asking")
        shot("code")
        for digit in "11111":
            p.press(digit, wait_for=0.15)
        p.press("OK", wait_for=1)
        shot("code-wrong")
        reads("Wrong code, 4 tries left")
        check("still locked", "lock.shown")
        p.press("Emergency")
        for digit in "555":
            p.press(digit, wait_for=0.15)
        p.press("Call")
        shot("emergency")
        reads("Not an emergency number")
        if [w for w in p.fake.heard() if str(w).startswith("dial")]:
            finding("interface", "a locked phone called a number that is no emergency number")
        for digit in "999":  # an emergency number, and the network of fake.py does not take it
            p.press(digit, wait_for=0.15)
        p.press("Call")
        reads("Could Not Call")
        shot("emergency-refused")
        p.press("Lock Code")
        for digit in "12345":
            p.press(digit, wait_for=0.15)
        p.press("OK", wait_for=1.2)
        check("unlocked", "!lock.shown")
        shot("unlocked")
        p.ask("shade.show(0)")
        time.sleep(0.8)
        if str(p.test.where("Are you there?")):
            finding("interface", "the notification that was tapped on the locked phone was not opened after the code")
        p.ask("shade.hide(true)")

    def dark():
        p.ask("LipstickSettings.lockscreenVisible = true")
        p.test.screen(False)
        check("dark", "visible", "false")
        time.sleep(0.5)
        p.test.screen(True)
        check("light", "visible")
        time.sleep(0.5)
        shot("lock-open")
        p.swipe(0.5, 0.93, 0.5, 0.5, 200)
        check("a swipe is enough without a code", "!lock.shown")

    def looks():
        p.ask("home.theming = true")
        time.sleep(0.8)
        shot("themes")
        p.ask("home.theming = false")
        p.set("/apps/phone-home/theme", "'github-light'")
        time.sleep(1)
        shot("home-light")
        p.set("/apps/phone-home/icon-set", "'color'")
        time.sleep(1.5)
        shot("home-light-color")
        p.set("/apps/phone-home/theme", "'tokyo-night'")
        p.set("/apps/phone-home/icon-set", "'classic'")

    def own_picture():
        if not getattr(p, "run", None):  # only where a file can be put: the virtual phone
            return
        (p.run / "sea.ambience").write_text('{"displayName": "Sea", "wallpaper": "images/sea.jpg"}')
        p.set("/desktop/jolla/theme/active_ambience", f"'{p.run}/sea.ambience'")
        check("My Picture is the picture of the chosen ambience", "paper.own", f"file://{p.run}/images/sea.jpg")

    def questions():
        p.ask("usbModeSelector.windowVisible = true")
        time.sleep(0.6)
        shot("usb")
        p.press("File Transfer")
        check("the question is gone", "usbModeSelector.windowVisible", "false")
        if "usb mtp_mode" not in list(p.fake.heard()):
            finding("interface", "the USB mode was not set")
        p.ask("sim.set('/ril_0', true)")
        time.sleep(0.6)
        shot("sim")
        p.press("Cancel")

        def digits(code):
            for digit in code:
                p.press(digit, wait_for=0.15)
            p.press("OK")

        p.ask("sim.later = ({})")
        p.fake.ask("puk")
        reads("Enter PUK")
        reads("10 tries left")
        digits("12345678")
        reads("Choose a New PIN")
        digits("2468")
        reads("Repeat the New PIN")
        digits("2486")
        reads("The two PINs differ")
        if [w for w in p.fake.heard() if str(w).startswith("new pin")]:
            finding("interface", "a new SIM PIN that was typed in two ways was set")
        digits("2468")
        digits("2468")
        check("the card is open again", "!sim.shown")
        if "new pin 2468" not in list(p.fake.heard()):
            finding("interface", "the new SIM PIN was not set")

    def network():
        there = p.bus.get_object("com.jolla.lipstick.ConnectionSelector", "/")
        there.openConnectionNow("wifi", dbus_interface="com.jolla.lipstick.ConnectionSelectorIf")
        check("a program asks for a network", "connect.shown")
        time.sleep(0.8)
        shot("network")
        p.press("Harbor View")
        check("the password is asked for", "connect.asking !== ''")
        p.ask("activeFocusItem.text = 'nothing at all'")
        time.sleep(0.5)
        shot("network-password")
        p.press("Connect")
        check("back at the networks", "connect.asking", "")
        reads("Wrong password for Harbor View")
        p.press("Harbor View")
        check("again", "connect.asking !== ''")
        check("without the old one", "activeFocusItem.text", "")
        p.ask("activeFocusItem.text = 'lighthouse'")
        p.press("Connect")
        check("connected: it goes", "!connect.shown")
        there.openConnection("", dbus_interface="com.jolla.lipstick.ConnectionSelectorIf")
        check("any connection", "connect.shown")
        p.home()
        check("a swipe is a no", "!connect.shown")
        p.fake.ask("browser")
        time.sleep(1)
        p.press("Sign In to Wi-Fi")
        time.sleep(0.5)
        if "sign in http://192.0.2.1/hello" not in list(p.fake.heard()):
            finding("interface", "the network's page was not opened")

    def pairing():
        p.fake.ask("same")
        check("a device wants to pair", "pair.shown")
        time.sleep(0.4)
        shot("pair")
        reads("482915")
        p.press("Pair")
        check("it goes", "!pair.shown")
        p.fake.ask("pin")
        check("a code is asked for", "pair.shown")
        p.ask("activeFocusItem.text = '0000'")
        time.sleep(0.4)
        shot("pair-code")
        p.press("Pair")
        p.fake.ask("same")
        check("a third one", "pair.shown")
        p.home()
        time.sleep(0.5)
        if (got := [str(w) for w in p.fake.heard() if str(w).startswith("Request")]) != [
            "RequestConfirmation yes ",
            "RequestPinCode yes 0000",
            "RequestConfirmation no",
        ]:
            finding("interface", f"the device heard {got}")

    def settings():
        p.ask("shade.show(1)")
        time.sleep(0.5)
        p.press("wlan", hold=900)
        check(
            "Settings with a page",
            "!!windows.frame && phone.process(windows.frame.window.processId)[0].indexOf('Wifi') > 0",
            seconds=10,
        )
        p.ask("shade.showSettings(system.pages.bt)")
        time.sleep(0.5)
        if "settings Bluetooth" not in list(p.fake.heard()):
            finding("interface", "Settings was not told about the page")

    def words():
        p.ask("openUrlRequested('gopher://nowhere')")
        time.sleep(0.4)
        shot("no-app")
        reads("No App Can Open This Link")

    def trial():
        p.ask("trial.ends = Date.now() + 161000")
        time.sleep(0.6)
        shot("trial")
        p.press("Keep")
        check("it goes", "!trial.on")

    chapters = [
        home,
        slow,
        menu,
        folder,
        apps,
        closing,
        dialogs,
        notes,
        controls,
        power_key,
        volume,
        calls,
        keyboard,
        turned,
        locked,
        dark,
        looks,
        own_picture,
        questions,
        network,
        pairing,
        settings,
        words,
        trial,
    ]
    if "only" in sys.argv:
        chapters = [c for c in chapters if c.__name__ in sys.argv]
    if "without" in sys.argv:
        chapters = [c for c in chapters if c.__name__ not in sys.argv[sys.argv.index("without") :]]
    for chapter in chapters:
        part(chapter)
