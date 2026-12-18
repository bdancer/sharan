# /// script
# dependencies = ["tzdata"]
# ///
"""Writes src/demo.txt, the invented phone of --demo: uv run tools/demo.py

One answer on each line, as GLib writes it: who is asked (see phone.rs), perhaps with the arguments, " = ", the answer."""

from importlib.resources import files
from pathlib import Path

out = ["# The invented phone for --demo, pictures and tests. Written by tools/demo.py"]


def q(s):
    return "'" + s.replace("\\", "\\\\").replace("'", "\\'").replace("\n", "\\n") + "'"


def v(x):
    if isinstance(x, bool):
        return str(x).lower()
    if isinstance(x, str):
        return q(x)
    if isinstance(x, (int, float)):
        return str(x)
    if isinstance(x, tuple):
        return "(" + ", ".join(map(v, x)) + ("," if len(x) == 1 else "") + ")"
    if isinstance(x, list):
        return "[" + ", ".join(map(v, x)) + "]"
    return (
        "{"
        + ", ".join(f"{v(k)}: <{v(e)}>" if not isinstance(e, dict) else f"{v(k)}: {v(e)}" for k, e in x.items())
        + "}"
    )


def say(at, *answer):
    out.append(f"{at} = {v(answer)}")


def have(at, x):
    out.append(f"{at} = {v(x)}")


MCE = "com.nokia.mce /com/nokia/mce/request com.nokia.mce.request"
PROFILE = "~com.nokia.profiled /com/nokia/profiled com.nokia.profiled"
PROPERTIES = "org.freedesktop.DBus.Properties"
MANAGER = "net.connman / net.connman.Manager"

# connections
say(f"{MANAGER}.GetProperties", {"OfflineMode": False, "State": "online"})
tech = lambda name, **more: (f"/net/connman/technology/{name}", {"Name": name, "Type": name, "Powered": True, **more})
say(
    f"{MANAGER}.GetTechnologies",
    [
        tech(
            "wifi",
            Connected=True,
            Tethering=False,
            TetheringIdentifier="Demo Phone",
            TetheringPassphrase="correct horse",
        ),
        tech("bluetooth", Connected=True),
        tech("gps"),
    ],
)
networks = [
    ("Lighthouse", 82, "online", "psk", 5180, True),
    ("Harbor Office", 64, "idle", "psk", 5500, True),
    ("Grandma's House", 0, "idle", "psk", 2437, False),
    ("Blue Door Cafe", 71, "idle", "none", 2412, None),
    ("Lantern Street 12", 66, "idle", "psk", 5240, None),
    ("Moss and Fern", 58, "idle", "psk", 2462, None),
    ("Tram Line 7", 52, "idle", "none", 2437, None),
    ("Seven Cats", 47, "idle", "psk", 2412, None),
    ("A Network with a Name That Is Far Too Long", 44, "idle", "psk", 5745, None),
    ("University", 41, "idle", "ieee8021x", 5180, None),
    ("Kite", 35, "idle", "psk", 2462, None),
    ("Old Router", 30, "idle", "wep", 2412, None),
    ("Third Floor", 24, "idle", "psk", 2437, None),
]
services = []
for i, (name, strength, state, security, frequency, here) in enumerate(networks):
    s = {
        "Type": "wifi",
        "Name": name,
        "Strength": strength,
        "State": state,
        "Security": [security],
        "Frequency": frequency,
        "Saved": here is not None,
        "AutoConnect": here is not None,
        "Available": here is not False,
    }
    if state == "online":
        s |= {
            "IPv4": {"Method": "dhcp", "Address": "192.0.2.23", "Netmask": "255.255.255.0", "Gateway": "192.0.2.1"},
            "Nameservers": ["192.0.2.1"],
        }
    services.append((f"/net/connman/service/wifi_demo_{i}", s))
