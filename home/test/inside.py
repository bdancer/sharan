"""Runs inside the container, see ../check.py. Says what it does on stderr, its pictures go to stdout as a tar."""

import json
import os
import re
import shlex
import shutil
import subprocess
import sys
import tarfile
import time
from pathlib import Path

HOME = Path(__file__).resolve().parent.parent
OUT = Path("/tmp/out")
JOBS = 8
# the cross compilers call their own tools by name
CROSS = os.environ | {"PATH": "/opt/cross/bin:" + os.environ["PATH"]}
found = []


def say(*words):
    print(*words, file=sys.stderr, flush=True)


def run(command, quiet=False, **more):
    p = subprocess.run(
        command,
        check=False,
        cwd=HOME,
        shell=isinstance(command, str),
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        errors="replace",
        **more,
    )
    if p.returncode and not quiet:
        say(
            "\n".join(
                x
                for x in p.stdout.split("\n")
                if "undefined reference" in x or not x.startswith(("/opt/cross", "/sdk", "mkdir"))
            )[-9000:]
        )
    return p


def finding(step, text):
    found.append(step)
    say(f"FOUND {step}: {text}")


def configure(arch, kind):
    """build/<arch>-<kind> with CMakeLists.txt; again each time, which is quick when nothing changed"""
    out = f"build/{arch}-{kind}"
    return out, run(["cmake", "-S", ".", "-B", out, "-G", "Ninja", f"-DARCH={arch}", f"-DKIND={kind}"], env=CROSS)


def make(arch, kind):
    out, p = configure(arch, kind)
    if not p.returncode:
        p = run(["ninja", "-C", out, f"-j{JOBS}"], env=CROSS)
    if p.returncode:
        finding("compile", f"{arch} {kind}")


def compile():
    make("aarch64", "release")
    make("i486", "release")
    make("i486", "test")
    make("i486", "sanitize")
    p = run(
        [
            "clang",
            "-O2",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-Wno-strict-prototypes",
            "-o",
            "build/screen",
            "test/screen.c",
            "-lwayland-server",
        ]
    )
    if p.returncode:
        finding("compile", "the screen of the tests")


def board(to=None):
    """The keyboard's word lists as words.js reads them; and the keyboard as it is installed, without what made it"""
    if (
        len(list((HOME / "keyboard/words").glob("*.json"))) < 2
        and run(["python3", "keyboard/data.py", "index", "keyboard/words"]).returncode
    ):
        finding("keyboard", "no word lists")
    if to:
        skip = lambda folder, names: [
            n
            for n in names
            if n in ("data.py", "test.js") or (folder.endswith("words") and (n.endswith(".txt") or n == "VERSION"))
        ]
        shutil.copytree(HOME / "keyboard", to, ignore=skip)


