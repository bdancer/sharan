# /// script
# dependencies = ["fonttools", "uharfbuzz", "pillow", "resvg-py"]
# ///
"""uv run data.py [step ...]      everything the keyboard knows, made from public sources. What is downloaded stays in ../build/keyboard-data.
layouts   layouts.js, layouts.txt     the rows, held letters and signs of every layout: Unicode CLDR 41 keyboards (android)
words     words/<code>.txt, -next.txt word lists of the Android keyboard (AOSP LatinIME, Apache-2.0); where it has none, the words of
                                      Common Voice's sentences (CC0), which also say what comes after a word; fold.json
emoji     emojis.js, emoji/           the list (Unicode emoji-test), names to search by (CLDR annotations), pictures (Noto Color Emoji, OFL)
icons     icons/*.png                 Tabler's line drawings (MIT)
index     <folder>                    words/<code>.json as words.js reads it. Python alone, no downloads: test/inside.py runs it for the package
No step: the first four. No layout or word list is treated differently from another: what differs is in the sources."""

import base64
import collections
import gzip
import html
import io
import itertools
import json
import re
import statistics
import sys
import tarfile
import unicodedata
import urllib.error
import urllib.request
import zipfile
import zlib
from pathlib import Path

HERE = Path(__file__).resolve().parent
CACHE = HERE.parent / "build/keyboard-data"
LICENSES = HERE.parent / "licenses"
MOST = 50000  # words of a list
PACKED = 40000  # of them go to the phone, the most used ones, each with the three words that follow it most: the package has a limit
ENOUGH = 0.75  # of the words of sentences that were kept aside must be in a counted list, or there is no list
FEWEST = 10000  # words of a counted list
PICTURE = 64  # an emoji, in pixels
ANDROID = "https://android.googlesource.com/platform/packages/inputmethods/LatinIME/+/refs/heads/main/"
CLDR = "https://raw.githubusercontent.com/unicode-org/cldr-json/main/"
NOTO = "https://raw.githubusercontent.com/googlefonts/noto-emoji/v2.047/"
TABLER = "https://raw.githubusercontent.com/tabler/tabler-icons/v3.31.0/icons/"
ICONS = [
    "outline/backspace",
    "outline/world",
    "outline/mood-smile",
    "outline/corner-down-left",
    "outline/search",
    "outline/x",
    "outline/clipboard",
    "outline/clock",
    "outline/paw",
    "outline/tools-kitchen-2",
    "outline/ball-football",
    "outline/car",
    "outline/bulb",
    "outline/heart",
    "outline/flag",
    "outline/arrow-big-up",
    "filled/arrow-big-up",
    "filled/arrow-big-up-line",
]


def get(url, name=None):
    """What is at the address; with a name it is kept"""
    file = CACHE / name if name else None
    if file and file.exists():
        return file.read_bytes()
    print("get", url, flush=True)
    data = urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "data.py"})).read()
    if file:
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_bytes(data)
    return data


def write(name, text):
    (HERE / name).parent.mkdir(parents=True, exist_ok=True)
    (HERE / name).write_text(text, encoding="utf-8", newline="\n")


def language(code):
    return code.split("-")[0]


def codes():
    return [l.split("\t")[0] for l in (HERE / "layouts.txt").read_text(encoding="utf-8").splitlines()]


# ---------- layouts ----------


def keymaps(text):
    """{modifiers: {row letter: [(key, [held ...]), ...]}} of one of CLDR's files"""
    plain = lambda s: html.unescape(re.sub(r"\\u\{(\w+)\}", lambda m: chr(int(m[1], 16)), s))
    maps = {}
    for _, modifiers, body in re.findall(r'<keyMap( modifiers="([^"]*)")?>(.*?)</keyMap>', text, re.DOTALL):
        rows = collections.defaultdict(list)
        for row, to, _, more in re.findall(r'<map iso="(\w)\d\d" to="([^"]*)"( longPress="([^"]*)")?', body):
            rows[row].append((plain(to), [plain(m) for m in more.split(" ") if m]))
        maps[modifiers.split(" ")[0]] = rows
    return maps