say(f"{MANAGER}.GetServices", services)
say(f"{MANAGER}.CreateService", "/net/connman/service/wifi_demo_new")
say(
    "net.connman.vpn / net.connman.vpn.Manager.GetConnections",
    [
        (
            "/net/connman/vpn/connection/demo",
            {"Name": "Harbor Office", "Type": "WireGuard", "Host": "vpn.example.com", "State": "idle"},
        )
    ],
)
hci = "/org/bluez/hci0"
device = lambda n, name, icon, paired, connected: (
    f"{hci}/dev_{n}",
    {
        "org.bluez.Device1": {
            "Name": name,
            "Alias": name,
            "Icon": icon,
            "Paired": paired,
            "Connected": connected,
            "Trusted": paired,
        }
    },
)
blue = {
    hci: {
        "org.bluez.Adapter1": {
            "Alias": "Demo Phone",
            "Powered": True,
            "Discoverable": False,
            "Discovering": False,
            "Address": "02:00:5E:10:00:02",
        }
    }
}
blue |= dict(
    [
        device("01", "Red Headphones", "audio-headset", True, True),
        device("02", "Car", "audio-card", True, False),
        device("03", "Travel Keyboard", "input-keyboard", True, False),
        device("04", "Kitchen Speaker", "audio-card", False, False),
        device("05", "Mia's Phone", "phone", False, False),
        device("06", "Travel Speaker", "audio-card", False, False),
        device("07", "Desk Keyboard", "input-keyboard", False, False),
    ]
)  # phone.rs knows what they ask
blue[f"{hci}/dev_01"]["org.bluez.Battery1"] = {"Percentage": 70}
say("org.bluez / org.freedesktop.DBus.ObjectManager.GetManagedObjects", blue)
say("org.ofono / org.ofono.Manager.GetModems", [("/ril_0", {"Online": True}), ("/ril_1", {"Online": True})])


def channel(name, id, on):
    return {"name": name, "id": id, "scope": "999", "enabled": on}


for n, (company, strength, state) in enumerate([("Northern Mobile", 78, "registered"), ("Blue Coast", 46, "roaming")]):
    modem = lambda part, n=n: f"org.ofono /ril_{n} org.ofono.{part}.GetProperties"
    # the first card has its PIN lock on and tells the tries left, the second tells nothing about them; the PIN is 1234
    pin = {"LockedPins": ["pin"], "Retries": {"pin": 3}} if n == 0 else {"LockedPins": []}
    say(
        modem("SimManager"),
        {"Present": True, "SubscriberIdentity": f"demo-{n}", "ServiceProviderName": company, "PinRequired": "none"}
        | pin,
    )
    say(
        modem("NetworkRegistration"),
        {"Name": company, "Status": state, "Strength": strength, "Technology": "lte", "Mode": "auto"},
    )
    carriers = [(company, "current"), ("Fjord Telecom", "available"), ("Coastline", "forbidden")]
    say(
        f"org.ofono /ril_{n} org.ofono.NetworkRegistration.GetOperators",
        [(f"/ril_{n}/operator/{i}", {"Name": c, "Status": s}) for i, (c, s) in enumerate(carriers)],
    )
    point = {"Username": "", "Password": "", "AuthenticationMethod": "chap"}
    say(
        f"org.ofono /ril_{n} org.ofono.ConnectionManager.GetContexts",
        [
            (
                f"/ril_{n}/context1",
                point
                | {"Name": "Internet", "Active": n == 0, "Type": "internet", "Protocol": "dual"}
                | {"AccessPointName": "internet.example"},
            ),
            (
                f"/ril_{n}/context2",
                point
                | {"Name": "MMS", "Active": False, "Type": "mms", "Protocol": "ip", "AccessPointName": "mms.example"}
                | {"MessageProxy": "192.0.2.10:8080", "MessageCenter": "http://mms.example.com"},
            ),
        ],
    )
    # warnings of the authorities: the second card's carrier sends none
    say(
        f"~org.nemomobile.voicecall /cellbroadcast org.nemomobile.voicecall.CellBroadcast.modemState ('/ril_{n}',)",
        {
            "available": n == 0,
            "errorString": "",
            "mandatoryChannels": [channel("National Alert", "presidential", True)],
            "optionalChannels": [
                channel("Extreme Threats", "extreme", True),
                channel("Severe Threats", "severe", True),
                channel("Missing Person Alerts", "amber", True),
                channel("Test Alerts", "monthly_test", False),
            ],
        },
    )
    say(modem("ConnectionManager"), {"Powered": n == 0, "RoamingAllowed": False, "Attached": True})
    say(modem("RadioSettings"), {"TechnologyPreference": "lte", "AvailableTechnologies": ["gsm", "umts", "lte", "nr"]})
