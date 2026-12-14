"""What a phone's services answer, for the tests: battery, networks, Bluetooth, telephone and the device lock. Every name and number here is
made up. The code is 12345. Run as: fake.py <address of the bus>. Change things over D-Bus: local.Fake on /fake."""

import os
import sys
from typing import ClassVar

import dbus
import dbus.lowlevel
import dbus.mainloop.glib
import dbus.server
import dbus.service
from gi.repository import GLib

dbus.mainloop.glib.DBusGMainLoop(set_as_default=True)
bus, second, third, fourth = (dbus.bus.BusConnection(sys.argv[1]) for _ in range(4))  # several have an object "/"
CODE = "12345"
PROPS = "org.freedesktop.DBus.Properties"
u, i, b, o = dbus.UInt32, dbus.Int32, dbus.Boolean, dbus.ObjectPath
table = lambda **d: dbus.Dictionary(d, signature="sv")
names = []


def own(name):
    names.append(dbus.service.BusName(name, bus))


def lister(things):
    def get(self):
        return dbus.Array([(o(t.path), dbus.Dictionary(t.props, signature="sv")) for t in things], signature="(oa{sv})")

    return get


def answer(iface, signature_in, signature_out, sender=None):
    return dbus.service.method(iface, in_signature=signature_in, out_signature=signature_out, sender_keyword=sender)


class Mce(dbus.service.Object):
    NAME = "com.nokia.mce.request"

    @answer(NAME, "", "s")
    def get_display_status(self):
        return "on"

    @answer(NAME, "", "s")
    def get_tklock_mode(self):
        return "unlocked"

    @answer(NAME, "", "s")
    def get_touch_input_policy(self):
        return "enabled"

    @answer(NAME, "", "i")
    def get_battery_level(self):
        return 78

    @answer(NAME, "", "s")
    def get_battery_status(self):
        return "ok"

    @answer(NAME, "", "s")
    def get_charger_state(self):
        return "off"

    @answer(NAME, "", "b")
    def get_psm_state(self):
        return False

    @answer(NAME, "s", "v")
    def get_config(self, key):
        return dbus.Int32(0, variant_level=1)

    @answer(NAME, "", "a{sv}")
    def get_config_all(self):
        return table()

    @answer(NAME, "", "s")
    def get_keypad_input_policy(self):
        return "enabled"

    @answer(NAME, "sv", "b")
    def set_config(self, key, value):
        return True

    @answer(NAME, "s", "")
    def req_tklock_mode_change(self, mode):
        say("tklock " + mode)

    @answer(NAME, "", "")
    def req_display_state_on(self):
        pass

    @answer(NAME, "", "")
    def req_display_state_off(self):
        say("display off")


class MceSignal(dbus.service.Object):
    @dbus.service.signal("com.nokia.mce.signal", signature="s")
    def power_button_trigger(self, what):
        pass


class Dsme(dbus.service.Object):
    @answer("com.nokia.dsme.request", "", "")
    def req_shutdown(self):
        say("shutdown")

    @answer("com.nokia.dsme.request", "", "")
    def req_reboot(self):
        say("reboot")


class Store(dbus.service.Object):
    """An object with properties as connman and oFono have them"""

    def __init__(self, path, iface, **props):
        super().__init__(bus, path)
        self.path, self.iface, self.props = path, iface, props


def store(iface, **lists):
    """A class for one interface: GetProperties, SetProperty, PropertyChanged, and lists of other objects"""

    class Kind(Store):
        @answer(iface, "", "a{sv}")
        def GetProperties(self):
            return dbus.Dictionary(self.props, signature="sv")

        @answer(iface, "sv", "")
        def SetProperty(self, name, value):
            say(f"set {name} {value}")
            self.props[str(name)] = value
            self.PropertyChanged(name, value)

        @dbus.service.signal(iface, signature="sv")
        def PropertyChanged(self, name, value):
            pass

        @answer(iface, "", "")
        def Scan(self):
            pass

        @answer(iface, "", "")
        def Connect(self):
            say("connect")
            if self.path in agent.passwords:
                agent.want(self)
            else:
                self.PropertyChanged("State", "ready")

        @answer(iface, "", "")
        def Disconnect(self):
            say("disconnect")
            self.PropertyChanged("State", "idle")

    for n, (name, things) in enumerate(lists.items()):
        get = lister(things)
        get.__name__ = name
        setattr(Kind, name, answer(iface, "", "a(oa{sv})")(get))
    # dbus-python makes its table of methods when the class is made
    return type("Kind" + iface.replace(".", ""), (Kind,), {name: Kind.__dict__[name] for name in lists})