def own_name(code, top):
    """What the layout's language calls itself; a variant has its region or its first keys behind it"""
    short, _, part = code.partition("-")
    names = lambda kind: json.loads(
        get(f"{CLDR}cldr-json/cldr-localenames-full/main/{short}/{kind}.json", f"names/{short}-{kind}.json")
    )["main"][short]["localeDisplayNames"][kind]
    name = names("languages")[short]
    name = name[0].title() + name[1:]
    if part.isupper():
        return f"{name} ({names('territories')[part]})"
    return f"{name} ({''.join(top[:6]).upper()})" if part else name


def letters(short):
    """What a language is written with, as CLDR lists it, in small letters"""
    text = json.loads(
        get(f"{CLDR}cldr-json/cldr-misc-full/main/{short}/characters.json", f"names/{short}-characters.json")
    )["main"][short]["characters"]
    text = re.sub(r"\\u([0-9A-Fa-f]{4})", lambda m: chr(int(m[1], 16)), text["exemplarCharacters"][1:-1])
    found = set()
    for t in re.findall(r"\{[^}]*\}|\\.|.-.|\S", text):
        found |= (
            {chr(c) for c in range(ord(t[0]), ord(t[2]) + 1)}
            if len(t) == 3 and t[1] == "-"
            else set(t.strip("{}").replace("\\", ""))
        )
    return {c.lower() for c in found if unicodedata.category(c).startswith("L")}


def lacking(code, base, shift):
    """The letters of the layout's language that it cannot type, held keys counted"""
    typed = "".join(
        k for m in (base, shift or {}) for r in m if r != "A" for k, more in m[r] for k in [k, *more]
    ).lower()
    have = set(typed) | set(unicodedata.normalize("NFD", typed)) | set("'’ʼ")
    return sorted(
        c for c in letters(language(code)) if not set(unicodedata.normalize("NFD", c)) <= have and c not in have
    )


def good(code, base, shift):
    return not lacking(code, base, shift) and all(7 <= len(base[r]) <= 12 for r in base if r != "A")


def accents(code, base, shift):
    """A letter with an accent that has no key goes on its plain letter, held"""
    for c in lacking(code, base, shift):
        for r in base:
            for k, more in base[r] if r != "A" else []:
                if k == unicodedata.normalize("NFD", c)[0] and len(c) == 1:
                    more.append(c)
                    next((m for s, m in (shift or {}).get(r, []) if s == k.upper()), []).append(c.upper())
    return base, shift


def desk(file, phone):
    """The rows, plain and with Shift, of one of CLDR's layouts for keyboards with real keys: the keys with letters only, and what
    the phone's layout had on held keys stays there"""
    lettered = lambda k: k != "" and unicodedata.category(k[0])[0] in "LM"
    plain = lambda s: html.unescape(re.sub(r"\\u\{(\w+)\}", lambda m: chr(int(m[1], 16)), s))
    maps = re.findall(
        r'<keyMap(?: modifiers="shift[^"]*")?>(.*?)</keyMap>', file.read_text(encoding="utf-8"), re.DOTALL
    )[:2]
    keys = [dict(re.findall(r'<map iso="([B-E]\d\d)" to="([^"]*)"', body)) for body in maps]
    pairs = [(iso[0], plain(k), plain(keys[1].get(iso, k))) for iso, k in sorted(keys[0].items())]
    pairs = [
        p
        for n, p in enumerate(pairs)
        if (lettered(p[1]) or lettered(p[2])) and p[1] not in [q[1] for q in pairs[n + 1 :]]
    ]
    held = {k: m for r in phone if r != "A" for k, m in phone[r] if m}
    base = {
        **{r: [(k, list(held.get(k, []))) for row, k, _ in pairs if row == r] for r in {p[0] for p in pairs}},
        "A": phone["A"],
    }
    upper = lambda k, s: [m.upper() for m in held.get(k, [])] if s == k.upper() else []
    return base, {r: [(s, upper(k, s)) for row, k, s in pairs if row == r] for r in base if r != "A"}