def package():
    """sharan-<version>.aarch64.rpm, with the Settings app, and sharan-words-<keyboard/words/VERSION>.noarch.rpm, the
    keyboard's word lists, into the pictures' folder. Only when it is asked for.
    With ../more (root's part: updates and the look in the original apps, made by ../phone/package/pack.py, which calls this
    step) it is the package that is published. Without it the release number says so: 0.home"""
    make("aarch64", "release")
    if found:
        return
    top = Path("/tmp/package")
    root = top / "root/usr"
    for folder in ("bin", "libexec/sharan", "share/licenses/sharan-home"):
        (root / folder).mkdir(parents=True)
    tools = "/opt/cross/bin/aarch64-meego-linux-gnu-"
    run([f"{tools}strip", "-o", str(root / "bin/sharan"), "build/aarch64-release/bin/sharan-home"])
    (root / "bin/sharan-home").symlink_to("sharan")  # the start lines that 0.2.0 and older wrote name it
    shutil.copy(HOME / "install/start", root / "libexec/sharan")
    module = "qml/Sharan/Keyboard"  # for the keyboard program, see src/region.cpp
    (root / "lib64/qt5" / module).mkdir(parents=True)
    shutil.copy(HOME / "build/aarch64-release" / module / "qmldir", root / "lib64/qt5" / module)
    run(
        [
            f"{tools}strip",
            "--strip-unneeded",
            "-o",
            str(root / "lib64/qt5" / module / "libsharankeyboard.so"),
            f"build/aarch64-release/{module}/libsharankeyboard.so",
        ]
    )
    shutil.copytree(HOME / "qml", root / "share/sharan-home", ignore=shutil.ignore_patterns("keyboard"))
    board(root / "share/sharan-home/keyboard")
    for f in (HOME / "licenses").iterdir():
        shutil.copy(f, root / "share/licenses/sharan-home")
    # the word lists go into a package of their own, sharan-words; fold.json stays: the emoji search needs it too
    words = top / "words/usr/share/sharan-home/keyboard/words"
    words.mkdir(parents=True)
    for f in sorted((root / "share/sharan-home/keyboard/words").glob("*.json")):
        if f.name != "fold.json":
            shutil.move(f, words / f.name)
    (top / "words/usr/share/licenses/sharan-words").mkdir(parents=True)
    for n in ("LatinIME-Apache-2.0.txt", "CommonVoice-CC0.txt"):
        shutil.copy(HOME / "licenses" / n, top / "words/usr/share/licenses/sharan-words")
    shutil.copytree(HOME.parent / "settings", top / "root", dirs_exist_ok=True)  # made by settings/package.py
    more = HOME.parent / "more"
    defines = []
    if more.exists():
        shutil.copytree(more / "root", top / "root", dirs_exist_ok=True, symlinks=True)
        defines = [
            "--define",
            "rel 1",
            "--define",
            "more 1",
            "--define",
            f"places {(more / 'places').read_text().strip()}",
        ]
    run(["chmod", "-R", "u=rwX,go=rX", str(top / "root"), str(top / "words")])
    needed = re.findall(r"NEEDED\s+(\S+)", run([f"{tools}objdump", "-p", str(root / "bin/sharan")]).stdout)
    if not needed:
        finding("package", "the program names no libraries")
    spec = (
        (HOME / "sharan.spec")
        .read_text()
        .replace("@VERSION@", (HOME / "VERSION").read_text().strip())
        .replace("@REQUIRES@", "\n".join(f"Requires:   {n}()(64bit)" for n in needed))
    )
    (top / "sharan.spec").write_text(spec)
    p = run(
        ["rpmbuild", "-bb", "--target", "aarch64", "--define", f"_topdir {top}", *defines, str(top / "sharan.spec")]
    )
    (top / "sharan-words.spec").write_text(
        (HOME / "sharan-words.spec")
        .read_text()
        .replace("@VERSION@", (HOME / "keyboard/words/VERSION").read_text().strip())
    )
    q = run(["rpmbuild", "-bb", "--define", f"_topdir {top}", *defines[:2], str(top / "sharan-words.spec")])
    made = sorted(top.glob("RPMS/*/*.rpm"))
    if p.returncode or q.returncode or len(made) != 2:
        finding("package", "no rpm")
        return
    for rpm in made:
        shutil.copy(rpm, OUT)
        say(rpm.name)
        say(run(["rpm", "-qp", "--dump", str(rpm)]).stdout[:300])
        say(f"METRIC {'words' if rpm.name.startswith('sharan-words') else 'package'} MB={rpm.stat().st_size / 1e6:.2f}")
    held = lambda folder, part="": (
        sum(f.stat().st_size for f in folder.rglob("*") if f.is_file() and part in str(f)) / 1e6
    )
    keyboard = root / "share/sharan-home/keyboard"
    say(
        f"   the keyboard in it, before packing: {held(keyboard):.1f} MB, of which emoji {held(keyboard, '/emoji/'):.1f};"
        f" the word lists in sharan-words: {held(words):.1f}"
    )


def ours(*kinds):
    return [str(p.relative_to(HOME)) for k in kinds for p in sorted(HOME.glob(k))]


