#!/bin/sh
# Sharan Browser: why does it not start, or why is its picture wrong? Writes ~/browser-report.txt.
# No devel-su needed, and it changes nothing: the tests of the picture use empty profiles that are removed after them.
# It asks which of the two it is:
#   1  closes the browser and starts it three times for 20 seconds each: as the icon does, without Chromium's
#      sandbox, and with drawing in software.
#   2  closes the browser and starts it five times with other graphics settings, shows the browser's page about the
#      graphics, writes that page down and asks each time whether you saw the fault.
# https://sailfish.bnblab.io/#report
OUT=$HOME/browser-report.txt
RUN=$HOME/browser-report.run
LOG=$HOME/.local/share/helium
APP=/usr/lib/helium
stop() { pkill -f $APP/helium; sleep 3; pkill -9 -f $APP/helium; pkill -f wl-relais.py; sleep 1; }
logs() {
    echo "--- output"; cat "$RUN"
    echo "--- helium.log, its first 200 lines"; head -n 200 "$LOG/helium.log" 2>&1
    echo "--- relay.log"; cat "$LOG/relay.log" 2>&1
}
run() {
    echo; echo "===== $1"; shift
    "$@" > "$RUN" 2>&1 &
    sleep 20; stop
    logs
}
# Opens chrome://gpu in the browser that runs and prints its text, with the Python that the browser brings along.
page() {
    LD_LIBRARY_PATH=$APP/lib PYTHONHOME=$APP/python $APP/python/bin/python3 - <<'EOF'
import base64, json, os, socket, struct, time, urllib.request
for _ in range(60):
    try:
        new = urllib.request.Request("http://127.0.0.1:9333/json/new?chrome://gpu", method="PUT")
        tab = json.load(urllib.request.urlopen(new, timeout=5))
        break
    except OSError:
        time.sleep(0.25)
else:
    raise SystemExit("the browser did not answer")
s = socket.create_connection(("127.0.0.1", 9333), 10)
key = base64.b64encode(os.urandom(16)).decode()
path = "/" + tab["webSocketDebuggerUrl"].split("/", 3)[3]
s.sendall(f"GET {path} HTTP/1.1\r\nHost: 127.0.0.1:9333\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n"
          f"Sec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n".encode())
f = s.makefile("rb")
while f.readline().strip():
    pass
text = ""
for _ in range(40):
    ask = {"id": 1, "method": "Runtime.evaluate", "params": {"returnByValue": True,
           "expression": "document.querySelector('info-view')?.getSelectionText(true) || ''"}}
    d = json.dumps(ask).encode()
    s.sendall(struct.pack("!BBH", 0x81, 0x80 | 126, len(d)) + bytes(4) + d)
    n = f.read(2)[1]
    n = struct.unpack("!H", f.read(2))[0] if n == 126 else struct.unpack("!Q", f.read(8))[0] if n == 127 else n
    text = json.loads(f.read(n)).get("result", {}).get("result", {}).get("value", "")
    if "GL_RENDERER" in text:
        break
    time.sleep(0.25)
print(text or "the page stayed empty")
EOF
}
# The phone's graphics driver ends a program whose command line is longer than 1 KB, so each test adds little to it.
picture() {
    n=$((n+1)); name=$1; shift
    echo "Test $n of 5: look at the browser for 10 seconds, and scroll it." > /dev/tty
    sleep 2
    echo; echo "===== picture $n: $name"
    TMP=$(mktemp -d /tmp/br.XXXXXX) || exit 1
    echo '{"helium":{"crash_reporting":{"mode":0}}}' > "$TMP/Local State"
    /usr/bin/helium --remote-debugging-port=9333 --user-data-dir="$TMP" "$@" > "$RUN" 2>&1 &
    page > "$RUN.$n" 2>&1
    sleep 10; stop
    rm -rf "$TMP"
    printf "Was the picture black, or did it flicker? [y/n] " > /dev/tty; read -r saw < /dev/tty
    echo "black or flickering: $saw"
    if [ $n = 1 ]; then cat "$RUN.1"
    else
        echo "--- what differs from 1"
        diff -U 0 "$RUN.1" "$RUN.$n" | grep "^[+-]" | grep -v -E "^.(Data exported|Initialization time|[+-][+-] )"
    fi
    logs
}
echo "The browser closes now. What is wrong with it?"
echo "  1  it does not start"
echo "  2  it starts, but the picture is black, flickers or is broken"
printf "1 or 2: "; read -r what
case $what in
    1) echo "This takes about a minute and a half." ;;
    2) echo "This takes about two minutes. Come back to the Terminal after each test." ;;
    *) echo "Type 1 or 2."; exit 1 ;;
esac
{
    echo "===== phone"
    uname -srvm; cat /etc/sailfish-release /etc/hw-release 2>&1
    rpm -q sharan-browser sharan-browser-miami glibc firejail sailjail 2>&1
    echo "user namespaces: $(cat /proc/sys/user/max_user_namespaces 2>&1)"; ls /proc/self/ns/ 2>&1
    zcat /proc/config.gz 2>/dev/null | grep -E "CONFIG_(USER_NS|PID_NS|NET_NS|IPC_NS|UTS_NS|SECCOMP|SECCOMP_FILTER|NAMESPACES)[ =]|USER_NS is not"
    ls /run/display/ 2>&1; ls /vendor/lib64/egl/ 2>&1; ls /usr/lib64/libEGL* /usr/lib64/libGLESv2* 2>&1
    free -m
    stop
    if [ "$what" = 1 ]; then
        run "1: as the icon starts it, in the phone's sandbox for the app" /usr/bin/sailjail -p sharan-browser.desktop /usr/bin/helium about:blank
        run "2: outside the phone's sandbox, without Chromium's sandbox" /usr/bin/helium --no-sandbox about:blank
        run "3: as 2, drawing in software instead of the graphics chip" /usr/bin/helium --no-sandbox --use-angle=swiftshader about:blank
    else
        n=0
        picture "as it is"
        picture "websites painted by the processor" --disable-gpu-rasterization
        picture "without multisampling" --msaa_is_slow
        picture "a workaround of Android for Adreno: keep what was drawn" --disable_discard_framebuffer
        picture "a workaround of Android for Adreno: empty the driver's caches" --unbind_egl_context_to_flush_driver_caches
        rm -f "$RUN.1" "$RUN.2" "$RUN.3" "$RUN.4" "$RUN.5"
    fi
} > "$OUT" 2>&1
rm -f "$RUN"
echo "Done: $OUT"
