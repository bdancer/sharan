"""The rest of the set, in the same style: Settings, files and well-known apps. make.py draws them; nothing here runs alone."""

from make import (
    BLUE,
    CLOUD,
    GREEN,
    GREY,
    HANDSET,
    ORANGE,
    PAGE,
    PINK,
    PURPLE,
    RED,
    TEAL,
    YELLOW,
    A,
    box,
    eye,
    line,
    path,
    scales,
)

CYAN = "#7DCFFF"
circle = lambda x, y, r, fill, more="": f'<circle cx="{x}" cy="{y}" r="{r}" fill="{fill}" {more}/>'
turn = lambda a, inside, x=256, y=256: f'<g transform="rotate({a} {x} {y})">{inside}</g>'
letter = lambda t, x, y, size, fill: (
    f'<text x="{x}" y="{y}" text-anchor="middle" font-family="Inter,Home Inter Semibold,Segoe UI,sans-serif" font-weight="650" font-size="{size}" fill="{fill}">{t}</text>'
)
edge = 'stroke="{g}" stroke-width="12" stroke-linejoin="round"'
phone = lambda inside="": (
    box(148, 60, 216, 392, 46, "{l}") + box(172, 104, 168, 290, 20, "{k}") + box(226, 414, 60, 14, 7, "{s}") + inside
)
person = lambda x, y, k, fill, more="": (
    f'<g transform="translate({x} {y}) scale({k})"><circle r="78" cy="-72" fill="{fill}" {more}/><path d="M-150 168c0-104 56-158 150-158s150 54 150 158z" fill="{fill}" {more}/></g>'
)
SHIELD = "M256 68l160 54c6 150-38 254-160 322C134 376 90 272 96 122z"
BOLT = "M286 70L132 284h104l-26 158 170-222H268z"
PIN = "M256 64c-86 0-150 64-150 146 0 104 108 190 150 238 42-48 150-134 150-238 0-82-64-146-150-146z"
PLANE = "M256 56c-24 0-36 34-36 70v74L70 296v44l150-44v84l-42 34v34l78-22 78 22v-34l-42-34v-84l150 44v-44L292 200v-74c0-36-12-70-36-70z"
HEART = "M256 428C150 346 76 284 76 198c0-60 46-104 100-104 34 0 62 18 80 46 18-28 46-46 80-46 54 0 100 44 100 104 0 86-74 148-180 230z"
BELL = "M256 76c-78 0-124 56-124 134 0 74-22 106-44 138h336c-22-32-44-64-44-138 0-78-46-134-124-134z"
PAPER = path(PAGE, "{l}") + path("M292 76l92 92h-64c-15 0-28-13-28-28z", "{s}")  # a file; its kind stands on it
arrow = lambda d, c, w=34: line(d, c, w)

