#!/bin/sh
# On the phone: the surroundings of the test copy of the home screen, then a shell in them that takes commands. See ../on_phone.py.
cd /home/defaultuser/home-test || exit 1
mkdir -p run/a/b run/home pictures
chmod 700 run/a/b
ln -sfn /run/display/wayland-0 run/a/b/real
: > run/log; : > run/began
N=run/home/.local/share/system/privileged/Notifications/notifications.db      # what the last run left
rm -f run/bus run/home/.config/dconf/user $N $N-wal $N-shm
export HOME=$PWD/run/home XDG_CONFIG_HOME=$PWD/run/home/.config XDG_RUNTIME_DIR=$PWD/run/a/b WAYLAND_DISPLAY=real LANG=en_US.utf8
export QML2_IMPORT_PATH=$PWD/qml-test QT_QPA_PLATFORM=wayland EGL_PLATFORM=wayland QT_LOGGING_TO_CONSOLE=1 QT_IM_MODULE=Maliit QT_WAYLAND_DISABLE_WINDOWDECORATION=1
unset ENV BASH_ENV QT_MESSAGE_PATTERN
# the display stays on as it is while this shell lives
(while [ -d /proc/$$ ]; do dbus-send --system --type=method_call --dest=com.nokia.mce /com/nokia/mce/request com.nokia.mce.request.req_display_blanking_pause; sleep 5; done) > /dev/null 2>&1 < /dev/null &
export DBUS_SESSION_BUS_ADDRESS=unix:path=$PWD/run/bus DBUS_SYSTEM_BUS_ADDRESS=unix:path=$PWD/run/bus
dbus-daemon --config-file=test/bus.conf --nofork > run/bus.log 2>&1 < /dev/null &
bus=$!
for i in $(seq 50); do [ -S run/bus ] && break; sleep .1; done
[ -S run/bus ] || exit 1
/usr/libexec/dconf-service > /dev/null 2>&1 < /dev/null &
store=$!
echo ready
sh
# whatever of the test is still there ends with it: the programs of this folder, and no other
pkill -f "^$PWD/"; sleep 1; pkill -9 -f "^$PWD/"
kill $store $bus
