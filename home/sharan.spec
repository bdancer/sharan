# Filled in by test/inside.py package: the version, the Requires for the libraries that the program is linked with, and
#   rel       1, or nothing: 0.home, for a build without the part below, which is never published
#   more      1: with root's part, which ../phone/package/pack.py has made: updates, and Sharan's look in the original apps
#   places    the folders of the phone that the look is made for, for the two file triggers
%global debug_package %{nil}
%global __os_install_post %{nil}
%global _build_id_links none
%global _binary_payload w6.xzdio
%global _buildhost localhost
AutoReqProv: no

Name:       sharan
Summary:    An own home screen, keyboard and Settings for phones with Sailfish OS
Version:    @VERSION@
Release:    %{?rel}%{!?rel:0.home}
License:    MIT AND Apache-2.0 AND BSD-2-Clause AND BSD-3-Clause AND ISC AND Zlib AND Unicode-3.0 AND Unicode-DFS-2016 AND OFL-1.1 AND CC0-1.0
URL:        https://sailfish.bnblab.io/
Vendor:     Sharan
Packager:   Sharan (https://github.com/bdancer/sharan/issues)
# only open packages; the original home screen is not touched and stays the way back
Requires:   lipstick-qt5 >= 0.37, mlite-qt5, qt5-qtwayland-wayland_egl, qt5-qtdeclarative-qtquick, qt5-qtfeedback
Requires:   connman-qt5-declarative, libqofono-qt5-declarative, libqofonoext-declarative, kf5bluezqt-bluez5-declarative, amber-qml-plugin-mpris
Requires:   nemo-qml-plugin-configuration-qt5, nemo-qml-plugin-dbus-qt5, nemo-qml-plugin-notifications-qt5, libmce-qt5-declarative
Requires:   nemo-qml-plugin-devicelock, nemo-qml-plugin-systemsettings, glibc >= 2.28
# the call bar, the alarms and the place for the weather
Requires:   voicecall-qt5, nemo-qml-plugin-alarms-qt5, qt5-qtdeclarative-import-positioning
# the keyboard: a plugin for the open keyboard program, which finds the original one again if ours cannot be made
Requires:   maliit-framework-wayland, qt5-qtdeclarative-import-folderlistmodel
# a system update that takes one of these away says so, instead of leaving a home screen that cannot be loaded
@REQUIRES@
%if 0%{?more}
Requires:   systemd, rpm, curl, dconf, util-linux
%endif
# its name up to 0.1.5; Settings had a package of its own up to 0.1.1
Provides:   sharan-home = %{version}-%{release}, sharan-settings = %{version}-%{release}
Obsoletes:  sharan-home < %{version}-%{release}, sharan-settings < %{version}-%{release}

%description
Sharan for Sailfish OS: a home screen with lock screen, notifications and quick controls as a program of its own on the open
library Lipstick, a keyboard for the open keyboard program Maliit, written from nothing, and a Settings app.
Nothing is different after the installation. The phone's user says what is used, without devel-su:
  sharan on | off | status             the home screen; "on" turns the keyboard on too, "off" leaves it as it is. It is on
                                       trial until you tap Keep on its screen. Without that, after starts that failed, and
                                       after "sharan off" the original home screen comes back.
  sharan keyboard on | off | status    the keyboard alone
  sharan skin on | off | status        Sharan's look in the phone's original apps. The package holds only Sharan's own changes;
                                       the phone builds the result from its own files, and only on the one version of
                                       Sailfish OS that the changes were made for. On every other one it leaves the apps alone.
Updates come from https://sailfish.bnblab.io and are signed with the key "Sharan Packages",
fingerprint D8D2 8B27 F264 CDA3 3D8D 4BF5 5DE6 1F3E EC94 8598. Removing the package brings everything back.

%install
cp -a /tmp/package/root/. %{buildroot}/
chmod 755 %{buildroot}/usr/bin/sharan-settings %{buildroot}/usr/libexec/sharan/*

%pre
# The Terminal app runs in the user's session. There Sharan's look lies over a folder in which the versions up to 0.2.0 had two
# files of their own, and rpm could not take them away
if [ -e /usr/share/jolla-settings/entries/sharan.json ] && grep -q ' /usr/share/jolla-settings ' /proc/self/mounts; then
    echo "rpm can't update Sharan from the Terminal app while its look is on. Use: devel-su pkcon install-local <file>, or ssh."
    exit 1
fi
# An earlier version without the keyboard is installed: its folder is there, as that version named it, whatever the command is
# called now. Who has Sharan's home screen on then gets its keyboard too, this once. Later the choice is the person's.
if [ -d /usr/share/sharan-home ] && [ ! -e /usr/share/sharan-home/keyboard ]; then touch /run/sharan-keyboard-comes; fi
# Up to 0.2.0 one build of this package had Sharan's look in the original apps, and it was on unless it was turned off. Now
# everybody has it and it is off until somebody turns it on: where it was on, it stays on.
if [ -x /usr/libexec/sharan/sync ] && [ ! -e /usr/libexec/sharan/helper ] && [ ! -s /var/lib/sharan/off ]; then
    mkdir -p /var/lib/sharan && touch /var/lib/sharan/skin
fi

# Nothing is written into a home folder by root: apps can write there, and a link in the place of a file would send root's
# hand anywhere. What must be written is written as the folder's owner. The start line of an earlier version stays as it is:
# /usr/bin/sharan-home, which it names, is a link to the new program, and that one writes today's line when it starts.
%post
if [ -e /run/sharan-keyboard-comes ]; then
    for home in /home/*; do
        units="$home/.config/systemd/user/lipstick.service.d"
        if { [ -f "$units/50-sharan.conf" ] || [ -f "$units/50-sharan-home.conf" ]; } && [ ! -e "$home/.config/maliit.org/sharan-keyboard-off" ]; then
            # the keyboard program reads the file when it starts next
            su "$(stat -c %%U "$home")" -s /bin/sh -c "%{_bindir}/sharan keyboard on" > /dev/null 2>&1 || :
        fi
    done
fi
systemctl-user daemon-reload || :
if [ -x /usr/libexec/sharan/helper ]; then
    systemctl daemon-reload || :
    systemctl start sharan-daily.timer || :
    systemctl try-restart sharan-guard.service || :
    # stores the key that updates must be signed with, and after an update starts the home screen again as the new version,
    # when nobody is on the phone: a running one would go on with the old program and the new pages
    /usr/libexec/sharan/helper installed "$1" || :
else
    # and the keyboard program starts again where it runs, so the new keyboard is there without a restart of the phone
    [ -e /run/sharan-keyboard-comes ] && systemctl-user --no-block try-restart maliit-server.service || :
fi
rm -f /run/sharan-keyboard-comes

%preun
if [ "$1" = 0 ] && [ -x /usr/libexec/sharan/helper ]; then
    /usr/libexec/sharan/helper removed || :
fi

# every user who had switched it on gets the original back
# (our home screen, which ends here, gives the original apps the colors of their ambience back by itself: stopped() in src/switch.cpp)
%postun
if [ "$1" = 0 ]; then
    for home in /home/*; do
        units="$home/.config/systemd/user/lipstick.service.d"
        if [ -f "$units/50-sharan.conf" ] || [ -f "$units/50-sharan-home.conf" ]; then again=yes; fi
        # rm takes a name away and follows no link
        rm -f "$units/50-sharan.conf" "$units/50-sharan-home.conf" "$home/.config/sharan-home-trial" "$home/.config/sharan-home-failed" "$home/.config/maliit.org/sharan-keyboard-off"
        # the three lines that named our keyboard go, whatever else stands in the file stays: written by its owner
        conf="$home/.config/maliit.org/server.conf"
        if [ -f "$conf" ] && grep -q '^onscreen.active=sharan-keyboard' "$conf"; then
            su "$(stat -c %%U "$home")" -s /bin/sh -c 'f=$HOME/.config/maliit.org/server.conf; left=$(grep -v -e "^paths=.*/sharan-home/keyboard/plugin\$" -e "^onscreen.enabled=sharan-keyboard[.]qml:\$" -e "^onscreen.active=sharan-keyboard[.]qml:\$" "$f"); printf "%%s\n" "$left" > "$f"' || :
            typed=yes
        fi
    done
    systemctl-user daemon-reload || :
    [ -n "$typed" ] && [ -z "$again" ] && systemctl-user --no-block try-restart maliit-server.service || :
    if [ -n "$again" ]; then
        systemctl-user stop sharan-home-trial.timer || :
        systemctl-user --no-block start sailfish-homescreen-services.service || :
        systemctl-user --no-block restart lipstick.service || :
        systemctl-user --no-block try-restart maliit-server.service || :
    fi
fi
systemctl daemon-reload || :

%if 0%{?more}
# other packages that bring or take files in the folders that Sharan's look is made for
%transfiletriggerin -- %{places}
/usr/libexec/sharan/helper followed || :

%transfiletriggerpostun -- %{places}
[ ! -x /usr/libexec/sharan/helper ] || /usr/libexec/sharan/helper followed || :
%endif

%files
%defattr(-,root,root,-)
# the group is the one that the phone's services ask for before they talk to a home screen
%attr(2755,root,privileged) /usr/bin/sharan
/usr/bin/sharan-home
%dir /usr/libexec/sharan
/usr/libexec/sharan/start
/usr/share/sharan-home
/usr/lib64/qt5/qml/Sharan
/usr/share/licenses/sharan-home
/usr/bin/sharan-settings
/usr/share/applications/sharan-settings.desktop
/usr/share/icons/hicolor/*/apps/sharan-settings.png
/etc/sailjail/permissions/sharan-settings.profile
%if 0%{?more}
/usr/libexec/sharan/helper
/usr/libexec/sharan/sync
/usr/share/sharan
/usr/share/licenses/sharan
/usr/share/icons/hicolor/*/apps/sharan.png
/usr/share/polkit-1/rules.d/sharan.rules
/usr/lib/systemd/system/sharan.service
/usr/lib/systemd/system/sharan-guard.service
/usr/lib/systemd/system/sharan-daily.service
/usr/lib/systemd/system/sharan-daily.timer
/usr/lib/systemd/system/sharan@.service
/usr/lib/systemd/system/graphical.target.wants/sharan.service
/usr/lib/systemd/system/graphical.target.wants/sharan-guard.service
/usr/lib/systemd/system/timers.target.wants/sharan-daily.timer
/usr/lib/systemd/system/user@100000.service.d
/usr/lib/systemd/system/autologin@100000.service.d
/usr/lib/systemd/user/sharan-tidy.service
/usr/lib/systemd/user/user-session.target.wants/sharan-tidy.service
%endif