say(
    "org.ofono / org.nemomobile.ofono.ModemManager.GetAll",
    8,
    ["/ril_0", "/ril_1"],
    ["/ril_0", "/ril_1"],
    "demo-0",
    "demo-0",
    "/ril_0",
    "/ril_0",
)
say("~org.nemomobile.voicecall /cellbroadcast org.nemomobile.voicecall.CellBroadcast.alertsEnabled", True)
say("org.ofono / org.nemomobile.ofono.ModemManager.GetIMEI", ["350000000000011", "350000000000029"])
say("org.ofono /ril_0 org.ofono.Modem.GetProperties", {"Revision": "DEMO-MODEM-2.1"})
have("file /sys/firmware/devicetree/base/firmware/android/serialno", "DEMO0123456789")
have("file /sys/class/net/wlan0/address", "02:00:5e:10:00:01")
GLOBAL_PROXY = "net.connman / org.sailfishos.connman.GlobalProxy.GetProperty"
say(f"{GLOBAL_PROXY} ('Active',)", False)
say(f"{GLOBAL_PROXY} ('Configuration',)", {"Method": "direct"})
say("org.sailfishos.nfc.settings / org.sailfishos.nfc.Settings.GetEnabled", True)
USB = "com.meego.usb_moded /com/meego/usb_moded com.meego.usb_moded"
say(f"{USB}.get_available_modes_for_user", "developer_mode, mtp_mode, charging_only")
say(f"{USB}.get_config", "ask")
say(f"{USB}.mode_request", "charging_only")
have(
    "file /var/lib/location/location.conf",
    "[location]\nenabled=true\nagreement_accepted=true\ngps\\enabled=true\nmls\\enabled=true\nmls\\agreement_accepted=true",
)

# display, battery
for key, x in {
    "display/display_brightness": 62,
    "display/max_display_brightness_levels": 100,
    "display/als_autobrightness": True,
    "display/display_dim_timeout": 30,
    "display/possible_display_dim_timeouts": [15, 30, 60, 120, 180, 600],
    "display/display_blank_timeout": 3,
    "display/possible_display_blank_timeouts": [3, 10, 15],
    "display/inhibit_blank_mode": 0,
    "display/flipover_gesture_enabled": True,
    "doubletap/mode": 1,
    "energymanagement/enable_power_saving": True,
    "energymanagement/force_power_saving": False,
    "energymanagement/psm_threshold": 20,
    "energymanagement/possible_psm_thresholds": [10, 20, 30, 40, 50],
    "charging/charging_mode": 2,
    "charging/limit_disable": 90,
    "charging/limit_enable": 85,
    "leds/PatternCommunicationCall": True,
    "leds/PatternCommunicationSMS": True,
    "leds/PatternCommunicationIM": True,
    "leds/PatternCommunicationEmail": False,
    "leds/PatternBatteryCharging": True,
}.items():
    say(f"{MCE}.get_config ('/system/osso/dsm/{key}',)", x)