class Thing:
    def __init__(self, path, iface, **props):
        self.path, self.props = path, props
        self.object = store(iface)(path, iface, **props)
        self.object.props = self.props


def connman():
    tech = lambda kind, name, powered, connected: Thing(
        f"/net/connman/technology/{kind}",
        "net.connman.Technology",
        Name=name,
        Type=kind,
        Powered=b(powered),
        Connected=b(connected),
        Tethering=b(False),
    )
    service = lambda kind, name, strength, state, saved=True, secure=True, n="test": Thing(
        f"/net/connman/service/{kind}_{n}",
        "net.connman.Service",
        Name=name,
        Type=kind,
        Strength=dbus.Byte(strength),
        State=state,
        AutoConnect=b(saved),
        Favorite=b(saved),
        Immutable=b(False),
        Available=b(True),
        Saved=b(saved),
        Security=dbus.Array([] if kind != "wifi" else ["psk"] if secure else ["none"], signature="s"),
        Ethernet=table(),
        IPv4=table(),
    )
    techs = [
        tech("wifi", "WiFi", True, True),
        tech("cellular", "Cellular", True, True),
        tech("bluetooth", "Bluetooth", True, False),
    ]
    services = [
        service("wifi", "Test Network", 80, "online"),
        service("wifi", "Harbor View", 66, "idle", False, n="harbor"),
        service("wifi", "Old Library", 48, "idle", False, False, "library"),
        service("wifi", "Lina's Garden", 30, "idle", n="garden"),
        service("cellular", "Test Mobile", 70, "ready"),
    ]
    kind = store("net.connman.Manager", GetTechnologies=techs, GetServices=services, GetSavedServices=services)
    keep = [
        techs,
        services,
        kind("/", "net.connman.Manager", State="online", OfflineMode=b(False), SessionMode=b(False)),
    ]
    own("net.connman")
    return keep


class Agent(dbus.service.Object):
    """connectionagent, which brings connman's questions to the home screen"""

    NAME = "com.jolla.Connectiond"
    passwords: ClassVar = {"/net/connman/service/wifi_harbor": "lighthouse"}
    waiting = None

    def want(self, network):
        self.waiting = network
        self.userInputRequested(
            network.path,
            table(
                Passphrase=table(Type="psk", Requirement="mandatory"), WPS=table(Type="wpspin", Requirement="alternate")
            ),
        )

    @answer(NAME, "a{sv}", "")
    def sendUserReply(self, values):
        network, self.waiting = self.waiting, None
        say(f"reply {len(values)}")
        if values and str(values.get("Passphrase")) == self.passwords[network.path]:
            network.PropertyChanged("State", "ready")
        elif values:
            self.errorReported(network.path, "invalid-key")

    @dbus.service.signal(NAME, signature="sa{sv}")
    def userInputRequested(self, service, fields):
        pass

    @dbus.service.signal(NAME, signature="")
    def userInputCanceled(self):
        pass

    @dbus.service.signal(NAME, signature="ss")
    def errorReported(self, service, error):
        pass

    @dbus.service.signal(NAME, signature="ss")
    def requestBrowser(self, url, service):
        pass


