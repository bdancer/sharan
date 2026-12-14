#!/bin/sh
# Runs the test copy of the home screen inside a window, cut off from the real system and session buses and settings.
unset ENV BASH_ENV   # otherwise every sh puts the real session's bus and display back
cd /home/defaultuser/phone-home || exit 1
chmod +x lipstick
mkdir -p run/a/b run/display run/config run/home
chmod 700 run/a/b
ln -sf /run/display/wayland-0 run/a/b/real
export HOME=$PWD/run/home XDG_CONFIG_HOME=$PWD/run/config XDG_RUNTIME_DIR=$PWD/run/a/b WAYLAND_DISPLAY=real
# our versions of Jolla's interface parts and font
export QML2_IMPORT_PATH=$PWD/qml FONTCONFIG_FILE=$PWD/fonts-test.conf
# the phone's language, and copies of the programs and libraries which read our texts (/tmp/share/translations), see words() in bench.py
export LANG=en_US.utf8 LD_LIBRARY_PATH=$PWD/lib
export QT_QPA_PLATFORM=wayland EGL_PLATFORM=wayland QT_LOGGING_TO_CONSOLE=1
exec dbus-run-session -- sh -c 'export DBUS_SYSTEM_BUS_ADDRESS=$DBUS_SESSION_BUS_ADDRESS; /usr/libexec/dconf-service & sleep .3; LD_PRELOAD=$PWD/trace.so ./lipstick; echo "the test copy ended: $?"'
