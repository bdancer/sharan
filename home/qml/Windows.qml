import QtQuick 2.6
import Nemo.DBus 2.0
import org.nemomobile.lipstick 0.1
import "windows.js" as W

// The open apps. "list" has the last used one first; a window is on the screen when it is "front", with 0 it is the home screen.
Item {
    id: windows

    property var apps: ({})                         // desktop file -> LauncherItem
    property Item under
    property Item over                              // above the lock screen
    property alias list: list
    property var frames: ({})                       // windowId -> AppWindow
    property int front
    readonly property Item frame: front && frames[front] || null
    readonly property bool overLock: !!frame && frame.overLock
    property string starting                        // the app that was started last: its window can't always be told by its process
    property string camera                          // the app whose next window belongs above the lock screen
    readonly property bool locked: Lipstick.compositor.locked

    ListModel { id: list }
    Timer { id: patience; interval: 12000; onTriggered: { windows.starting = ""; windows.camera = "" } }

    function place(id) { for (var i = 0; i < list.count; i++) if (list.get(i).windowId === id) return i; return -1 }
    function windowOf(path) { for (var i = 0; i < list.count; i++) if (list.get(i).path === path) return list.get(i).windowId; return 0 }
    function add(window) {
        var id = window.windowId
        var all = Object.keys(apps).map(function (k) { return { path: k, exec: apps[k].exec } })
        var path = W.appOf(phone.process(window.processId), all) || starting
        var lockedCamera = !!camera && path === camera
        frames[id] = made.createObject(lockedCamera ? over : under, { window: window, windowId: id, path: path, overLock: lockedCamera })
        list.insert(0, { windowId: id, path: path })
        if (path === starting) starting = ""
        camera = ""
        activate(id)
    }
    function activate(id) {
        var at = place(id)
        if (at < 0) return
        if (at) list.move(at, 0, 1)
        front = id
    }
    function expect(path) { starting = path; patience.restart() }
    // page: only Sharan Settings is started with one, and while it runs it is told
    function launch(item, page) {
        var open = windowOf(item.filePath)
        if (open && page) settings.call("showPage", [page])
        if (open) { activate(open); return }
        expect(item.filePath)
        if (page) item.launchWithArguments([page]); else item.launchApplication()
    }
    DBusInterface { id: settings; service: "io.bnblab.sharan.settings"; path: "/"; iface: "io.bnblab.sharan.settings" }
    // the camera on the lock screen: its window comes above it, and goes below it when the lock screen goes or the screen gets dark
    function overNext(path) {
        var open = windowOf(path)
        if (!open) { camera = path; expect(path); return }
        frames[open].parent = over
        frames[open].overLock = true
        activate(open)
    }
    function settle() {
        if (!overLock) return
        var f = frame
        if (locked) front = 0
        f.overLock = false
        f.parent = under
    }
    onLockedChanged: settle()
    Connections { target: Lipstick.compositor; onDisplayAboutToBeOff: windows.settle() }
    // A window is told to be gone while its program is taken apart piece by piece, and a program that was killed is no longer whole
    // then: whatever would still be asked of the window (another size, "you are hidden") makes Lipstick read what is gone, and the
    // home screen falls with every open app. So nothing more is asked of it, and the app's next window comes to the front one
    // turn later, when the end of the first one is over.
    function drop(id) {
        var at = place(id), frame = frames[id]
        if (at < 0) return
        frame.window = null
        list.remove(at)
        delete frames[id]
        if (front === id) {                         // the app's next window, otherwise home
            front = 0
            next.path = frame.path
            if (frame.path) next.restart()
        }
        frame.destroy()
    }
    Timer {
        id: next
        property string path
        interval: 0
        onTriggered: if (!windows.front && list.count && list.get(0).path === path) windows.activate(list.get(0).windowId)
    }
    function close(id) { if (!phone.close(Lipstick.compositor.windowForId(id))) Lipstick.compositor.closeClientForWindowId(id) }

    Component { id: made; AppWindow {} }
}