class Bluez(dbus.service.Object):
    """The Bluetooth service with a computer that wants to pair"""

    DEVICE, agents = "/org/bluez/hci0/dev_00_00_00_00_00_01", []

    def things(self):
        strings = lambda *w: dbus.Array(w, signature="s")
        return {
            "/org/bluez": {"org.bluez.AgentManager1": table()},
            "/org/bluez/hci0": {
                "org.bluez.Adapter1": table(
                    Address="00:00:00:00:00:00",
                    Name="Test Phone",
                    Alias="Test Phone",
                    Class=u(0),
                    Powered=b(True),
                    Discoverable=b(False),
                    Pairable=b(True),
                    Discovering=b(False),
                    UUIDs=strings(),
                )
            },
            self.DEVICE: {
                "org.bluez.Device1": table(
                    Address="00:00:00:00:00:01",
                    Name="Lina's Laptop",
                    Alias="Lina's Laptop",
                    Class=u(0x10C),
                    Icon="computer",
                    Paired=b(False),
                    Trusted=b(False),
                    Blocked=b(False),
                    LegacyPairing=b(False),
                    Connected=b(False),
                    UUIDs=strings(),
                    Adapter=o("/org/bluez/hci0"),
                )
            },
        }

    @answer("org.freedesktop.DBus.ObjectManager", "", "a{oa{sa{sv}}}")
    def GetManagedObjects(self):
        return dbus.Dictionary(
            {o(p): dbus.Dictionary(i, signature="sa{sv}") for p, i in self.things().items()}, signature="oa{sa{sv}}"
        )

    def ask(self, method, signature="", *args):
        sender, path = self.agents[-1]
        third.call_async(
            sender,
            path,
            "org.bluez.Agent1",
            method,
            "o" + signature,
            (o(self.DEVICE), *args),
            lambda *a: say(f"{method} yes " + " ".join(map(str, a))),
            lambda e: say(f"{method} no"),
        )


class BluezAgents(dbus.service.Object):
    @answer("org.bluez.AgentManager1", "os", "", "sender")
    def RegisterAgent(self, path, able, sender=None):
        bluez.agents.append((sender, path))

    @answer("org.bluez.AgentManager1", "o", "", "sender")
    def RequestDefaultAgent(self, path, sender=None):
        pass


class Settings(dbus.service.Object):
    """Sharan Settings while it runs"""

    @answer("io.bnblab.sharan.settings", "s", "")
    def showPage(self, page):
        say(f"settings {page}")

    @answer("org.sailfishos.captiveportal", "as", "")
    def openUrl(self, urls):
        say("sign in " + " ".join(urls))


class Phone(dbus.service.Object):
    """A modem: three of its interfaces have a method with the same name, so the messages are answered by hand"""

    IN_FRONT = "org.ofono."

    PUK = "12345678"

    def __init__(self, path, sim):
        self.path, self.asks = path, "none"
        self.parts = {
            "Modem": lambda: {
                "Online": b(True),
                "Powered": b(True),
                "Interfaces": dbus.Array(
                    [self.IN_FRONT + n for n in ("NetworkRegistration", "SimManager", "VoiceCallManager")],
                    signature="s",
                ),
            },
            "NetworkRegistration": lambda: {
                "Status": "registered" if sim else "unregistered",
                "Strength": dbus.Byte(70 if sim else 0),
                "Name": "Test Mobile",
                "Mode": "auto",
            },
            "SimManager": lambda: {
                "Present": b(sim),
                "PinRequired": self.asks,
                "Retries": dbus.Dictionary({"pin": dbus.Byte(3), "puk": dbus.Byte(10)}, signature="sy"),
            },
            "VoiceCallManager": lambda: {"EmergencyNumbers": dbus.Array(["112", "911", "999"], signature="s")},
        }
        second._register_object_path(path, self.message, None)

    def message(self, link, message):
        part = (message.get_interface() or "").removeprefix(self.IN_FRONT)
        if message.get_type() != 1:
            return 1
        reply = dbus.lowlevel.MethodReturnMessage(message)
        if message.get_member() == "GetProperties" and part in self.parts:
            reply.append(dbus.Dictionary(self.parts[part](), signature="sv"), signature="a{sv}")
        elif (
            message.get_member() == "Dial" and message.get_args_list()[0] == "999"
        ):  # the one number that no network takes
            reply = dbus.lowlevel.ErrorMessage(message, "org.ofono.Error.Failed", "no network")
        elif message.get_member() == "Dial":
            say("dial " + str(message.get_args_list()[0]))
            reply.append(o("/ril_0/call"), signature="o")
        elif message.get_member() == "ResetPin" and message.get_args_list()[1] == self.PUK:
            say("new pin " + str(message.get_args_list()[2]))
            link.send_message(reply)
            self.block("none")
            return 0
        elif message.get_member() in ("GetCalls", "GetOperators"):
            reply.append(dbus.Array([], signature="(oa{sv})"), signature="a(oa{sv})")
        else:
            reply = dbus.lowlevel.ErrorMessage(message, "org.ofono.Error.NotImplemented", "not here")
        link.send_message(reply)
        return 0

    def block(self, kind):
        """What the card asks for now: pin, puk or none"""
        self.asks = kind
        told = dbus.lowlevel.SignalMessage(self.path, self.IN_FRONT + "SimManager", "PropertyChanged")
        told.append("PinRequired", dbus.String(kind, variant_level=1), signature="sv")
        second.send_message(told)


