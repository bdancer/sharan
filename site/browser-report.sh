#!/bin/sh
# Sharan Browser: why does it not start? Writes ~/browser-report.txt. No devel-su needed, and it changes nothing.
# It closes the browser and starts it three times for 20 seconds each: as the icon does, without Chromium's
# sandbox, and with drawing in software. https://sailfish.bnblab.io/#report
OUT=$HOME/browser-report.txt
RUN=$HOME/browser-report.run
LOG=$HOME/.local/share/helium
stop() { pkill -f /usr/lib/helium/helium; sleep 3; pkill -9 -f /usr/lib/helium/helium; pkill -f wl-relais.py; sleep 1; }
run() {
    echo; echo "===== $1"; shift
    "$@" > "$RUN" 2>&1 &
    sleep 20; stop
    echo "--- output"; cat "$RUN"
    echo "--- helium.log"; cat "$LOG/helium.log" 2>&1
    echo "--- relay.log"; cat "$LOG/relay.log" 2>&1
}
echo "This takes about a minute. The browser closes now."
{
    echo "===== phone"
    uname -srvm; cat /etc/sailfish-release /etc/hw-release 2>&1
    rpm -q sharan-browser sharan-browser-miami glibc firejail sailjail 2>&1
    echo "user namespaces: $(cat /proc/sys/user/max_user_namespaces 2>&1)"; ls /proc/self/ns/ 2>&1
    zcat /proc/config.gz 2>/dev/null | grep -E "CONFIG_(USER_NS|PID_NS|NET_NS|IPC_NS|UTS_NS|SECCOMP|SECCOMP_FILTER|NAMESPACES)[ =]|USER_NS is not"
    ls /run/display/ 2>&1; ls /vendor/lib64/egl/ 2>&1; ls /usr/lib64/libEGL* /usr/lib64/libGLESv2* 2>&1
    free -m
    stop
    run "1: as the icon starts it, in the phone's sandbox for the app" /usr/bin/sailjail -p sharan-browser.desktop /usr/bin/helium about:blank
    run "2: outside the phone's sandbox, without Chromium's sandbox" /usr/bin/helium --no-sandbox about:blank
    run "3: as 2, drawing in software instead of the graphics chip" /usr/bin/helium --no-sandbox --use-angle=swiftshader about:blank
} > "$OUT" 2>&1
rm -f "$RUN"
echo "Done: $OUT"