def format():
    p = run(["clang-format", "--dry-run", "-Werror", *ours("src/*.cpp", "src/*.h", "test/*.cpp")])
    if p.returncode:
        finding("format", "run clang-format -i")
    for name in ours("qml/**/*.qml", "qml/**/*.js", "test/**/*.qml", "keyboard/**/*.qml", "keyboard/*.js"):
        lines = (HOME / name).read_text(encoding="utf-8").split("\n")
        data = any(x.startswith("// data") for x in lines[:2])  # lists of names and numbers, made by a program
        if lines[-1] or len(lines) < 2 or not lines[-2].strip():
            finding("format", f"{name}: ends without exactly one new line")
        depth = 0
        for n, line in enumerate(lines, 1):
            if "\t" in line or line != line.rstrip() or "\r" in line:
                finding("format", f"{name}:{n}: tab or space at the end")
            if len(line) > 240 and not data:
                finding("format", f"{name}:{n}: {len(line)} letters, 240 are enough")
            if name.endswith(".qml") and line.strip():
                # the first letter stands where the open braces say
                inner = re.sub(r'"(\\.|[^"\\])*"|/(\\.|[^/\\\n ])+/[gi]*|//.*', "", line)
                want = depth - (1 if re.match(r"\s*[})\]]", line) else 0)
                have = len(line) - len(line.lstrip())
                if (
                    have % 4
                    and not line.lstrip().startswith(("*", ":", "?", ".", "+", "&", "|", '"'))
                    and have < 4 * want
                ):
                    finding("format", f"{name}:{n}: indent {have}")
                depth += (
                    inner.count("{")
                    + inner.count("(")
                    + inner.count("[")
                    - inner.count("}")
                    - inner.count(")")
                    - inner.count("]")
                )


def analyse():
    """clang-tidy, clazy, cppcheck, qmllint"""
    out, p = configure("aarch64", "test")
    if p.returncode:
        finding("compile", "aarch64 test")
        return
    # what CMake compiles each file with, without the compiler's own place, its output and -Werror
    commands = {
        c["file"]: shlex.split(c["command"]) for c in json.loads((HOME / out / "compile_commands.json").read_text())
    }

    def flags_of(name):
        words, flags = commands[str(HOME / name)][1:], []
        while words:
            w = words.pop(0)
            if w in ("-o", "-MT", "-MF"):
                words.pop(0)
            elif w not in ("-c", "-MD", "-Werror", str(HOME / name)) and not w.startswith(("-B", "--sysroot")):
                flags.append(w)
        return flags

    cxx = next(Path("/opt/cross/aarch64-meego-linux-gnu/include/c++").iterdir())
    head = [
        "--target=aarch64-meego-linux-gnu",
        "--sysroot=/sdk/aarch64",
        "-nostdinc++",
        "-isystem",
        str(cxx),
        "-isystem",
        f"{cxx}/aarch64-meego-linux-gnu",
    ]
    # one line of Qt 5.6 is no C++ any more for a new clang: in this container it is written as today
    traits = Path("/sdk/aarch64/usr/include/qt5/QtCore/qtypetraits.h")
    old = traits.read_text()
    traits.write_text(
        old.replace(
            "integral_constant<bool, (T(0) < T(-1))>",
            "integral_constant<bool, (__underlying_or_self(T)(0) < __underlying_or_self(T)(-1))>",
        ).replace(
            "namespace QtPrivate {",
            "#define __underlying_or_self(T) typename std::conditional_t<std::is_enum_v<T>, std::underlying_type<T>, std::type_identity<T>>::type\n#include <type_traits>\nnamespace QtPrivate {",
            1,
        )
    )
    for name in ours("src/*.cpp"):
        flags = [*head, *flags_of(name)]
        p = run(["clang-tidy", "--quiet", name, "--", *flags], quiet=True)
        if p.returncode or "warning:" in p.stdout:
            say(p.stdout[-6000:])
            finding("clang-tidy", name)
        p = run(["clazy-standalone", "--checks=level1,no-qstring-allocations", name, "--", *flags], quiet=True)
        if p.returncode or re.search(r"home/src/.*warning:", p.stdout):
            say(p.stdout[-6000:])
            finding("clazy", name)
    # text is put together by {fmt} only, and what is only read comes as a view
    for name in ours("src/*.cpp", "src/*.h", "test/*.cpp"):
        for n, line in enumerate((HOME / name).read_text(encoding="utf-8").split("\n"), 1):
            code = line.split("//")[0]
            if re.search(
                r'("|\bqt\([^;]*\)|toString\(\)|QStringLiteral\("[^"]*"\)|QLatin1String\([^)]*\)|QLatin1Char\([^)]*\)) *\+(?!\+)|\+=? *(QStringLiteral|QLatin1|std::string|")|\.arg\(|\.append\(|std::to_string|sprintf|qDebug|qWarning|QTextStream|std::c(out|err)|const std::string ?&\w* *[,)]',
                code,
            ):
                finding("text", f"{name}:{n}: {line.strip()[:120]}")
    p = run(
        [
            "cppcheck",
            "--enable=warning,performance,portability,style",
            "--error-exitcode=1",
            "--inline-suppr",
            "--library=qt",
            "--std=c++20",
            "--quiet",
            "--suppress=unknownMacro",
            "--suppress=missingInclude",
            "src",
        ]
    )
    if p.returncode:
        finding("cppcheck", "src")
    lint = [
        n
        for n in ours("qml/**/*.qml", "qml/**/*.js", "test/**/*.qml", "keyboard/**/*.qml", "keyboard/*.js")
        if not n.endswith("/test.js")
    ]
    p = run("/usr/lib64/qt5/bin/qmllint " + " ".join(lint))
    if p.returncode:
        finding("qmllint", "see above")