class Devicelock:
    """The device lock talks over a socket of its own, not over the bus"""

    LOCK, INPUT = "org.nemomobile.devicelock.DeviceLock", "org.nemomobile.devicelock.AuthenticationInput"

    def __init__(self):
        self.state, self.unlocking, self.left, self.links, self.objects, self.inputs = u(0), False, 5, [], [], []
        fake = self

        class Object(dbus.service.Object):
            @answer(PROPS, "ss", "v")
            def Get(self, iface, name):
                return {"State": u(fake.state), "Enabled": b(True), "Unlocking": b(fake.unlocking)}.get(str(name), u(0))

            @answer(PROPS, "s", "a{sv}")
            def GetAll(self, iface):
                return table(State=u(fake.state), Enabled=b(True), Unlocking=b(fake.unlocking))

            @dbus.service.signal(PROPS, signature="sa{sv}as")
            def PropertiesChanged(self, iface, changed, gone):
                pass

            @dbus.service.method(fake.LOCK, in_signature="", out_signature="", connection_keyword="link")
            def Unlock(self, link=None):
                fake.unlock()

            @answer(fake.INPUT, "ob", "")
            def SetRegistered(self, path, on):
                if on and path not in fake.inputs:
                    fake.inputs.append(path)
                if not on and path in fake.inputs:
                    fake.inputs.remove(path)

            @answer(fake.INPUT, "ob", "")
            def SetActive(self, path, on):
                pass

            @answer(fake.INPUT, "os", "")
            def EnterSecurityCode(self, path, code):
                GLib.timeout_add(300, fake.check, str(code))

            @answer(fake.INPUT, "o", "")
            def RequestSecurityCode(self, path):
                pass

        class Lock(Object):
            @answer(fake.LOCK, "", "")
            def Cancel(self):
                fake.cancel()

        self.Lock = Lock
        path = "/run/nemo-devicelock/socket"
        os.makedirs(os.path.dirname(path), exist_ok=True)
        if os.path.exists(path):
            os.remove(path)
        self.server = dbus.server.Server("unix:path=" + path)
        self.server.on_connection_added.append(self.added)
        os.chmod(path, 0o666)

    def added(self, link):
        self.links.append(link)
        self.objects.append(self.Lock(link, "/devicelock/lock"))

    def change(self, **now):
        for key, value in now.items():
            setattr(self, key, value)
        for obj in self.objects:
            obj.PropertiesChanged(self.LOCK, table(State=u(self.state), Unlocking=b(self.unlocking)), [])

    def tell(self, method, signature, *args):
        for link in self.links:
            for path in self.inputs:
                link.call_async(
                    "org.nemomobile.devicelock",
                    path,
                    "org.nemomobile.devicelock.client.AuthenticationInput",
                    method,
                    signature,
                    args,
                    None,
                    lambda e, m=method: print("device lock:", m, e, flush=True),
                )

    def unlock(self):
        self.change(unlocking=True)
        self.tell("AuthenticationStarted", "uuua{sv}", 1, 1, 1, table())

    def cancel(self):
        self.change(unlocking=False)
        self.tell("AuthenticationEnded", "b", False)

    def check(self, code):
        if code == CODE:
            self.left = 5
            self.change(state=u(0), unlocking=False)
            self.tell("AuthenticationEnded", "b", True)
        else:
            self.left -= 1
            self.tell("Feedback", "ua{sv}u", INCORRECT, table(attemptsRemaining=i(self.left)), 1)
        return False


