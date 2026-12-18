# Goes to /etc/sailjail/permissions: what the app needs besides the permissions in its .desktop file.

# Open services of the system that no permission names.
dbus-system.talk net.connman.vpn
dbus-system.broadcast net.connman.vpn=net.connman.vpn.*@/*
dbus-system.talk com.meego.usb_moded
dbus-system.broadcast com.meego.usb_moded=com.meego.usb_moded.*@/*
dbus-system.call org.sailfishos.fingerprint1=org.sailfishos.fingerprint1.GetAll@/*
dbus-system.call org.sailfishos.sailjaild1=org.sailfishos.sailjaild1.GetAppInfo@/*
# Sharan's own unit, which its package allows the phone's user to start.
dbus-system.call org.freedesktop.systemd1=org.freedesktop.systemd1.Manager.StartUnit@/org/freedesktop/systemd1

# The permission UDisks doesn't allow the list of the cards, and has the interface of mounting under another name.
dbus-system.call org.freedesktop.UDisks2=org.freedesktop.DBus.ObjectManager.GetManagedObjects@/org/freedesktop/UDisks2
dbus-system.call org.freedesktop.UDisks2=org.freedesktop.UDisks2.Filesystem.Mount@/*
dbus-system.call org.freedesktop.UDisks2=org.freedesktop.UDisks2.Filesystem.Unmount@/*

# Of the user: silent mode and tones, and the original page where only that can do it.
dbus-user.talk com.nokia.profiled
dbus-user.call org.PulseAudio1=org.freedesktop.DBus.Properties.Get@/org/pulseaudio/server_lookup1
dbus-user.broadcast com.nokia.profiled=com.nokia.profiled.*@/*
dbus-user.call com.jolla.settings=com.jolla.settings.ui.*@/com/jolla/settings/ui

# What it lists: apps with their icons, keyboards, tones, and the rules of the device lock.
whitelist /usr/share/applications
whitelist ${HOME}/.local/share/applications
read-only ${HOME}/.local/share/applications
whitelist ${HOME}/.local/share/apkd-bridge/launcherIcon
read-only ${HOME}/.local/share/apkd-bridge/launcherIcon
whitelist /usr/share/icons/hicolor
whitelist /usr/share/themes
whitelist /var/lib/sharan
whitelist /usr/share/sharan-home/keyboard
whitelist /usr/share/sounds
whitelist /usr/share/lipstick/devicelock
# The keyboard is switched by Sharan's own command, which looks whether the keyboard is there (the line above) and writes into the keyboard
# program's settings. That program is started again then. The sandbox's /usr/bin has only the app itself, and the programs named here.
private-bin sharan
mkdir ${HOME}/.config/maliit.org
whitelist ${HOME}/.config/maliit.org
dbus-user.call org.freedesktop.systemd1=org.freedesktop.systemd1.Manager.TryRestartUnit@/org/freedesktop/systemd1
# Certificates: the authorities that the phone trusts are listed by name. The sandbox has only a few files of /etc, and this
# adds the folder with them.
private-etc pki
# Nothing of /run: one such line hides everything else there, also the screen (/run/display). /run/sharan.json can be read without.

# The pages turn with the phone.
include /etc/sailjail/permissions/Sensors.permission
# The Location switches write /var/lib/location/location.conf, as the original Settings do (the file is the privileged group's).
# The sandbox makes /var read-only, even what Location.permission lets the app see; this lets the file's own rights decide.
writable-var