def secure():
    """The program lends its group: who starts it may not make it load anything, and nothing of the tests is in it"""
    for arch in ("aarch64", "i486"):
        data = (HOME / f"build/{arch}-release/bin/sharan-home").read_bytes()
        for word in (b"HomeTest", b"class QTest", b"test.cpp", b"/test"):
            if word in data:
                finding("secure", f"{word} is in the {arch} program")
    import phone

    phone.mounts()
    program = phone.SDK / "usr/bin/guard-test"
    shutil.copy(HOME / "build/i486-release/bin/sharan-home", program)
    os.chown(program, 0, 12345)
    for mode, lent in ((0o755, False), (0o2755, True)):
        program.chmod(mode)
        # Qt says where it looks for plugins, and ends because there is no such platform
        env = {
            "PATH": "/usr/bin",
            "HOME": "/tmp",
            "QT_DEBUG_PLUGINS": "1",
            "QT_QPA_PLATFORM": "nosuch",
            "QT_PLUGIN_PATH": "/evil/1",
            "QT_QPA_PLATFORM_PLUGIN_PATH": "/evil/2",
            "QT_LOGGING_TO_CONSOLE": "1",
        }
        for extra in ([], ["-platformpluginpath", "/evil/3"]):
            said = run(
                ["chroot", "--userspec=1000:1000", str(phone.SDK), "/usr/bin/guard-test", *extra], quiet=True, env=env
            ).stdout
            if "nosuch" not in said or ("/evil/" in said) == lent:
                finding("secure", f"{'with' if lent else 'without'} the group, {extra}: {said[-1500:]}")
        # in somebody's own display it has his rights only
        for extra, platform in ([], "wayland"), (["-platform", "wayland-egl"], "nosuch"), ([], "nosuch"):
            said = run(
                ["chroot", "--userspec=1000:1000", str(phone.SDK), "/usr/bin/guard-test", *extra],
                quiet=True,
                env={**env, "QT_QPA_PLATFORM": platform, "WAYLAND_DISPLAY": "nosuch", "XDG_RUNTIME_DIR": "/tmp"},
            ).stdout
            if ("without the group" in said) != (lent and "wayland" in [platform, *extra][-1]):
                finding("secure", f"{'with' if lent else 'without'} the group, {extra} {platform}: {said[-1500:]}")
    program.unlink()


def scripts():
    for name in ours("test/test_*.js"):
        if run(["node", name]).returncode:
            finding("node", name)
    board()
    p = run(["node", "keyboard/test.js", "keyboard/words"])
    say(p.stdout.strip()[-200:])
    if p.returncode:
        finding("node", "keyboard/test.js")


def interface():
    import phone

    phone.interface(OUT, say, finding)


def look():
    """Only the story without the sanitizers"""
    import phone

    phone.interface(OUT, say, finding, ["test"])