INCORRECT = 15
said = []
say = said.append


class Fake(dbus.service.Object):
    @answer("local.Fake", "u", "")
    def lock(self, state):
        devicelock.change(state=u(state))

    @answer("local.Fake", "s", "")
    def power(self, what):
        signals.power_button_trigger(what)

    @answer("local.Fake", "s", "")
    def ask(self, what):
        """What a service or a program wants from the person"""
        match str(what):
            case "same":
                bluez.ask("RequestConfirmation", "u", u(482915))
            case "pin":
                bluez.ask("RequestPinCode")
            case "browser":
                agent.requestBrowser("http://192.0.2.1/hello", "Old Library")
            case "puk":  # the first card is blocked
                phones[0].block("puk")

    @answer("local.Fake", "", "as")
    def heard(self):
        words = dbus.Array(said, signature="s")
        said.clear()
        return words


class Usb(dbus.service.Object):
    NAME = "com.meego.usb_moded"
    modes = "developer_mode, mtp_mode, charging_only, connection_sharing"

    @answer(NAME, "", "s")
    def mode_request(self):
        return "undefined"

    @answer(NAME, "", "s")
    def get_target_state(self):
        return "undefined"

    @answer(NAME, "", "s")
    def get_config(self):
        return "ask"

    @answer(NAME, "", "s")
    def get_hidden(self):
        return ""

    @answer(NAME, "", "s")
    def get_modes(self):
        return self.modes

    @answer(NAME, "", "s")
    def get_available_modes_for_user(self):
        return self.modes

    @answer(NAME, "s", "s")
    def set_mode(self, mode):
        say("usb " + mode)
        return mode


class OfonoManager(dbus.service.Object):
    @answer("org.ofono.Manager", "", "a(oa{sv})")
    def GetModems(self):
        return dbus.Array(
            [(o("/ril_0"), table(Online=b(True))), (o("/ril_1"), table(Online=b(True)))], signature="(oa{sv})"
        )


class Profiled(dbus.service.Object):
    NAME = "com.nokia.profiled"
    now = "silent" if "alone" in sys.argv else "general"

    @answer(NAME, "", "s")
    def get_profile(self):
        return self.now

    @answer(NAME, "s", "b")
    def set_profile(self, name):
        self.now = str(name)
        self.profile_changed(True, True, self.now, [])
        return True

    @answer(NAME, "ss", "s")
    def get_value(self, profile, key):
        return ""

    @answer(NAME, "s", "a(sss)")
    def get_values(self, profile):
        return dbus.Array([], signature="(sss)")

    @dbus.service.signal(NAME, signature="bbsa(sss)")
    def profile_changed(self, changed, active, profile, values):
        pass


# a phone without anything around it, as in the pictures of today.py
alone = "alone" in sys.argv
mce = Mce(bus, "/com/nokia/mce/request")
signals = MceSignal(bus, "/com/nokia/mce/signal")
own("com.nokia.mce")
dsme = Dsme(bus, "/com/nokia/dsme/request")
own("com.nokia.dsme")
agent = None if alone else Agent(bus, "/Connectiond")
networks = None if alone else connman()
bluez = None if alone else Bluez(third, "/")
if not alone:
    own("com.jolla.Connectiond")
    blue = BluezAgents(third, "/org/bluez"), dbus.service.BusName("org.bluez", third)
    settings = (
        Settings(fourth, "/"),
        [dbus.service.BusName(n, fourth) for n in ("io.bnblab.sharan.settings", "org.sailfishos.captiveportal")],
    )
usb = Usb(bus, "/com/meego/usb_moded")
own("com.meego.usb_moded")
modems = None if alone else OfonoManager(second, "/")
ofono = None if alone else dbus.service.BusName("org.ofono", second)
sounds = Profiled(bus, "/com/nokia/profiled")
own("com.nokia.profiled")
phones = [] if alone else [Phone("/ril_0", True), Phone("/ril_1", False)]
devicelock = Devicelock() if os.geteuid() == 0 else None  # a test copy on a real phone does without, see real.py
fake = Fake(bus, "/fake")
own("local.Fake")
GLib.MainLoop().run()