def layouts():
    folder = CACHE / "cldr-keyboards"
    if not folder.exists():
        zipfile.ZipFile(io.BytesIO(get("https://unicode.org/Public/cldr/41/cldr-keyboards-41.0.zip"))).extractall(
            folder
        )
    (LICENSES / "Unicode-CLDR-41.txt").write_bytes((folder / "LICENSE.txt").read_bytes())
    lists = {p.stem for p in (HERE / "words").glob("*.txt") if not p.stem.endswith("-next")}
    found = {p.stem[6:] for p in (HERE / "emoji").glob("names-*.txt")}
    out = {}
    for file in sorted((folder / "keyboards/android").glob("*-t-k0-android*.xml")):
        if "dpi" in file.name:
            continue
        code = file.name.replace("-t-k0-android", "").replace(".xml", "")
        maps = keymaps(file.read_text(encoding="utf-8"))
        base, shift, signs = maps[""], maps.get("shift"), maps.get("opt", {})
        accents(code, base, shift)
        if not good(code, base, shift):
            # CLDR's layout for phones lacks letters of its own language: then the one of its layouts for keyboards with real keys
            # that has them all and is most like the phone's
            same = lambda b, phone=base: sum(
                k in [p for p, _ in phone.get(r, [])] for r in b if r != "A" for k, _ in b[r]
            )
            others = [
                accents(code, *desk(f, base))
                for f in sorted((folder / "keyboards/windows").glob(f"{code}-t-k0-windows*.xml"))
            ]
            base, shift = max((o for o in others if good(code, *o)), key=lambda o: same(o[0]), default=(base, shift))
        letters_ = sorted(r for r in base if r != "A")[::-1]
        rows = [[k for k, _ in base[r]] for r in letters_]
        one = {"name": own_name(code, rows[0]), "rows": rows, "more": {k: m for r in letters_ for k, m in base[r] if m}}
        if shift:  # written out only where it is not what capital letters are everywhere
            upper = [[k for k, _ in shift[r]] for r in letters_]
            if upper != [[k.upper() for k in r] for r in rows]:
                one["upper"] = upper != rows and upper
            more = {k: m for r in letters_ for k, m in shift[r] if m}
            if more != {k.upper(): [m.upper() for m in l] for k, l in one["more"].items()}:
                one["moreUpper"] = more
        else:
            one["upper"] = False
        lacks = lacking(code, base, shift) or [
            f"(a row of {len(base[r])} keys)" for r in base if r != "A" and not 7 <= len(base[r]) <= 12
        ]
        if lacks:  # the same for all: a layout types every letter of its language, or it is not there
            print(code, "is left out, it cannot type", " ".join(lacks), flush=True)
            continue
        bottom = [(k, m) for k, m in base["A"] if k.strip()]
        one["comma"], one["dot"] = [bottom[0][0], *bottom[0][1]], [bottom[-1][0], *bottom[-1][1]]
        one["money"] = next((k for r in "DCB" for k, _ in signs.get(r, []) if unicodedata.category(k[0]) == "Sc"), "$")
        digits = "".join(k for k, _ in signs.get("D", []))
        one["digits"] = "" if digits.isascii() else digits
        one["words"] = code if code in lists else language(code) if language(code) in lists else ""
        one["find"] = language(code) if language(code) in found else ""
        out[code] = one
    keys = {k for l in out.values() for part in ("rows", "upper") for r in l.get(part) or [] for k in r}
    keys |= {k for l in out.values() for part in ("more", "moreUpper") for m in l.get(part, {}).values() for k in m}
    marks = "".join(sorted({k[0] for k in keys if unicodedata.category(k[0]).startswith("M")}))
    write(
        "layouts.js",
        ".pragma library\n// data: the layouts, made by data.py from the Unicode CLDR's keyboards: name, rows, held letters, comma and full stop,\n"
        "// currency, digits, and which word list and emoji names belong to it. See engine.js for what is done with them.\nvar all = {\n"
        + ",\n".join(
            f"{json.dumps(c)}: {json.dumps(l, ensure_ascii=False, separators=(',', ':'))}"
            for c, l in sorted(out.items())
        )
        + "\n}\n// what stands above or below a letter and has a key of its own: such a key shows it on a dotted circle\n"
        f"var marks = {json.dumps(marks)}\n",
    )
    write("layouts.txt", "".join(f"{c}\t{l['name']}\n" for c, l in sorted(out.items())))
    print(len(out), "layouts")


# ---------- words ----------