say(f"{MCE}.get_battery_level", 73)
say(f"{MCE}.get_battery_state", "discharging")
say(f"{MCE}.get_charger_state", "off")
for name, x in {
    "charge_full": "5390000",
    "charge_full_design": "5500000",
    "health": "Good",
    "temp": "274",
    "cycle_count": "48",
}.items():
    have(f"file /sys/class/power_supply/battery/{name}", x)

# sounds
say(f"{PROFILE}.get_profile", "general")
tones = "/usr/share/sounds/jolla-ringtones/stereo"
have(
    f"folder {tones}",
    [
        f"{t}.ogg"
        for t in (
            "bright-morning",
            "far-bells",
            "little-waltz",
            "night-train",
            "paper-boat",
            "rain-on-tin",
            "slow-tide",
            "three-drops",
        )
    ],
)
for key, x in {
    "ringing.alert.volume": "60",
    "system.sound.level": "1",
    "touchscreen.sound.level": "0",
    "touchscreen.vibration.level": "1",
    "vibrating.alert.enabled": "On",
    "ringing.alert.tone": f"{tones}/far-bells.ogg",
    "sms.alert.tone": f"{tones}/three-drops.ogg",
    "im.alert.tone": f"{tones}/three-drops.ogg",
    "email.alert.tone": f"{tones}/paper-boat.ogg",
    "calendar.alert.tone": f"{tones}/bright-morning.ogg",
    "clock.alert.tone": f"{tones}/bright-morning.ogg",
    "ringing.alert.enabled": "On",
    "sms.alert.enabled": "On",
    "im.alert.enabled": "On",
    "email.alert.enabled": "Off",
    "calendar.alert.enabled": "On",
    "clock.alert.enabled": "On",
}.items():
    say(f"{PROFILE}.get_value ('general', '{key}')", x)
say(f"{PROFILE}.get_value ('silent', 'vibrating.alert.enabled')", "On")
SOUND = f"sound /com/meego/mainvolume2 {PROPERTIES}"
say("com.nokia.NonGraphicFeedback1.Backend /com/nokia/NonGraphicFeedback1 com.nokia.NonGraphicFeedback1.Play", 1)
have("/lipstick/do_not_disturb", False)

# the clock: an hour east of UTC
say(
    "com.nokia.time /com/nokia/time com.nokia.time.get_wall_clock_info",
    (
        True,
        True,
        True,
        True,
        [],
        [],
        [],
        [],
        (0, 0),
        "/usr/share/zoneinfo/Europe/Oslo",
        "Europe/Oslo",
        3600,
        "CET",
        True,
        "Europe/Oslo",
    ),
)
have("/sailfish/i18n/lc_timeformat24h", "24")
tab = (files("tzdata") / "zoneinfo/zone.tab").read_text(encoding="utf-8")
have(
    "file /usr/share/zoneinfo/zone.tab",
    "\n".join("\t\t" + line.split("\t")[2] for line in tab.splitlines() if line and not line.startswith("#")),
)

# keyboards
LAYOUTS = "/usr/share/maliit/plugins/com/jolla/layouts"
have("/sailfish/text_input/enabled_layouts", ["en.qml", "nb.qml"])
names = {
    "da": "Dansk",
    "de": "Deutsch",
    "en": "English",
    "es": "Español",
    "fi": "Suomi",
    "fr": "Français",
    "it": "Italiano",
    "nb": "Norsk",
    "pl": "Polski",
    "sv": "Svenska",
}
have(f"folder {LAYOUTS}", [f"{k}.conf" for k in names])
for k, name in names.items():
    have(f"file {LAYOUTS}/{k}.conf", f"[{k}.qml]\nname={name}\nlanguageCode={k.upper()}")

