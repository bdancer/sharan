import QtQuick 2.6
import Nemo.DBus 2.0
import org.nemomobile.lipstick 0.1

// Our camera app gets ready while the finger is still on its way: Warm, then Show or Cancel. It never answers.
// It is ours when its desktop file says X-Maemo-Service=local.Camera; any other camera is started like every app.
DBusInterface {
    id: camera

    property var apps: ({})
    readonly property var app: {
        for (var k in apps) if (apps[k].readValue("X-Maemo-Service") === "local.Camera") return apps[k]
        return null
    }
    readonly property var other: { for (var k in apps) if (/camera/.test(apps[k].iconId)) return apps[k]; return null }
    property bool warm

    service: "local.Camera"
    path: "/"
    iface: "local.Camera"

    // a finger is down on this app, or on its way to it
    function finger(item) {
        if (warm || !app || !item || item.filePath !== app.filePath || !Lipstick.compositor.visible) return
        warm = true
        call("Warm", [])
    }
    function cancel() { if (warm) { warm = false; call("Cancel", []) } }

    // The tap or the swipe is complete. false: not ours
    function open(item) {
        if (!app || !item || item.filePath !== app.filePath) return false
        warm = false
        if (!Lipstick.compositor.windows.windowOf(app.filePath)) { Lipstick.compositor.windows.expect(app.filePath); call("Show", []) }
        else Lipstick.compositor.windows.launch(app)
        return true
    }
    // On the lock screen ours opens above it and shows nothing but the camera; another one waits until the phone is unlocked
    function openLocked() {
        warm = false
        if (!app) { if (other) Lipstick.compositor.launch(other); return }
        Lipstick.compositor.windows.overNext(app.filePath)
        call("Lock", [])            // it shows nothing that was taken before, and opens nothing else
        call("Show", [])
    }
}