def fold_tables(texts):
    """Letters without what stands on them, and letters with a separate accent as one: for every character of the lists"""
    plain, whole = {"'": ""}, {}
    for c in sorted(set("".join(texts))):
        parts = unicodedata.normalize("NFD", c)
        if unicodedata.category(c).startswith("M"):
            if (
                unicodedata.combining(c) >= 10
            ):  # an accent or a vowel sign above or below; what is a letter of its own stays
                plain[c] = ""
        elif len(parts) > 1 and all(unicodedata.category(p) == "Mn" for p in parts[1:]):
            whole[parts] = c
            if c == c.lower():
                plain[c] = parts[0]
        elif c == c.lower() and c.upper().lower() != c and len(c.upper()) == 1:
            plain[c] = c.upper().lower()  # one more shape of the same small letter
    return plain, whole


def fold(text, plain, keep=""):
    return "".join(c if c in keep else plain.get(c, c) for c in text.lower())


def is_word(w):
    return (
        bool(
            re.fullmatch(
                r"[^\W\d_]+(?:['\-][^\W\d_]+)*", "".join(c for c in w if not unicodedata.category(c).startswith("M"))
            )
        )
        and len(w) < 25
    )


def spoken(lines):
    """Sentences as lists of parts without a point or comma in them, which are lists of words"""

    for l in lines:
        l = l.replace("’", "'").replace("ʼ", "'")
        marks = "".join("\ue000" if unicodedata.category(c).startswith("M") else c for c in l)
        at, parts = 0, []
        for p in re.split(
            r"[^\w\s'\-\ue000]", marks
        ):  # the marks count as letters, and are themselves again afterwards
            parts.append(
                [
                    l[at + m.start() : at + m.end()]
                    for m in re.finditer(r"(?:[^\W\d_]|\ue000)+(?:['\-](?:[^\W\d_]|\ue000)+)*", p)
                ]
            )
            at += len(p) + 1
        yield parts


def sentences():
    """{folder: lines} of Common Voice, the smallest files of a language first, up to 30 MB of each"""
    file = CACHE / "common-voice.tar.gz"
    if not file.exists():
        get("https://codeload.github.com/common-voice/common-voice/tar.gz/refs/heads/main", file.name)
    (LICENSES / "CommonVoice-CC0.txt").write_bytes(
        get(
            "https://raw.githubusercontent.com/common-voice/common-voice/main/server/data/LICENSE",
            "CommonVoice-LICENSE",
        )
    )
    wanted, files = {language(c) for c in codes()}, collections.defaultdict(list)
    with tarfile.open(file) as tar:
        for member in tar:
            m = re.search(r"/server/data/([^/]+)/[^/]+\.txt$", member.name)
            if m and member.isfile() and language(m[1]) in wanted and member.size < 30e6:
                files[m[1]].append((member.size, tar.extractfile(member).read()))
    out = {}
    for folder, list_ in files.items():
        lines, size = [], 0
        for n, data in sorted(list_, key=lambda t: t[0]):
            if size + n < 30e6:
                size += n
                lines += [l.strip() for l in unicodedata.normalize("NFC", data.decode("utf-8", "replace")).splitlines()]
        out[folder] = list(dict.fromkeys(l for l in lines if l))
    return out


