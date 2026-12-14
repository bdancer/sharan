"""A window as a browser has it, for the tests: the xdg-shell protocol spoken by hand, one color drawn into shared memory, no toolkit.
    python3 xdg.py --app=NAME [--color RRGGBB] [--life MS] [--tidy] [--copied]
NAME is the desktop file the home screen takes the window for. The program ends when its window is closed or after --life: at once,
as one that is killed, or with --tidy by giving back its window piece by piece first. With --copied it holds what was copied last;
and whenever it is told that something was copied, it asks for it, as a browser may."""

import array
import os
import select
import socket
import struct
import sys
import tempfile
import time

words = sys.argv[1:]
said = lambda name, otherwise: words[words.index(name) + 1] if name in words else otherwise
COLOR, LIFE = int(said("--color", "24283b"), 16), int(said("--life", "0")) / 1000
REGISTRY, READY = 2, 3
line = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
line.connect(os.path.join(os.environ["XDG_RUNTIME_DIR"], os.environ.get("WAYLAND_DISPLAY", "wayland-0")))
last, waiting = READY, b""


def new():
    global last
    last += 1
    return last


def text(words):
    data = words.encode() + b"\0"
    return struct.pack("<I", len(data)) + data + b"\0" * (-len(data) % 4)


def send(target, request, *values, file=None):
    body = b"".join(v if isinstance(v, bytes) else struct.pack("<I", v & 0xFFFFFFFF) for v in values)
    data = struct.pack("<IHH", target, request, 8 + len(body)) + body
    line.sendmsg([data], [(socket.SOL_SOCKET, socket.SCM_RIGHTS, array.array("i", [file]))] if file is not None else [])


def events(seconds=None):
    """What the home screen says: (object, event, values as bytes). Files that come along are closed: none is read here"""
    global waiting
    while True:
        if not select.select([line], [], [], seconds)[0]:
            return
        data, extra, _, _ = line.recvmsg(65536, socket.CMSG_SPACE(4 * 16))
        for _, kind, content in extra:
            if kind == socket.SCM_RIGHTS:
                for fd in array.array("i", content[: len(content) // 4 * 4]):
                    os.close(fd)
        if not data:
            sys.exit(0)  # the home screen is gone
        waiting += data
        while len(waiting) >= 8 and len(waiting) >= (size := struct.unpack_from("<H", waiting, 6)[0]):
            target, event = struct.unpack_from("<IH", waiting)
            values, waiting = waiting[8:size], waiting[size:]
            yield target, event, values


send(1, 1, REGISTRY)
send(1, 0, READY)
names = {}
for target, event, values in events():
    if target == REGISTRY and event == 0:
        name, length = struct.unpack_from("<II", values)
        names[values[8 : 8 + length - 1].decode()] = name
    if target == READY:
        break


def bind(interface):
    send(REGISTRY, 0, names[interface], text(interface), 1, made := new())
    return made


# in the order a browser makes them: the seat and its keyboard before the window
compositor, memory, shell, seat = bind("wl_compositor"), bind("wl_shm"), bind("xdg_wm_base"), bind("wl_seat")
send(seat, 1, new())  # a keyboard
send(copies := bind("wl_data_device_manager"), 1, device := new(), seat)
if "--copied" in words:
    send(copies, 0, copied := new())
    send(copied, 0, text("text/plain"))
    send(device, 1, copied, 0)
send(compositor, 0, surface := new())
send(shell, 2, role := new(), surface)
send(role, 1, window := new())
send(window, 2, text(said("--title", "Other")))
send(surface, 6)


def draw(width, height):
    with tempfile.TemporaryFile(dir=os.environ["XDG_RUNTIME_DIR"]) as file:
        file.write(struct.pack("<I", 0xFF000000 | COLOR) * (width * height))
        file.flush()
        send(memory, 0, pool := new(), width * height * 4, file=file.fileno())
    send(pool, 0, picture := new(), 0, width, height, width * 4, 1)
    send(surface, 1, picture, 0, 0)
    send(surface, 2, 0, 0, width, height)
    send(surface, 6)


size, drawn, end = (1032, 2272), None, time.time() + LIFE if LIFE else None
while True:
    for target, event, values in events(0.05):
        if target == window and event == 0 and min(asked := struct.unpack_from("<ii", values)) > 0:
            size = asked
        elif target == window and event == 1:  # closed by the home screen
            sys.exit(0)
        elif target == role and event == 0:
            send(role, 4, struct.unpack("<I", values)[0])
            if drawn != size:
                draw(*size)
                drawn = size
        elif target == shell and event == 0:
            send(shell, 3, struct.unpack("<I", values)[0])
        elif target == device and event == 5 and (offer := struct.unpack("<I", values)[0]):
            coming, going = os.pipe()  # nobody reads it: the question is what matters
            send(offer, 1, text("text/plain"), file=going)
            os.close(going)
        elif target == 1 and event == 0:
            sys.exit(f"xdg.py: the home screen refuses: {values[12:].decode(errors='replace')}")
        if end and time.time() > end:
            break
    if end and time.time() > end:
        break
if "--tidy" in words:
    for part in (window, role, surface):
        send(part, 0)
    time.sleep(0.3)
os._exit(0)