# the home screen
have("/apps/phone-home/theme", "tokyo-night")
weather = '{"list":[{"name":"Bergen","region":"Vestland, Norway","at":"60.39,5.32"},{"name":"Lisbon","region":"Portugal","at":"38.72,-9.13"},{"name":"Kyoto","region":"Japan","at":"35.02,135.75"}],"main":"60.39,5.32","own":false,"f":false,"wind":"m/s"}'
have("/apps/phone-home/weather", weather)
city = lambda name, lat, lon, state, country: (
    f'{{"name":"{name}","latitude":{lat},"longitude":{lon},"admin1":"{state}","country":"{country}"}}'
)
found = [
    city("Porto", 41.14961, -8.61099, "Porto District", "Portugal"),
    city("Porto Alegre", -30.03283, -51.23019, "Rio Grande do Sul", "Brazil"),
    city("Portland", 45.52345, -122.67621, "Oregon", "United States"),
    city("Portsmouth", 50.79899, -1.09125, "England", "United Kingdom"),
    city("Port Louis", -20.16194, 57.49889, "Port Louis", "Mauritius"),
]
have(
    "web https://geocoding-api.open-meteo.com/v1/search?name=por&count=8&language=en&format=json",
    '{"results":[' + ",".join(found) + "]}",
)
have(
    "file /run/sharan.json",
    '{"version":"1.4.0-1","on":true,"why":"","restart":false,"busy":"","error":"","checked":1797152400,"programs":[{"name":"sharan","installed":"1.4.0-1","new":"","size":0},'
    '{"name":"sharan-browser","installed":"1.2.0-1","new":"1.3.0-1","size":97000000},{"name":"sharan-camera","installed":"1.1.0-1","new":"","size":0},'
    '{"name":"sharan-gallery","installed":"","new":"1.1.0-1","size":3100000}]}',
)

# disks
have("space /home", [228_000_000_000, 171_000_000_000])
have("space /", [10_000_000_000, 4_700_000_000])
have("space /run/media/demo/HOLIDAY", [64_000_000_000, 21_000_000_000])
for folder, size in {
    "Pictures": 14_200_000_000,
    "Videos": 21_700_000_000,
    "Music": 8_300_000_000,
    "Documents": 900_000_000,
    "Downloads": 2_100_000_000,
}.items():
    have(f"size /home/demo/{folder}", size)
block = lambda **more: {
    "org.freedesktop.UDisks2.Block": {
        "IdLabel": "HOLIDAY",
        "Size": 64_000_000_000,
        "HintSystem": False,
        "HintIgnore": False,
    },
    "org.freedesktop.UDisks2.Filesystem": more,
}
# and a USB stick without a file system
stick = {
    "org.freedesktop.UDisks2.Block": {
        "IdLabel": "",
        "IdUsage": "",
        "Size": 32_000_000_000,
        "HintSystem": False,
        "HintIgnore": False,
        "Drive": "/org/freedesktop/UDisks2/drives/demo_stick",
    }
}
say(
    "org.freedesktop.UDisks2 /org/freedesktop/UDisks2 org.freedesktop.DBus.ObjectManager.GetManagedObjects",
    {
        "/org/freedesktop/UDisks2/block_devices/mmcblk1p1": block(MountPoints=["/run/media/demo/HOLIDAY"]),
        "/org/freedesktop/UDisks2/block_devices/sda": stick,
        "/org/freedesktop/UDisks2/drives/demo_stick": {
            "org.freedesktop.UDisks2.Drive": {"Removable": True, "MediaRemovable": True}
        },
    },
)

# the authorities that the phone trusts, each with its name above it
pem = "-----BEGIN CERTIFICATE-----\nAAAA\n-----END CERTIFICATE-----"
for kind, names in {
    "tls": ["Harbor Trust Root", "Northwind Global CA", "Aurora Secure Root R2", "Lantern Certification Authority"],
    "email": ["Harbor Trust Root", "Northwind Mail CA"],
    "objsign": ["Aurora Code Signing Root"],
}.items():
    have(f"file /etc/pki/ca-trust/extracted/pem/{kind}-ca-bundle.pem", "\n".join(f"# {n}\n{pem}" for n in names))