def words():
    (HERE / "words").mkdir(exist_ok=True)
    (LICENSES / "LatinIME-Apache-2.0.txt").write_bytes(
        base64.b64decode(get(ANDROID + "NOTICE?format=TEXT", "LatinIME-NOTICE"))
    )
    renamed = json.loads(get(CLDR + "cldr-json/cldr-core/supplemental/aliases.json", "aliases.json"))["supplemental"][
        "metadata"
    ]["alias"]["languageAlias"]
    all_codes = codes()
    lists = {}
    names = re.findall(
        r'"name": "(\w+)_wordlist\.combined\.gz"', get(ANDROID + "dictionaries/?format=JSON", "LatinIME-list").decode()
    )
    for name in sorted(
        names, key=lambda n: n.replace("_", "-") not in all_codes
    ):  # first the lists that a layout names
        short, _, region = name.partition("_")
        short = renamed.get(short, {}).get("_replacement", short)
        code = f"{short}-{region}" if region else short
        if code not in all_codes and short in all_codes and short not in lists:
            code = short  # the list of a region where the layout names none
        if code not in all_codes or code in lists:
            continue
        lists[code] = name
    best = {}
    for code, name in lists.items():
        raw = gzip.decompress(
            base64.b64decode(get(f"{ANDROID}dictionaries/{name}_wordlist.combined.gz?format=TEXT", f"LatinIME-{name}"))
        ).decode()
        best[code] = {}
        for m in re.finditer(r"(?m)^ word=([^,]+),f=(\d+),(.*)$", raw):
            w, f = unicodedata.normalize("NFC", m[1]), int(m[2])
            if "offensive" not in m[3] and f and is_word(w) and f > best[code].get(w.lower(), ("", 0))[1]:
                best[code][w.lower()] = (w, f)
    ranked = [sorted((f for _, f in b.values()), reverse=True) for b in best.values()]
    usual = [
        round(statistics.median(r[n] for r in ranked if len(r) > n)) for n in range(min(MOST, max(map(len, ranked))))
    ]
    text, heldout = sentences(), lambda l: zlib.crc32(l.encode()) % 20 == 0
    by_language = collections.defaultdict(list)
    for folder, lines in text.items():
        by_language[language(folder)] += lines
    for (
        short,
        lines,
    ) in (
        by_language.items()
    ):  # a language without a list: what its sentences use, as common as the words at that place usually are
        if short in best or short not in all_codes:
            continue
        many, forms = collections.Counter(), collections.defaultdict(collections.Counter)
        for parts in spoken(l for l in lines if not heldout(l)):
            for n, w in enumerate(w for p in parts for w in p):
                if is_word(w):
                    many[w.lower()] += 1
                    forms[w.lower()][w if n else w.lower()] += (
                        1 if n else 0.1
                    )  # the first one has its capital from the sentence
        counted = {
            w: (forms[w].most_common(1)[0][0], usual[n])
            for n, (w, c) in enumerate(many.most_common(len(usual)))
            if c > 1
        }
        aside = [w.lower() for parts in spoken(l for l in lines if heldout(l)) for p in parts for w in p]
        share = sum(w in counted for w in aside) / max(1, len(aside))
        enough = share >= ENOUGH and len(counted) >= FEWEST
        print(
            f"{short}: {len(counted)} words counted, {share:.1%} of the words kept aside",
            "" if enough else "- no list",
            flush=True,
        )
        if enough:
            best[short] = counted
    for old in (HERE / "words").glob("*.txt"):
        old.unlink()
    for code, found in sorted(best.items()):
        list_ = sorted(found.values(), key=lambda t: (-t[1], t[0]))[:MOST]
        source = (
            "From the Android keyboard (AOSP LatinIME), Apache License 2.0. Shortened:"
            if code in lists
            else "Counted in the sentences of Common Voice, public domain (CC0):"
        )
        write(
            f"words/{code}.txt",
            f"# {source} word and how common it is, 0 to 255.\n" + "".join(f"{w} {f}\n" for w, f in list_),
        )
        known, after = {w.lower(): w for w, _ in list_}, collections.defaultdict(collections.Counter)
        for parts in spoken(by_language.get(language(code), [])):
            for p in parts:
                for a, b in itertools.pairwise(p):
                    if a.lower() in known and b.lower() in known:
                        after[a.lower()][known[b.lower()]] += 1
        lines = []
        for a, l in after.items():
            total, often = sum(l.values()), [(b, c) for b, c in l.most_common(8) if c > 1]
            if total > 3 and often:
                lines.append(f"{a}\t" + "\t".join(f"{b} {max(1, round(255 * c / total))}" for b, c in often) + "\n")
        write(
            f"words/{code}-next.txt",
            "# Counted in the sentences of Common Voice, public domain (CC0): what often comes after a word, and how often, of 255.\n"
            + "".join(lines),
        )
        print(code, len(list_), "words,", len(lines), "with a next word", flush=True)
    texts = [p.read_text(encoding="utf-8") for p in (HERE / "words").glob("*.txt")] + [
        p.read_text(encoding="utf-8") for p in (HERE / "emoji").glob("names-*.txt")
    ]
    plain, whole = fold_tables(texts)
    write(
        "words/fold.json",
        json.dumps({"fold": plain, "compose": whole}, ensure_ascii=False, separators=(",", ":")) + "\n",
    )


