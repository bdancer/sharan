# What the package for the user's own phone has beside home/sharan.spec: the keyboard, our look in the phone's own apps and the updater.
# pack.py puts each part behind the one with the same name there, and fills in @PLACES@ (the folders of the phone that we show in our version).
License:    MIT AND BSD-3-Clause AND Apache-2.0 AND OFL-1.1
Requires:   lipstick-jolla-home-qt5, jolla-settings, sailfishsilica-qt5, systemd, rpm, curl, dconf

%description
With the keyboard, the same look in the phone's own apps, and updates in Settings.
Nothing of the phone's own interface is changed: Sharan shows its own version to the user's session only.
It starts right after the installation, and the removal brings everything back. Open apps close.

%install
cp -a /work/root/. %{buildroot}/

# In the user's session (the Terminal app), and while a trial runs, something lies over the folders that rpm would write to
%pre
if grep -q ' /usr/share/lipstick-jolla-home-qt5 ' /proc/self/mounts; then
    echo "rpm can't install Sharan from here. Use: devel-su pkcon install-local <file>. If a trial version is running, restart the phone first."
    exit 1
fi

%post
systemctl daemon-reload || :
systemctl start sharan-daily.timer || :
/usr/bin/sharan installed || :

%preun
if [ "$1" = 0 ]; then
    if grep -q ' /usr/share/lipstick-jolla-home-qt5 ' /proc/self/mounts; then
        echo "rpm can't remove Sharan from here. Use: devel-su pkcon remove sharan"
        exit 1
    fi
    /usr/bin/sharan removed || :
fi

%postun
systemctl daemon-reload || :

# other packages that bring or take files in the folders we show
%transfiletriggerin -- @PLACES@
/usr/bin/sharan followed || :

%transfiletriggerpostun -- @PLACES@
/usr/bin/sharan followed || :

%files
%defattr(-,root,root,-)
/usr/bin/sharan
/usr/libexec/sharan
/usr/share/sharan
/usr/share/licenses/sharan
/usr/share/icons/hicolor/*/apps/sharan.png
%dir /usr/share/icons/hicolor/108x108
%dir /usr/share/icons/hicolor/108x108/apps
%dir /usr/share/icons/hicolor/172x172
%dir /usr/share/icons/hicolor/172x172/apps
/usr/share/jolla-settings/entries/sharan.json
/usr/share/jolla-settings/pages/sharan
/usr/share/polkit-1/rules.d/sharan.rules
/usr/lib/systemd/system/sharan.service
/usr/lib/systemd/system/sharan-guard.service
/usr/lib/systemd/system/sharan-daily.service
/usr/lib/systemd/system/sharan-daily.timer
/usr/lib/systemd/system/sharan-do@.service
/usr/lib/systemd/system/graphical.target.wants/sharan.service
/usr/lib/systemd/system/graphical.target.wants/sharan-guard.service
/usr/lib/systemd/system/timers.target.wants/sharan-daily.timer
/usr/lib/systemd/system/user@100000.service.d
/usr/lib/systemd/system/autologin@100000.service.d
/usr/lib/systemd/user/sharan-tidy.service
/usr/lib/systemd/user/user-session.target.wants/sharan-tidy.service
