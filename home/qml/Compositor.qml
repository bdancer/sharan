import QtQuick 2.6
import QtQuick.Window 2.2
import org.nemomobile.lipstick 0.1
import Sharan.Home 1.0

// The whole screen, from the bottom to the top: wallpaper, home screen, apps, the questions of other programs, lock screen, calls and
// alarms, keyboard, notifications and controls, what pops up for a moment. Every window that a program opens comes in at take().
Compositor {
    id: root

    property Item home                                          // Home.qml, it says itself when it is there
    property int homeWindow
    readonly property alias apps: launcher
    readonly property alias windows: windows
    readonly property alias lock: lock
    readonly property alias shade: shade
    readonly property alias clock: wallClock
    readonly property alias system: system
    readonly property alias calls: alarms
    readonly property var front: alarms.front || (locked || connect.shown || pair.shown ? null : dialogs.front || windows.frame)
    readonly property var question: dialogs.front
    readonly property bool locked: lock.shown
    readonly property bool homeShown: !locked && !windows.front                         // also under a dialog
    // How far the keyboard reaches into the app in front: it lies at that app's lower edge, which is a side of the screen when the app is turned.
    // A closed keyboard says a region of one point, because none at all would be the whole screen.
    readonly property real keyboard: { var b = keyboards.front && !locked && keyboards.front.window && keyboards.front.window.mouseRegionBounds, d = !b ? 0 : angle % 180 ? b.width : b.height; return d > 1 ? d : 0 }

    // How the phone is held, as far as it may turn the screen. Lying flat it knows no direction: then it stays as it was.
    property int held: Qt.PortraitOrientation
    readonly property int wanted: orientationLock === "dynamic" ? sensorOrientation
        : ({ "portrait": Qt.PortraitOrientation, "landscape": Qt.LandscapeOrientation, "portrait-inverted": Qt.InvertedPortraitOrientation,
             "landscape-inverted": Qt.InvertedLandscapeOrientation })[orientationLock] || Qt.PortraitOrientation
    onWantedChanged: if (wanted) held = wanted
    function angleOf(orientation) { return Math.max(0, [1, 2, 4, 8].indexOf(orientation)) * 90 }
    readonly property int angle: angleOf(topmostWindowOrientation)                      // of the window in front

    homeActive: homeShown && !alarms.front && !dialogs.front
    topmostWindowId: front ? front.windowId : homeWindow
    topmostWindowOrientation: !front ? Qt.PortraitOrientation : front.turnedByUs ? held
        : front.window && !front.window.isInProcess && front.window.surface ? front.window.surface.contentOrientation || Qt.PortraitOrientation : Qt.PortraitOrientation
    screenOrientation: held
    onTopmostWindowIdChanged: focus()
    onLockedChanged: focus()
    function focus() { if (front && front.window && !front.window.isInProcess) front.window.takeFocus(); else clearKeyboardFocus() }

    function goHome() { shade.hide(); windows.front = 0 }
    function launch(app) { if (app) lock.unlock(function () { shade.hide(); windows.launch(app) }) }

    function take(window) {
        // the cards show the windows themselves. A cover that comes after its app's window lies in it, like a menu
        if (isCover(window)) { window.visible = false; return }
        if (!window.isInProcess && window.parent && window.parent.isInProcess !== undefined) return    // a menu of a window: it stays there
        var id = window.windowId
        if (window.isInProcess) {
            if (window.title === "Home") { homeWindow = id; window.parent = homeLayer }
            else if (window.title === "VPN Agent") dialogs.add(window)
            else if (window.title === "Shutdown") last.add(window)
            else notices.add(window)                            // Volume and Notification
            return
        }
        switch (window.category) {
        case "wallpaper": case "events": case "topmenu": window.visible = false; break
        case "overlay": keyboards.add(window); break
        case "notification": notices.add(window); break
        case "dialog": dialogs.add(window); break
        case "alarm": case "call": alarms.add(window); break
        default: if (window.title === "maliit-server") keyboards.add(window); else windows.add(window)
        }
    }
    function stacks() { return [keyboards, notices, dialogs, alarms, last] }
    // Its category may come after the window does (the Phone app's): the title Silica gives every cover tells it too
    function isCover(window) { return !window.isInProcess && (window.category === "cover" || window.title === "_CoverWindow") }
    function drop(window) { var id = window.windowId; windows.drop(id); stacks().forEach(function (s) { s.drop(id) }) }
    onWindowAdded: {
        take(window)
        // a cover taken for a window before its title came lay over its app and took the taps meant for it
        if (!window.isInProcess) window.titleChanged.connect(function () { if (isCover(window)) { drop(window); window.visible = false } })
        // Lipstick tells only once that a window is there. One that is hidden and shown again, as the keyboard each time, is told by its surface
        if (!window.isInProcess && window.surface) window.surface.mapped.connect(function () { root.again(window) })
    }
    onWindowRemoved: drop(window)
    onWindowHidden: drop(window)
    // A program that shows its window again may only raise it: it was taken away when it was lowered or hidden
    onWindowRaised: again(window)
    function again(window) {
        var id = window.windowId
        if (window.isInProcess) return
        if (windows.frames[id]) windows.activate(id)
        else if (!stacks().some(function (s) { return s.has(id) })) take(window)
        else if (alarms.has(id)) alarms.lift()
    }
    // A question that was answered is lowered at once, and hidden only when its program has told everybody
    onWindowLowered: {
        var id = window.windowId
        if (dialogs.has(id)) dialogs.drop(id)
        else if (alarms.has(id)) { if (window.category === "call") alarms.lower(); else alarms.drop(id) }
        else if (windows.front === id) windows.front = 0
    }
    onOpenUrlRequested: words.show("No App Can Open This Link")
    onShowUnlockScreen: lock.unlock()
    onDisplayAboutToBeOn: wallClock.time = new Date()
    onDisplayAboutToBeOff: { shade.hide(true); if (home) home.reset() }

    QtObject { id: wallClock; property date time: new Date() }
    Timer { interval: 60000 - wallClock.time % 60000 + 20; repeat: true; running: root.visible; onTriggered: wallClock.time = new Date() }
    LauncherModel { id: launcher }
    System { id: system }
    Windows { id: windows; apps: root.home ? root.home.apps : ({}) }

    /* ---------- the layers ---------- */

    Item {
        id: homeLayer
        readonly property bool seen: root.homeShown || root.locked || !!windows.frame && !windows.frame.covers
        width: root.width; height: root.height
        Image {
            parent: homeLayer.parent
            z: -1
            visible: homeLayer.seen && !lock.dim
            // large enough for the phone held either way, and only its middle is seen
            anchors.centerIn: parent
            width: Math.max(root.width, root.height); height: width
            source: paper.url
            sourceSize.width: width
            fillMode: Image.PreserveAspectCrop
            asynchronous: true
            Paper { id: paper }
        }
        visible: seen && !root.locked
        Rectangle {                 // a light theme's wallpaper is as light as the signs
            z: 1
            visible: !shade.shown
            width: parent.width; height: 54 * look.u
            gradient: Gradient {
                GradientStop { position: 0; color: "#33000000" }
                GradientStop { position: 1; color: "#00000000" }
            }
        }
        StatusBar { z: 1; visible: !shade.shown }
    }
    Item { id: appLayer; width: root.width; height: root.height; visible: !root.locked || windows.overLock }
    Stack { id: dialogs; kind: "dialog"; visible: !root.locked }
    Connect { id: connect; width: root.width; height: root.height }
    Pair { id: pair; width: root.width; height: root.height }
    Trial { id: trial; opacity: root.locked ? 0 : 1; enabled: !root.locked }
    Lock { id: lock; width: root.width; height: root.height }
    Item { id: overLayer; width: root.width; height: root.height }      // the camera that was opened on the lock screen
    Binding { target: windows; property: "under"; value: appLayer }
    Binding { target: windows; property: "over"; value: overLayer }
    Stack { id: alarms; kind: "alarm" }
    Stack { id: keyboards; kind: "keyboard"; visible: !root.locked || !!alarms.front || lock.letters }
    UsbMode { anchors.fill: parent }
    SimPin { id: sim; width: root.width; height: root.height }
    Turned { Shade { id: shade; width: parent.width; height: parent.height } }
    Stack { id: notices; kind: "notice" }
    readonly property bool saying: words.visible        // the Search button makes room: the words lie on it
    Turned { Toast { id: words; anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: look.s12 + look.tile + 2 * look.s16 + look.s24 - height / 2 } } }
    Stack { id: last; kind: "last" }

    /* ---------- the edges ---------- */

    Edges {
        id: edges
        reach: Math.round(38 * look.u)          // a thumb begins high, and flicks are short
        threshold: Math.round(12 * look.u)
        angle: root.angle
        top: !last.front && !shade.shown
        bottom: !last.front && (!root.locked || shade.shown || !!alarms.front || windows.overLock)
        onPulled: if (fromTop) shade.begin(x < .5 ? 0 : 1)
        onMoved: if (fromTop || shade.shown) shade.pull(fromTop ? way : shade.height - way); else if (lifted()) windows.frame.lift = way
        onReleased: {
            if (fromTop || shade.shown) { shade.release(fromTop, way, speed, canceled); return }
            if (lifted()) { windows.frame.release(way, speed, canceled); return }
            if (canceled || way < 40 * look.u) return
            // a question is closed as if it was answered with no, a call goes on behind the lock screen or the home screen
            if (alarms.front) { if (alarms.front.window && alarms.front.window.category === "call") alarms.lower() }
            else if (connect.shown) connect.cancel()
            else if (pair.shown) pair.finish(false, {})
            else if (dialogs.front) root.windows.close(dialogs.front.windowId)
            else if (root.home) root.home.goHome()
        }
        function lifted() { return !alarms.front && !dialogs.front && !connect.shown && !pair.shown && !!windows.frame }
    }
}