def index(out):
    """What words.js reads, see there. A letter that has a key of its own in the list's layout stays itself."""
    out.mkdir(parents=True, exist_ok=True)
    plain = json.loads((HERE / "words/fold.json").read_text(encoding="utf-8"))["fold"]
    rows = dict(
        re.findall(
            r'(?m)^"([^"]+)": \{"name":.*?"rows":(\[\[.*?\]\])', (HERE / "layouts.js").read_text(encoding="utf-8")
        )
    )
    often = lambda w, f: w + chr(0xE000 + int(f))
    for file in sorted((HERE / "words").glob("*.txt")):
        if file.stem.endswith("-next"):
            continue
        read = lambda name: [
            l for l in (HERE / f"words/{name}.txt").read_text(encoding="utf-8").splitlines() if l[0] != "#"
        ]
        keep = "".join(k for r in json.loads(rows.get(file.stem, "[]")) for k in r if len(k) == 1 and plain.get(k))
        most = sorted((l.rsplit(" ", 1) for l in read(file.stem)), key=lambda x: -int(x[1]))[:PACKED]
        list_ = sorted((fold(w, plain, keep), w.lower(), w, int(f)) for w, f in most)
        begin = {}
        for key, _, w, f in list_:
            for n in range(1, len(key)):
                begin.setdefault(key[:n], []).append((-f, w))
        after = dict(l.split("\t", 1) for l in read(f"{file.stem}-next"))
        (out / f"{file.stem}.json").write_text(
            json.dumps(
                {
                    "keep": keep,
                    "all": "".join("\n" + often(w, f) for _, _, w, f in list_),
                    "first": "".join(
                        f"\n{b}\t" + "\t".join(often(w, -f) for f, w in sorted(l)[:4])
                        for b, l in begin.items()
                        if len(l) > 40
                    )
                    + "\n",
                    "next": "".join(
                        f"\n{a}\t" + "\t".join(often(*x.rsplit(" ", 1)) for x in l.split("\t")[:3])
                        for a, l in after.items()
                    ),
                },
                ensure_ascii=False,
                separators=(",", ":"),
            ),
            encoding="utf-8",
        )


# ---------- emoji ----------


def picture(e):
    return "-".join(f"{ord(c):x}" for c in e if c != "\ufe0f")


