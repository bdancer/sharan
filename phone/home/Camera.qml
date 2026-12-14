import QtQuick 2.6
import Nemo.DBus 2.0
import org.nemomobile.lipstick 0.1
import com.jolla.lipstick 0.1

// Our camera app gets ready while the finger is still on its way: Warm, then Show or Cancel. It never answers.
// It is ours when its desktop file says X-Maemo-Service=local.Camera; any other camera is started like every app.
DBusInterface {
    id: camera

    property var apps: ({})
    readonly property var app: {
        for (var k in apps) if (apps[k].readValue("X-Maemo-Service") === "local.Camera") return apps[k]
        return null
    }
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
    function show() { warm = false; call("Show", []) }

    // The tap or the swipe is complete. false: not ours
    function open(item, locked) {
        if (!app || !item || item.filePath !== app.filePath) return false
        var layer = Lipstick.compositor.cameraLayer, switcher = Desktop.instance.switcher
        warm = false
        if (!layer.window.window && switcher.windowIndexOf(app) >= 0) switcher.activateWindowFor(app)   // it is open: to the front
        else if (locked || layer.window.window) layer.edgeFilter.gestureTriggered()     // over the lock screen, see CameraLayer.qml
        else show()
        return true
    }
}