# lock
have(
    "file /usr/share/lipstick/devicelock/devicelock_settings.conf",
    "\n".join(
        ["[desktop]"]
        + [
            f"nemo\\devicelock\\{k}={x}"
            for k, x in {
                "code_current_length": 6,
                "automatic_locking": 5,
                "show_notification": 1,
                "peeking_allowed": 1,
                "encrypt_home": "true",
            }.items()
        ]
    ),
)
say("org.sailfishos.fingerprint1 /org/sailfishos/fingerprint1 org.sailfishos.fingerprint1.GetAll", ["a", "b"])

# apps
APPS = "/usr/share/applications"
# the name, and one of Sharan's own drawings
apps = dict(
    a.split(":")
    for a in [
        "Phone:phone",
        "Messages:messaging",
        "People:people",
        "Calendar:calendar",
        "Clock:clock",
        "Calculator:calculator",
        "Camera:camera",
        "Gallery:gallery",
        "Mail:email",
        "Maps:known-maps",
        "Notes:notes",
        "Recorder:audiorecorder",
        "Files:file-manager",
        "Browser:browser",
        "Weather:weather",
        "Terminal:shell",
        "Documents:office",
        "Media:mediaplayer",
        "Tasks:todo",
        "Guide:tutorial",
        "Assistant:known-assistant",
        "Authenticator:known-authenticator",
        "Bank:known-bank",
        "Books:known-books",
        "Cloud:known-cloud",
        "Compass:known-compass",
        "Fitness:known-fitness",
        "Food:known-food",
        "Games:known-games",
        "Meetings:known-meetings",
        "News:known-news",
        "Passwords:known-passwords",
        "Podcasts:known-podcasts",
        "Shopping:known-shopping",
        "Taxi:known-taxi",
        "Transit:known-transit",
        "Translate:known-translate",
        "Wallet:known-wallet",
        "Kettle:none",
    ]
)
have(f"folder {APPS}", [f"demo-{a.lower()}.desktop" for a in apps] + ["jolla-settings.desktop"])
have("folder /home/demo/.local/share/applications", [])
have(f"file {APPS}/jolla-settings.desktop", "[Desktop Entry]\nType=Application\nName=Settings")
for a, picture in apps.items():
    have(
        f"file {APPS}/demo-{a.lower()}.desktop",
        f"[Desktop Entry]\nType=Application\nName={a}\nIcon={picture}\nExec=demo\n\n[X-Sailjail]\nPermissions=Internet;Location;Pictures\nOrganizationName=org.example\nApplicationName={a.lower()}",
    )
    say(
        f"org.sailfishos.sailjaild1 /org/sailfishos/sailjaild1 org.sailfishos.sailjaild1.GetAppInfo ('demo-{a.lower()}',)",
        {"Name": a, "Permissions": ["Internet", "Location", "Pictures"]},
    )
have("size /home/demo/.local/share/org.example/maps", 412_000_000)
for name, short, long in [
    ("Internet", "Internet", "Use data connection and access the internet"),
    ("Location", "Location", "Use your position"),
    ("Pictures", "Pictures", "See and change your pictures"),
]:
    have(
        f"file /etc/sailjail/permissions/{name}.permission",
        f"# x-sailjail-description = {short}\n# x-sailjail-long-description = {long}",
    )

# what it is
have("file /etc/hw-release", 'NAME="Demo Phone"\nVERSION_ID=1.0.0')
have("file /etc/sailfish-release", 'PRETTY_NAME="Sailfish OS 5.2.0"')
have("file /proc/version", "Linux version 5.10.0-demo")
have("file /proc/meminfo", "MemTotal:        7813000 kB")

# what is asked by the program in the order of the arguments
for what, x in {"CurrentStep": 6, "StepCount": 11}.items():
    say(f"{SOUND}.Get ('com.Meego.MainVolume2', '{what}')", x)
Path(__file__).parents[1].joinpath("src/demo.txt").write_text("\n".join(out) + "\n", encoding="utf-8", newline="\n")
print(len(out), "answers")