def emoji():
    import uharfbuzz
    from fontTools.ttLib import TTFont
    from PIL import Image

    data = get(NOTO + "fonts/NotoColorEmoji.ttf", "NotoColorEmoji.ttf")
    (LICENSES / "OFL-NotoColorEmoji.txt").write_bytes(get(NOTO + "fonts/LICENSE", "NotoColorEmoji-LICENSE"))
    (LICENSES / "Unicode-3.0.txt").write_bytes(get(CLDR + "LICENSE", "cldr-json-LICENSE"))
    font, shaper = TTFont(io.BytesIO(data)), uharfbuzz.Font(uharfbuzz.Face(data))
    drawn = font["CBDT"].strikeData[0]

    def glyph(e):
        """The one drawing the font has for it, or nothing"""
        buffer = uharfbuzz.Buffer()
        buffer.add_str(e)
        buffer.guess_segment_properties()
        uharfbuzz.shape(shaper, buffer)
        name = font.getGlyphName(buffer.glyph_infos[0].codepoint)
        return drawn.get(name) if len(buffer.glyph_infos) == 1 else None

    groups, group, skin = collections.defaultdict(list), None, []
    for line in get("https://unicode.org/Public/emoji/latest/emoji-test.txt", "emoji-test.txt").decode().splitlines():
        if line.startswith("# group: "):
            group = line[9:].replace("&", "and")
        m = re.match(r"([0-9A-F ]+?) +; fully-qualified", line)
        e = "".join(chr(int(c, 16)) for c in m[1].split()) if m else ""
        if not e or group == "Component" or not glyph(e):
            continue
        tones = [c for c in e if "\U0001f3fb" <= c <= "\U0001f3ff"]
        if not tones:
            groups[group].append(e)
        elif set(tones) == {"\U0001f3fb"}:
            skin.append(e)
    plain = {picture(e) for l in groups.values() for e in l}
    skin = [e for e in skin if picture(e.replace("\U0001f3fb", "")) in plain]
    people = groups.pop("People and Body")  # one group with the faces, as everywhere
    groups = {
        ("Smileys and People" if g.startswith("Smileys") else g): (l + people if g.startswith("Smileys") else l)
        for g, l in groups.items()
    }
    icons = ["mood-smile", "paw", "tools-kitchen-2", "car", "ball-football", "bulb", "heart", "flag"]
    write(
        "emojis.js",
        ".pragma library\n// data: made by data.py from Unicode's emoji-test.txt, © Unicode, Inc.: the emoji that Noto Color Emoji draws, in groups;\n"
        "// skin: those that come in skin colors, each in the lightest\nvar groups = "
        + json.dumps(
            [{"name": g, "icon": icons[n], "list": " ".join(l)} for n, (g, l) in enumerate(groups.items())],
            ensure_ascii=False,
            indent=1,
        )
        + "\nvar skin = "
        + json.dumps(" ".join(skin), ensure_ascii=False)
        + "\n",
    )
    every = [e for l in groups.values() for e in l] + [
        e.replace("\U0001f3fb", t) for e in skin for t in "\U0001f3fb\U0001f3fc\U0001f3fd\U0001f3fe\U0001f3ff"
    ]
    (HERE / "emoji").mkdir(exist_ok=True)
    wanted = {picture(e) + ".png" for e in every}
    for old in (HERE / "emoji").glob("*.png"):
        if old.name not in wanted:
            old.unlink()
    for e in every:
        file = HERE / "emoji" / (picture(e) + ".png")
        im = Image.open(io.BytesIO(glyph(e).imageData)).convert("RGBA")
        im.thumbnail((PICTURE, PICTURE), Image.LANCZOS)
        square = Image.new("RGBA", (PICTURE, PICTURE))
        square.paste(im, ((PICTURE - im.width) // 2, (PICTURE - im.height) // 2))
        square.quantize(96, method=2).save(file, optimize=True)
    print(len(every), "pictures")
    order = [e for l in groups.values() for e in l]
    for short in sorted({language(c) for c in codes()}):
        names = {}
        for part in ("", "Derived"):
            try:
                a = json.loads(
                    get(
                        f"{CLDR}cldr-json/cldr-annotations{'-derived' if part else ''}-full/annotations{part}/{short}/annotations.json",
                        f"names/emoji-{short}{part}.json",
                    )
                )
            except urllib.error.HTTPError:
                continue
            names |= {
                picture(e): x for e, x in a["annotationsDerived" if part else "annotations"]["annotations"].items()
            }
        lines = []
        for e in order:
            x = names.get(picture(e), {})
            found = re.findall(
                r"[^\s_]+", unicodedata.normalize("NFC", " ".join(x.get("tts", []) + x.get("default", []))).lower()
            )
            if found:
                lines.append(" ".join([e, *dict.fromkeys(found)]))
        if lines:
            write(
                f"emoji/names-{short}.txt",
                "# Names from the Unicode CLDR, © Unicode, Inc.: an emoji, its name and other words for it\n"
                + "\n".join(lines)
                + "\n",
            )


def icons():
    import resvg_py
    from PIL import Image

    (HERE / "icons").mkdir(exist_ok=True)
    for name in ICONS:
        kind, _, stem = name.partition("/")
        svg = re.sub(
            r'\s(?:width|height)="24"', "", get(f"{TABLER}{name}.svg", f"tabler/{kind}-{stem}.svg").decode()
        ).replace("currentColor", "white")
        Image.open(io.BytesIO(bytes(resvg_py.svg_to_bytes(svg_string=svg, width=384, height=384)))).convert(
            "RGBA"
        ).resize((96, 96), Image.LANCZOS).save(
            HERE / "icons" / f"{stem}{'-filled' if kind == 'filled' else ''}.png", optimize=True
        )


if __name__ == "__main__":
    steps = sys.argv[1:] or [
        "layouts",
        "emoji",
        "words",
        "layouts",
        "icons",
    ]  # the layouts name their lists, the lists ask for the layouts
    if steps[0] == "index":
        index(Path(steps[1]))
    else:
        for step in steps:
            {"layouts": layouts, "words": words, "emoji": emoji, "icons": icons}[step]()