SETTINGS = {
    "applications": (
        "Apps",
        PURPLE,
        box(84, 84, 156, 156, 44, "{l}")
        + box(272, 84, 156, 156, 44, "{l}")
        + box(84, 272, 156, 156, 44, "{l}")
        + scales(box(272, 272, 156, 156, 44, "#000"), 260, 270, 430, 430, 42),
    ),
    "accounts": (
        "Accounts",
        ORANGE,
        box(56, 112, 400, 288, 48, "{l}")
        + '<clipPath id="q"><rect x="92" y="150" width="148" height="212" rx="28"/></clipPath><g clip-path="url(#q)">'
        + box(92, 150, 148, 212, 28, "{a}")
        + person(166, 300, 0.46, "{g}")
        + "</g>"
        + line("M284 196h124M284 256h124M284 316h72", "{s}", 22),
    ),
    "looks": (
        "Theme and Wallpaper",
        PINK,
        box(66, 92, 330, 300, 46, "{l}")
        + '<clipPath id="f"><rect x="92" y="118" width="278" height="248" rx="26"/></clipPath><g clip-path="url(#f)"><rect x="92" y="118" width="278" height="248" fill="{g}"/><circle cx="160" cy="182" r="30" fill="{y}"/><path d="M70 390l130-140 150 140z" fill="{s}"/></g>'
        + turn(
            40,
            box(330, 96, 52, 190, 24, "{l}", edge)
            + path("M318 276h76v34h-76z", "{s}")
            + path("M318 310h76c8 60-8 96-38 120-30-24-46-60-38-120z", "{a}")
            + f'<path d="M318 310h76c8 60-8 96-38 120-30-24-46-60-38-120z" fill="none" {edge}/>',
            356,
            260,
        ),
    ),
    "ambiences": (
        "Ambiences",
        PURPLE,
        path(
            "M262 76C150 76 70 156 70 260s82 180 180 180c34 0 46-22 40-48-8-34 8-62 46-62h44c38 0 62-26 62-66 0-106-76-188-180-188z",
            "{l}",
        )
        + circle(168, 222, 32, "#F77B93")
        + circle(236, 152, 32, "#E0AF68")
        + circle(326, 168, 32, "#9ECE6A")
        + circle(178, 320, 32, "#7AA2F7"),
    ),
    "display": (
        "Display",
        BLUE,
        phone(
            circle(256, 248, 38, "{y}")
            + "".join(
                f'<rect x="247" y="166" width="18" height="30" rx="9" fill="{{y}}" transform="rotate({a} 256 248)"/>'
                for a in range(0, 360, 45)
            )
        ),
    ),
    "sounds": (
        "Sounds",
        PINK,
        path(
            "M76 206c0-18 14-32 32-32h62l92-76c16-12 38-2 38 20v276c0 22-22 32-38 20l-92-76h-62c-18 0-32-14-32-32z",
            "{l}",
        )
        + line("M350 194c30 34 30 90 0 124M396 146c58 62 58 158 0 220", "{a}", 34),
    ),
    "gestures": (
        "Gestures",
        PURPLE,
        circle(234, 146, 92, "{b}")
        + circle(234, 146, 62, "{a}")
        + f'<path d="M196 310V150c0-50 76-50 76 0v106l112 26c34 8 52 34 46 68l-12 62c-6 32-28 48-60 48H262c-26 0-44-10-60-32l-78-104c-26-36 18-72 50-42z" fill="{{l}}" {edge}/>',
    ),
    "events": (
        "Notifications",
        YELLOW,
        path(BELL, "{l}")
        + circle(256, 388, 46, "{a}")
        + path("M76 336h360v34H76z", "{s}")
        + circle(374, 132, 58, "{a}", edge),
    ),
    "lockscreen": (
        "Lock Screen",
        TEAL,
        phone(line("M222 250v-30c0-44 68-44 68 0v30", "{l}", 16) + box(204, 244, 104, 84, 20, "{a}")),
    ),
    "topmenu": (
        "Controls",
        BLUE,
        box(76, 92, 360, 146, 73, "{l}")
        + circle(363, 165, 52, "{a}")
        + box(76, 274, 360, 146, 73, "{s}")
        + circle(149, 347, 52, "{g}"),
    ),
    "wlan": (
        "Wi-Fi",
        BLUE,
        line("M74 214c104-100 260-100 364 0M136 284c70-66 170-66 240 0", "{a}", 46) + circle(256, 372, 50, "{l}"),
    ),
    "bluetooth": (
        "Bluetooth",
        BLUE,
        scales('<ellipse cx="256" cy="256" rx="134" ry="188"/>', 110, 70, 400, 440, 46)
        + line("M186 190l140 128-70 68V126l70 68-140 128", "{g}", 52)
        + line("M186 190l140 128-70 68V126l70 68-140 128", "{l}", 28),
    ),
    "mobile": (
        "Mobile Network",
        GREEN,
        box(72, 316, 72, 110, 24, "{l}")
        + box(170, 244, 72, 182, 24, "{l}")
        + box(268, 168, 72, 258, 24, "{l}")
        + scales(box(366, 86, 72, 340, 24, "#000"), 350, 90, 440, 430, 40),
    ),
    "multisim": (
        "SIM Cards",
        GREEN,
        path("M124 112c0-24 18-42 42-42h132l90 90v240c0 24-18 42-42 42H166c-24 0-42-18-42-42z", "{l}")
        + box(172, 228, 168, 160, 30, "{a}")
        + line("M172 308h168M256 228v160", "{e}", 12),
    ),
    "tethering": (
        "Hotspot",
        TEAL,
        line(
            "M130 392c-82-70-82-202 0-272M382 392c82-70 82-202 0-272M186 336c-46-46-46-114 0-160M326 336c46-46 46-114 0-160",
            "{a}",
            34,
        )
        + circle(256, 256, 54, "{l}"),
    ),
    "flight": (
        "Airplane Mode",
        ORANGE,
        turn(45, path(PLANE, "{l}") + path("M220 200L70 296v44l150-44zM292 200l150 96v44l-150-44z", "{a}")),
    ),
    "vpn": (
        "VPN",
        PURPLE,
        path(SHIELD, "{l}")
        + scales(path("M256 110l122 40c2 112-30 192-122 250z", "#000"), 240, 110, 390, 400, 44)
        + circle(256, 236, 40, "{k}")
        + path("M238 250h36l14 84h-64z", "{k}"),
    ),
    "usb": (
        "USB",
        GREY,
        box(176, 62, 160, 120, 18, "{s}")
        + box(206, 98, 28, 44, 6, "{k}")
        + box(278, 98, 28, 44, 6, "{k}")
        + path("M136 176h240v90c0 60-40 96-84 96h-72c-44 0-84-36-84-96z", "{l}")
        + line("M256 362v84", "{a}", 34),
    ),
    "nfc": (
        "NFC",
        BLUE,
        turn(-12, box(64, 112, 230, 300, 40, "{l}") + box(64, 178, 230, 48, 0, "{s}"), 180, 262)
        + line("M318 190c32 42 32 92 0 134M364 152c54 62 54 148 0 210M410 118c74 84 74 194 0 278", "{a}", 26),
    ),
    "gps_and_location": (
        "Location",
        RED,
        scales(path(PIN, "#000"), 100, 60, 420, 450, 46) + circle(256, 210, 82, "{l}") + eye(256, 210, 42),
    ),
    "battery": (
        "Battery",
        GREEN,
        box(48, 152, 382, 208, 54, "{l}")
        + box(442, 214, 30, 84, 15, "{l}")
        + box(78, 182, 322, 148, 32, "{g}")
        + scales(box(78, 182, 232, 148, 32, "#000"), 70, 180, 310, 330, 40),
    ),
    "storage": (
        "Storage",
        ORANGE,
        path("M84 132v248c0 88 344 88 344 0V132z", "{l}")
        + scales(path("M84 226c30 60 314 60 344 0v96c-30 60-314 60-344 0z", "#000"), 80, 230, 430, 370, 36)
        + '<ellipse cx="256" cy="132" rx="172" ry="62" fill="{s}"/><ellipse cx="256" cy="128" rx="172" ry="58" fill="{l}"/><ellipse cx="256" cy="128" rx="60" ry="18" fill="{s}"/>',
    ),
    "users": (
        "Users",
        GREY,
        circle(256, 256, 186, "{a}")
        + '<clipPath id="q"><circle cx="256" cy="256" r="160"/></clipPath><g clip-path="url(#q)">'
        + circle(256, 256, 160, "{g}")
        + person(256, 296, 1, "{l}")
        + "</g>",
    ),
    "date_time": (
        "Date and Time",
        PURPLE,
        box(66, 84, 310, 310, 48, "{l}")
        + scales(path("M66 172v-40c0-27 21-48 48-48h214c27 0 48 21 48 48v40z", "#000"), 60, 90, 380, 170, 36)
        + line("M114 228h60M114 290h60M206 228h60", "{s}", 24)
        + circle(338, 338, 106, "{g}")
        + circle(338, 338, 92, "{l}")
        + line("M338 286v52l38 24", "{k}", 18),
    ),
    "language_and_region": (
        "Language and Region",
        TEAL,
        box(204, 208, 244, 214, 48, "{a}")
        + path("M380 410h56v60z", "{a}")
        + letter("Я", 336, 372, 150, "{k}")
        + box(60, 78, 250, 220, 48, "{l}", edge)
        + path("M96 284h62l-62 60z", "{l}")
        + letter("A", 184, 240, 156, "{k}"),
    ),
    "sailfishos": (
        "Sailfish OS",
        TEAL,
        path("M246 70v250H104C116 208 168 126 246 70z", "{l}")
        + path("M276 130c72 46 116 110 128 190H276z", "{a}")
        + scales(path("M66 350h380c-20 64-72 92-190 92S86 414 66 350z", "#000"), 60, 360, 450, 440, 34),
    ),
    "text_input": (
        "Text Input",
        BLUE,
        box(44, 124, 424, 264, 48, "{l}")
        + "".join(box(82 + 74 * c, 162 + 62 * r, 52, 42, 14, "{s}") for r in range(2) for c in range(5))
        + box(82, 292, 52, 52, 16, "{s}")
        + box(156, 292, 200, 52, 20, "{a}")
        + box(378, 292, 52, 52, 16, "{s}"),
    ),
    "backup": (
        "Backup",
        CYAN,
        f'<g transform="translate(0 -18)">{path(CLOUD, "{l}")}</g>'
        + line("M256 438V262M184 326l72-72 72 72", "{g}", 62)
        + line("M256 438V262M184 326l72-72 72 72", "{a}", 36),
    ),
    "developer_mode": (
        "Developer Tools",
        ORANGE,
        line("M170 152L66 256l104 104M342 152l104 104-104 104", "{l}", 42) + line("M292 112l-72 288", "{a}", 42),
    ),
    "device_lock": (
        "Device Lock",
        RED,
        line("M166 236v-58c0-120 180-120 180 0v58", "{l}", 42)
        + scales(box(106, 222, 300, 220, 52, "#000"), 100, 220, 410, 440, 46)
        + circle(256, 322, 44, "{l}")
        + eye(256, 322, 26),
    ),
    "pin_code": (
        "PIN Code",
        GREEN,
        "".join(
            circle(134 + 122 * c, 134 + 122 * r, 44, "{a}" if (r, c) in ((0, 0), (1, 1), (1, 2)) else "{l}")
            for r in range(3)
            for c in range(3)
        ),
    ),
    "fingerprint": (
        "Fingerprint",
        PINK,
        line("M124 330c-34-160 40-236 132-236s166 76 132 236", "{l}", 28)
        + line(
            "M180 384c-40-150 0-226 76-226s116 76 76 226M256 222c-30 0-34 34-28 84 4 40 8 70 20 112M300 264c4 50-2 92-12 130",
            "{a}",
            28,
        ),
    ),
    "encryption": (
        "Encryption",
        YELLOW,
        turn(
            -45,
            line("M256 256h206M396 256v66M452 256v50", "{l}", 42)
            + scales(circle(170, 256, 112, "#000"), 60, 140, 280, 370, 42)
            + circle(170, 256, 112, "none", 'stroke="{l}" stroke-width="20"')
            + circle(142, 256, 32, "{g}"),
        ),
    ),
    "certificates": (
        "Certificates",
        BLUE,
        box(60, 92, 392, 270, 44, "{l}")
        + line("M112 160h220M112 222h150M112 284h100", "{s}", 22)
        + path("M300 320l-20 132 72-36 72 36-20-132z", "{b}")
        + scales(circle(352, 296, 80, "#000"), 260, 210, 440, 380, 32)
        + circle(352, 296, 34, "{l}"),
    ),
    "emergency": (
        "Emergency",
        RED,
        line("M256 58v44M118 108l28 34M394 108l-28 34M64 226l42 14M448 226l-42 14", "{y}", 26)
        + scales(path("M140 358V266c0-154 232-154 232 0v92z", "#000"), 130, 150, 380, 360, 42)
        + box(92, 350, 328, 84, 34, "{l}")
        + line("M200 262c4-34 24-54 56-56", "{w}", 18),
    ),
    "sideloading": (
        "Untrusted Software",
        YELLOW,
        path("M70 160l186 88v204L70 360z", "{l}")
        + path("M256 248l186-88v200l-186 92z", "{s}")
        + path("M256 64l186 96-186 88-186-88z", "{w}")
        + path("M163 112l93-48 93 48-186 92z", "{w}")
        + path("M186 100l60-31 186 90-60 33z", "{a}")
        + path("M372 192l60-33v68l-60 30z", "{b}"),
    ),
    "privacy_switch": (
        "Privacy",
        PURPLE,
        path("M150 226l30-110c6-22 26-32 46-24 20 8 40 8 60 0 20-8 40 2 46 24l30 110z", "{a}")
        + line("M72 242h368", "{l}", 34)
        + circle(166, 344, 66, "{l}")
        + circle(346, 344, 66, "{l}")
        + line("M226 334c20-14 40-14 60 0", "{l}", 22)
        + eye(166, 344, 34)
        + eye(346, 344, 34),
    ),
    "about_device": (
        "About Device",
        BLUE,
        circle(256, 256, 186, "{l}") + circle(256, 160, 32, "{a}") + line("M218 240h42v116M212 360h92", "{k}", 34),
    ),
    "android": (
        "Android",
        GREEN,
        line("M146 104l46 84M366 104l-46 84", "{l}", 26)
        + scales(path("M60 372c0-250 392-250 392 0z", "#000"), 50, 190, 460, 380, 48)
        + circle(166, 296, 32, "{l}")
        + circle(346, 296, 32, "{l}")
        + eye(166, 296, 20)
        + eye(346, 296, 20),
    ),
    "datacounters": (
        "Data Counters",
        TEAL,
        line("M110 366a172 172 0 1 1 292 0", "{l}", 46)
        + line("M110 366a172 172 0 0 1 60-262", "{a}", 46)
        + line("M256 284l70-84", "{l}", 28)
        + eye(256, 290, 40),
    ),
    "reset": (
        "Reset Device",
        RED,
        line("M404 178a168 168 0 1 0 18 116", "{l}", 46)
        + path("M446 76v140H306z", "{a}")
        + '<path d="M446 76v140H306z" fill="none" stroke="{a}" stroke-width="24" stroke-linejoin="round"/>',
    ),
    "transferui": (
        "Transfers",
        BLUE,
        line("M88 182h308M316 98l88 84-88 84", "{l}", 44)
        + line("M424 338H116M196 254l-88 84 88 84", "{g}", 70)
        + line("M424 338H116M196 254l-88 84 88 84", "{a}", 44),
    ),
    "utilities": (
        "Utilities",
        PINK,
        scales(path(HEART, "#000"), 70, 90, 440, 430, 46)
        + line("M60 262h112l42-76 62 148 42-72h134", "{g}", 48)
        + line("M60 262h112l42-76 62 148 42-72h134", "{l}", 26),
    ),
}
kind = lambda mark: PAPER + mark
FILES = {
    "file-image": (
        "Photo",
        BLUE,
        box(56, 96, 400, 320, 50, "{l}")
        + '<clipPath id="f"><rect x="86" y="126" width="340" height="260" rx="28"/></clipPath><g clip-path="url(#f)"><rect x="86" y="126" width="340" height="260" fill="{g}"/><circle cx="168" cy="200" r="36" fill="{y}"/>'
        + path("M60 410l132-124 94 110z", "{s}")
        + path("M170 400l146-170 140 170z", "{a}")
        + "</g>",
    ),
    "file-video": (
        "Video",
        PINK,
        box(52, 176, 408, 254, 46, "{l}")
        + scales(box(52, 88, 408, 74, 20, "#000", 'transform="rotate(-8 60 160)"'), 40, 30, 470, 190, 34)
        + path("M222 244c0-14 14-22 26-14l82 58c10 8 10 20 0 28l-82 58c-12 8-26 0-26-14z", "{a}"),
    ),
    "file-audio": ("Music", ORANGE, A["mediaplayer"][2]),
    "file-document": ("Document", TEAL, kind(line("M170 236h172M170 300h172M170 364h100", "{a}", 24))),
    "downloads": (
        "Downloads",
        RED,
        line("M256 76v202M166 196l90 88 90-88", "{a}", 46)
        + path("M60 300h110l30 56h112l30-56h110v86c0 28-22 50-50 50H110c-28 0-50-22-50-50z", "{l}"),
    ),
    "file-folder": ("Folder", TEAL, A["file-manager"][2]),
    "file-pdf": ("PDF", RED, kind(box(72, 252, 300, 122, 30, "{a}", edge) + letter("PDF", 222, 344, 92, "{k}"))),
    "file-spreadsheet": (
        "Spreadsheet",
        GREEN,
        kind(box(158, 222, 196, 170, 22, "{a}") + line("M158 278h196M158 334h196M224 222v170M290 222v170", "{l}", 12)),
    ),
    "file-presentation": (
        "Presentation",
        ORANGE,
        kind(circle(256, 304, 84, "{a}") + path("M268 292V208a84 84 0 0 1 84 84z", "{k}")),
    ),
    "file-compressed": (
        "Archive",
        YELLOW,
        kind(
            "".join(box(220 if i % 2 else 256, 76 + 32 * i, 36, 32, 4, "{a}") for i in range(6))
            + box(216, 280, 80, 104, 24, "{a}")
            + box(238, 324, 36, 38, 10, "{k}")
        ),
    ),
    "file-rpm": ("Package", PURPLE, SETTINGS["sideloading"][2]),
    "file-apk": ("Android App", GREEN, SETTINGS["android"][2]),
    "file-vcard": ("Contact", ORANGE, SETTINGS["accounts"][2]),
    "file-note": ("Note", YELLOW, A["notes"][2]),
    "file-other": ("Other", GREY, kind(letter("?", 250, 366, 190, "{k}"))),
    "trash": (
        "Trash",
        GREY,
        path("M112 168h288l-24 244c-2 22-18 36-40 36H176c-22 0-38-14-40-36z", "{l}")
        + line("M204 234l8 144M308 234l-8 144M256 234v144", "{s}", 20)
        + box(84, 108, 344, 56, 26, "{a}")
        + box(198, 64, 116, 60, 24, "{a}"),
    ),
}
TALK = "M256 78c-108 0-188 72-188 164 0 54 26 98 66 128l-16 76 86-42c16 4 34 6 52 6 108 0 188-72 188-168S364 78 256 78z"
APPS = {
    "whatsapp": (
        "WhatsApp",
        GREEN,
        scales(path(TALK, "#000"), 60, 70, 450, 450, 48)
        + f'<g transform="translate(112 94) scale(.56)">{path(HANDSET, "{l}")}</g>',
    ),
    "telegram": (
        "Telegram",
        CYAN,
        path("M62 236L426 88c20-8 34 4 30 26l-58 290c-4 24-24 30-44 16L130 266z", "{l}")
        + path("M176 290l214-140-156 176-12 94z", "{a}")
        + path("M222 420l12-94 54 44z", "{s}")
        + path("M62 236c-16 8-16 22 2 28l112 34 214-148-260 116z", "{s}"),
    ),
    "signal": (
        "Signal",
        BLUE,
        f'<path d="{TALK}" fill="none" stroke="{{a}}" stroke-width="20" stroke-dasharray="58 22" transform="translate(-10 -10) scale(1.04)"/><g transform="translate(46 44) scale(.82)">{path(TALK, "{l}")}</g>',
    ),
    "messenger": (
        "Messenger",
        PURPLE,
        scales(path(TALK, "#000"), 60, 70, 450, 450, 48) + line("M142 294l76-84 70 56 78-62", "{l}", 38),
    ),
    "discord": (
        "Discord",
        PURPLE,
        path(
            "M150 118c70-26 142-26 212 0 60 78 92 168 88 268-36 26-70 40-106 48l-28-48c-40 8-80 8-120 0l-28 48c-36-8-70-22-106-48-4-100 28-190 88-268z",
            "{l}",
        )
        + eye(186, 276, 44)
        + eye(326, 276, 44),
    ),
    "instagram": (
        "Instagram",
        PINK,
        scales(box(72, 72, 368, 368, 104, "#000"), 60, 60, 450, 450, 48)
        + "".join(
            box(116, 116, 280, 280, 80, "none", f'stroke="{c}" stroke-width="{w}"')
            + circle(256, 256, 66, "none", f'stroke="{c}" stroke-width="{w}"')
            for c, w in (("{g}", 50), ("{l}", 28))
        )
        + circle(346, 166, 20, "{l}"),
    ),
    "facebook": (
        "Facebook",
        BLUE,
        circle(256, 256, 188, "{l}") + line("M222 452V226c0-56 30-84 92-78M166 276h136", "{a}", 58),
    ),
    "x": ("X", GREY, line("M112 96l288 320", "{l}", 62) + line("M398 98L116 414", "{a}", 30)),
    "mastodon": (
        "Mastodon",
        PURPLE,
        path(
            "M256 72c-118 0-178 34-178 138 0 144 34 234 178 234 50 0 84-12 110-28l-4-44c-36 12-70 16-104 10-38-6-58-22-62-50 40 8 92 12 140 4 66-10 98-40 98-122 0-108-60-142-178-142z",
            "{l}",
        )
        + line("M170 280v-70c0-60 86-60 86 0v44M256 254v-44c0-60 86-60 86 0v70", "{a}", 32),
    ),
    "reddit": (
        "Reddit",
        ORANGE,
        line("M256 198l26-104 78 18", "{l}", 18)
        + circle(374, 114, 32, "{a}")
        + circle(96, 250, 46, "{a}")
        + circle(416, 250, 46, "{a}")
        + '<ellipse cx="256" cy="304" rx="176" ry="128" fill="{l}"/>'
        + eye(188, 284, 30)
        + eye(324, 284, 30)
        + line("M190 356c40 30 92 30 132 0", "{e}", 16),
    ),
    "youtube": (
        "YouTube",
        RED,
        scales(box(46, 116, 420, 280, 84, "#000"), 40, 110, 470, 400, 50)
        + path("M206 190c0-16 16-24 30-16l104 66c12 8 12 24 0 32l-104 66c-14 8-30 0-30-16z", "{l}"),
    ),
    "spotify": (
        "Spotify",
        GREEN,
        circle(256, 256, 188, "{l}")
        + line("M140 206c84-30 176-22 246 18M152 272c72-24 146-18 206 16M166 334c56-18 112-12 162 14", "{a}", 34),
    ),
    "netflix": (
        "Netflix",
        RED,
        path("M150 72h66v368c-22 0-44 4-66 8z", "{b}")
        + path("M296 72h66v376c-22-4-44-8-66-8z", "{b}")
        + path("M150 72h66l146 376c-24-4-44-6-66-8z", "{l}"),
    ),
    "tiktok": (
        "TikTok",
        CYAN,
        line("M282 84v240a78 78 0 1 1-78-78M282 92c8 62 46 98 108 102", "{a}", 50)
        + line("M300 96v240a78 78 0 1 1-78-78M300 104c8 62 46 98 108 102", "{l}", 34),
    ),
    "podcasts": (
        "Podcasts",
        PURPLE,
        line("M128 338a160 160 0 1 1 256 0M186 296a88 88 0 1 1 140 0", "{a}", 32)
        + circle(256, 244, 44, "{l}")
        + path("M206 344c0-24 16-38 50-38s50 14 50 38l-16 88c-4 20-14 28-34 28s-30-8-34-28z", "{l}"),
    ),
    "maps": (
        "Maps",
        GREEN,
        path("M56 152l130-50 140 50 130-50v258l-130 50-140-50-130 50z", "{l}")
        + path("M186 102l140 50v258l-140-50z", "{s}")
        + f'<g transform="translate(150 40) scale(.66)">{scales(path(PIN, "#000"), 100, 60, 420, 450, 60)}<path d="{PIN}" fill="none" stroke="{{g}}" stroke-width="18"/>{circle(256, 210, 60, "{l}")}</g>',
    ),
    "transit": (
        "Public Transport",
        TEAL,
        box(116, 60, 280, 330, 70, "{l}")
        + box(150, 124, 212, 116, 26, "{k}")
        + path("M256 124h80c14 0 26 12 26 26v64c0 14-12 26-26 26h-80z", "{g}")
        + circle(180, 316, 26, "{a}")
        + circle(332, 316, 26, "{a}")
        + line("M178 408l-42 46M334 408l42 46", "{s}", 28),
    ),
    "taxi": (
        "Taxi",
        YELLOW,
        box(210, 92, 92, 52, 16, "{a}")
        + path("M140 226l32-70c6-12 16-20 30-20h108c14 0 24 8 30 20l32 70z", "{s}")
        + path("M166 222l24-50h132l24 50z", "{k}")
        + scales(path("M62 268c0-26 20-46 46-46h296c26 0 46 20 46 46v112H62z", "#000"), 50, 220, 460, 380, 44)
        + box(62, 336, 388, 48, 10, "{l}")
        + circle(152, 388, 46, "{k}", 'stroke="{l}" stroke-width="18"')
        + circle(360, 388, 46, "{k}", 'stroke="{l}" stroke-width="18"'),
    ),
    "bank": (
        "Bank",
        BLUE,
        path("M256 66l196 106v40H60v-40z", "{l}")
        + circle(256, 154, 26, "{a}")
        + "".join(box(98 + 92 * i, 226, 40, 138, 12, "{a}" if i % 2 else "{l}") for i in range(4))
        + box(60, 378, 392, 56, 20, "{l}"),
    ),
    "wallet": (
        "Wallet",
        ORANGE,
        box(62, 108, 348, 120, 40, "{b}")
        + box(90, 84, 260, 120, 24, "{s}")
        + scales(box(56, 162, 400, 260, 52, "#000"), 50, 160, 460, 420, 48)
        + box(310, 246, 160, 92, 40, "{l}")
        + eye(354, 292, 20),
    ),
    "shopping": (
        "Shopping",
        YELLOW,
        line("M50 100h48c16 0 24 8 28 24l46 212h218", "{l}", 30)
        + scales(path("M140 154h318l-40 148H172z", "#000"), 130, 150, 460, 310, 38)
        + circle(206, 400, 38, "{l}")
        + circle(364, 400, 38, "{l}"),
    ),
    "food": (
        "Food",
        RED,
        path("M78 236c0-200 356-200 356 0z", "{a}")
        + "".join(box(x, y, 26, 14, 7, "{l}") for x, y in ((170, 150), (250, 122), (322, 160), (222, 186)))
        + line("M66 262c32 30 64 30 95 0s64 30 95 0 64 30 95 0 64 30 95 0", "#9ECE6A", 28)
        + box(78, 300, 356, 48, 20, "{e}")
        + path("M78 364h356c0 48-32 76-80 76H158c-48 0-80-28-80-76z", "{l}"),
    ),
    "authenticator": (
        "Authenticator",
        TEAL,
        path(SHIELD, "{l}")
        + scales(path("M256 112l120 40c2 108-30 184-120 244-90-60-122-136-120-244z", "#000"), 130, 110, 380, 400, 44)
        + line("M188 254l48 50 94-104", "{l}", 40),
    ),
    "passwords": ("Passwords", GREEN, SETTINGS["encryption"][2]),
    "cloud": (
        "Cloud",
        BLUE,
        path(CLOUD, "{l}")
        + scales(
            path(
                "M74 322c0 48 40 86 92 86h220c42 0 76-32 76-74 0-8-1-15-4-22-60 34-110-18-176 2-70 22-130 34-208 8z",
                "#000",
            ),
            70,
            310,
            470,
            420,
            34,
        ),
    ),
    "translate": ("Translate", TEAL, SETTINGS["language_and_region"][2]),
    "news": (
        "News",
        RED,
        path("M390 170h40c20 0 34 14 34 34v172c0 34-20 54-52 54H300z", "{s}")
        + box(58, 84, 338, 346, 44, "{l}")
        + scales(box(98, 126, 258, 110, 22, "#000"), 90, 120, 360, 240, 36)
        + line("M110 284h234M110 336h234M110 386h130", "{s}", 20),
    ),
    "books": (
        "Books",
        ORANGE,
        path("M256 126c-50-34-120-44-196-36v290c76-8 146 2 196 36z", "{l}")
        + path("M256 126c50-34 120-44 196-36v290c-76-8-146 2-196 36z", "{s}")
        + path("M330 82h66v150l-33-30-33 30z", "{a}")
        + line("M106 170c36 0 72 6 102 18M106 232c36 0 72 6 102 18M106 294c36 0 72 6 102 18", "{s}", 16),
    ),
    "games": (
        "Games",
        PURPLE,
        path(
            "M150 138h212c62 0 92 48 104 130l14 92c8 60-64 88-98 36l-30-48H160l-30 48c-34 52-106 24-98-36l14-92c12-82 42-130 104-130z",
            "{l}",
        )
        + line("M166 196v92M120 242h92", "{k}", 30)
        + circle(352, 204, 24, "{a}")
        + circle(398, 246, 24, "{a}")
        + circle(306, 246, 24, "{a}")
        + circle(352, 288, 24, "{a}"),
    ),
    "fitness": (
        "Fitness",
        RED,
        line("M152 256h208", "{l}", 38)
        + box(96, 136, 72, 240, 30, "{a}")
        + box(344, 136, 72, 240, 30, "{a}")
        + box(50, 184, 48, 144, 22, "{l}")
        + box(414, 184, 48, 144, 22, "{l}"),
    ),
    "assistant": (
        "AI Chat",
        PINK,
        scales(path(TALK, "#000"), 60, 70, 450, 450, 48)
        + path("M256 134c12 72 38 98 108 110-70 12-96 38-108 110-12-72-38-98-108-110 70-12 96-38 108-110z", "{l}"),
    ),
    "meetings": (
        "Video Calls",
        BLUE,
        box(48, 130, 292, 252, 58, "{l}")
        + path("M362 226l78-54c14-10 28-2 28 14v140c0 16-14 24-28 14l-78-54z", "{a}")
        + person(194, 296, 0.52, "{g}"),
    ),
    "compass": (
        "Compass",
        RED,
        circle(256, 256, 190, "{l}")
        + circle(256, 256, 152, "{g}")
        + turn(38, path("M256 124l46 132h-92z", "{a}") + path("M256 388l46-132h-92z", "{l}"))
        + circle(256, 256, 18, "{k}"),
    ),
}
GROUPS = (("settings", "Settings", SETTINGS), ("files", "Files and Storage", FILES), ("known", "Other Apps", APPS))