def today():
    """The pictures for compare.py. Only when they are asked for"""
    import today as scene

    scene.tell(OUT / "today", say, finding)


def profile():
    import phone

    phone.profile(OUT, say, finding)


def keyboard():
    """Sharan's keyboard in the keyboard program, tap by tap: test/keys.py. Words after it name the parts that are wanted"""
    import keys

    import phone

    board()
    (OUT / "keyboard").mkdir(exist_ok=True)
    phone.keyboard(
        OUT / "keyboard",
        say,
        finding,
        [w for w in sys.argv[1:] if w in [part.__name__ for part in (*keys.PARTS, *keys.ONLY_ON_REQUEST)]],
    )


def phone():
    """phone.tar: the test copy for a real phone, see on_phone.py. Only when it is asked for"""
    from phone import APPS, icon

    make("aarch64", "test")
    top, at = Path("/tmp/phone"), "/home/defaultuser/home-test"
    for folder in ("apps", "bin", "icons", "test", "build/aarch64-test/share"):
        (top / folder).mkdir(parents=True, exist_ok=True)
    for app in APPS.split("|"):
        name, title, *instead = app.split(" ")
        drawn = icon(name, top / "icons")
        drawn = f"{at}/icons/{name}.png" if drawn == name else drawn
        (top / f"apps/{name}.desktop").write_text(
            f"[Desktop Entry]\nType=Application\nName={title}\nIcon={drawn}\nExec={at}/bin/{name} --title {title}{' %u' * (name == 'sharan-settings')}\n"
            + "".join(f"X-Sharan-Replaces={i}.desktop\n" for i in instead)
            + "MimeType=x-scheme-handler/http;x-scheme-handler/https;text/html;\n" * ("browser" in name)
        )
        (top / f"bin/{name}").symlink_to("../build/aarch64-test/bin/client")
    shutil.copytree(
        HOME / "qml", top / "build/aarch64-test/share/sharan-home", ignore=shutil.ignore_patterns("keyboard")
    )
    board(top / "build/aarch64-test/share/sharan-home/keyboard")
    # this copy knows the made-up apps only, and nothing of the phone's device lock
    for page, now, then in (
        (
            "Compositor",
            "LauncherModel { id: launcher }",
            f'LauncherModel {{ id: launcher; directories: ["{at}/apps"] }}',
        ),
        ("Shade", '"/usr/share/applications/jolla-settings.desktop"', f'"{at}/apps/jolla-settings.desktop"'),
        ("Lock", "DeviceLock.state === DeviceLock.Unlocked", "true"),
        ("System", "DeviceLock.state === DeviceLock.Unlocked", "true"),
    ):
        file = top / f"build/aarch64-test/share/sharan-home/{page}.qml"
        text = file.read_text()
        if now not in text:
            finding("phone", f"{page}.qml has changed, so must this copy")
        file.write_text(text.replace(now, then))
    shutil.copytree(HOME / "test/qml", top / "qml-test")
    shutil.copytree(HOME / "build/aarch64-test/bin", top / "build/aarch64-test/bin")
    for name in ("Client.qml", "phone.sh", "bus.conf", "xdg.py"):
        shutil.copy(HOME / "test" / name, top / "test")
    shutil.copy(HOME / "build/aarch64-test/bin/stand-in", OUT)  # for a virtual phone
    with tarfile.open(OUT / "phone.tar", "w") as tar:
        tar.add(top, ".")


STEPS = [format, compile, package, phone, analyse, secure, scripts, look, today, interface, profile, keyboard]

if __name__ == "__main__":
    OUT.mkdir(exist_ok=True)
    sys.path.insert(0, str(HOME / "test"))
    for step in STEPS:
        if step.__name__ in sys.argv[1:] or not sys.argv[1:] and step not in (look, package, phone, today):
            t = time.time()
            before = len(found)
            step()
            say(f"{step.__name__}: {'findings' if len(found) > before else 'ok'}, {time.time() - t:.0f} s")
    if any(OUT.iterdir()):
        with tarfile.open(fileobj=sys.stdout.buffer, mode="w|") as tar:
            for f in sorted(OUT.iterdir()):
                tar.add(f, f.name)
    sys.exit(1 if found else 0)
