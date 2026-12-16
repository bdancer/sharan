import QtQuick 2.6
import QtQml.Models 2.1
import Amber.Mpris 1.0
import org.nemomobile.lipstick 0.1
import Nemo.DBus 2.0

// Pulled down from the top edge: notifications on the left page, quick controls on the right one. It lies over everything, also over the
// lock screen.
Item {
    id: shade

    readonly property bool wide: width > height                     // over an app that lies on its side
    readonly property real u: Math.min(width, height) / 387
    readonly property real side: wide ? Math.max(look.gutter, look.underNotch) : look.gutter       // then the camera hole is at one of the sides
    readonly property real itemSize: wide ? (height - 2 * look.s48 - look.s32 - 3 * look.s8) / 3 - look.s12 : (width - 2 * look.gutter - 3 * look.s12) / 4     // four quick controls side by side
    readonly property var system: Lipstick.compositor.system
    readonly property var wallClock: Lipstick.compositor.clock
    readonly property bool exposed: visible
    property bool shown                     // it is open or on its way
    readonly property bool unlocked: !Lipstick.compositor.locked
    readonly property bool mayRead: system.mayRead
    property string hint
    property real controlsTop
    property alias page: pager.currentIndex

    // The finger holds its lower end: "edge" is how far that is from the top of the screen
    y: -height
    visible: y > -height
    onHeightChanged: { slide.stop(); y = shown ? 0 : -height }          // the app behind it was turned
    onWidthChanged: pager.positionViewAtIndex(pager.currentIndex, ListView.SnapPosition)
    function begin(page) { hint = ""; shown = true; slide.stop(); pager.positionViewAtIndex(page, ListView.SnapPosition) }
    function pull(edge) { slide.stop(); y = Math.min(0, edge - height) }
    function release(opening, way, speed, canceled) {
        var go = !canceled && (way > height * .2 || speed > .4 * u)
        settle(opening === go)
    }
    function settle(open) { shown = open; slide.to = open ? 0 : -height; slide.restart() }
    function show(page) { begin(page); settle(true) }
    function hide(now) { if (now === true) { slide.stop(); shown = false; y = -height } else settle(false) }
    NumberAnimation { id: slide; target: shade; property: "y"; duration: look.calm; easing.type: Easing.OutCubic }
    onExposedChanged: if (!exposed) { hint = ""; notes.seen() }

    // A long press of the power key
    DBusInterface {
        bus: DBus.SystemBus; service: "com.nokia.mce"; path: "/com/nokia/mce/signal"; iface: "com.nokia.mce.signal"
        signalsEnabled: true
        function power_button_trigger(what) { if (what === "power-key-menu") shade.show(1) }
    }
    // What needs an unlocked phone asks for the code first. Returns true when it may go on; otherwise "then" is done after the code.
    function may(then) {
        if (unlocked) return true
        Lipstick.compositor.lock.unlock(then)
        hide()
        return false
    }
    function openApp(path) {
        Lipstick.compositor.launch(Lipstick.compositor.home.apps[path])
    }
    // names: those of the page in Sharan Settings and in the original one
    function showSettings(names) {
        var original = "/usr/share/applications/jolla-settings.desktop", home = Lipstick.compositor.home, ours = home.standIn(original)
        hide()
        if (ours !== original) Lipstick.compositor.windows.launch(home.apps[ours], names[0])
        else settings.call("showPage", ["system_settings/connectivity/" + names[1]])
    }
    DBusInterface { id: settings; service: "com.jolla.settings"; path: "/com/jolla/settings/ui"; iface: "com.jolla.settings.ui" }

    function run(what) {
        if (what === "set") openApp(Lipstick.compositor.home.standIn("/usr/share/applications/jolla-settings.desktop"))
        else if (what === "shot") { hide(); snap.start() }
        else if (what === "lock") { hide(); Lipstick.compositor.setDisplayOff() }
        else if (may()) { hide(); Lipstick.compositor.windows.front = 0; Lipstick.compositor.home.reset(); Lipstick.compositor.home.theming = true }
    }

    StayOn { id: stayOn; display: shade.system.display }
    readonly property var display: system.display
    readonly property var sound: volumeControl
    MprisController { id: music }
    Timer { id: snap; interval: 700; onTriggered: { var file = phone.newScreenshot(); if (file && Lipstick.takeScreenshot(file)) saved.publish() } }
    Saved { id: saved }

    Rectangle { id: back; anchors.fill: parent; color: look.c.shade }
    MouseArea { anchors.fill: parent }
    StatusBar { color: look.c.on }

    // One of the phone's switches, see System.qml. What may not be changed without the lock code asks for it first.
    Component {
        id: switchButton
        MouseArea {
            id: button
            property string icon
            property bool round
            readonly property var control: shade.system.controls[icon] || ({ name: "", some: false, on: false })
            property bool asked

            opacity: control.some ? 1 : .4
            onControlChanged: if (asked && control.name) say()
            function say() { shade.hint = icon === "rot" ? control.on ? "Rotation Locked" : "The Screen Turns With the Phone" : control.name + (control.on ? " On" : " Off") }
            onClicked: if (control.some && (control.open || shade.may())) { asked = true; shade.system.change(icon); still.restart() }
            // a long press changes nothing: it leads to the control's page, and one without a page says what it is called
            onPressAndHold: if (!shade.system.pages[icon]) shade.hint = control.name; else if (shade.may()) shade.showSettings(shade.system.pages[icon])
            Timer { id: still; interval: 4000; onTriggered: button.asked = false }

            Rectangle { anchors.fill: parent; radius: button.round ? width / 2 : look.r24; color: button.control.on ? look.c.accent : button.round ? look.c.off : look.c.chip; scale: button.pressed ? .94 : 1 }
            Glyph { anchors.centerIn: parent; name: button.icon; color: button.control.on ? look.c.onAccent : look.c.on }
        }
    }
    Component {
        id: plainButton
        MouseArea {
            property string icon
            Rectangle { anchors.fill: parent; radius: look.r24; color: parent.pressed ? look.c.accent : look.c.chip }
            Glyph { anchors.centerIn: parent; name: parent.icon; color: parent.pressed ? look.c.onAccent : look.c.on }
        }
    }

    // A tall slider: drag anywhere on it.
    Component {
        id: slider
        MouseArea {
            property real value             // 0..1, as the system has it
            property real finger            // 0..1, where the finger is: shown at once, the system follows a moment later
            readonly property real shown: going && pressed || settle.running ? finger : value
            property string icon
            property bool auto             // it follows the light in the room
            property real from
            property real y0
            property bool going
            signal moved(real to)
            signal tapped()
            preventStealing: true
            onPressed: { from = value; y0 = mouse.y; going = false }
            onClicked: if (!going) tapped()
            onPositionChanged: if (going = going || Math.abs(mouse.y - y0) > look.s8) { finger = Math.max(0, Math.min(1, from + (y0 - mouse.y) / height)); moved(finger) }
            onReleased: if (going) settle.restart()
            Timer { id: settle; interval: 700 }
            Rectangle { anchors.fill: parent; radius: look.r24; color: look.c.chip }
            Item {
                anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
                height: parent.height * parent.shown
                clip: true
                Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: parent.parent.height; radius: look.r24; color: look.c.accent }
            }
            Label {
                visible: parent.auto
                anchors { horizontalCenter: parent.horizontalCenter; top: parent.top; topMargin: look.s12 }
                text: "Auto"; font { family: look.medium; pixelSize: look.small }
                color: parent.shown > .85 ? look.c.onAccent : look.c.on
            }
            Glyph { anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: (parent.width - height) / 2 } name: parent.icon; color: parent.shown > .25 ? look.c.onAccent : look.c.on }
        }
    }

    ListView {
        id: pager
        anchors { fill: parent; bottomMargin: look.s48 + 2 * look.s8 }
        orientation: ListView.Horizontal
        highlightRangeMode: ListView.StrictlyEnforceRange   // the page in the middle is the current one
        highlightMoveDuration: look.calm
        snapMode: ListView.SnapOneItem
        flickDeceleration: look.turning
        boundsBehavior: Flickable.StopAtBounds
        cacheBuffer: width * 2
        model: ObjectModel {

            /* ---------- notifications ---------- */

            Item {
                width: pager.width; height: pager.height
                MouseArea { anchors.fill: parent; onClicked: shade.hide() }

                Column {
                    id: head
                    y: shade.wide ? (parent.height - height) / 2 : look.cutout + look.s32
                    width: shade.wide ? parent.width / 2 : parent.width
                    Label { anchors.horizontalCenter: parent.horizontalCenter; text: Qt.formatDate(shade.wallClock.time, "dddd, MMMM d"); color: look.c.on; font.pixelSize: look.title }
                    Label { anchors.horizontalCenter: parent.horizontalCenter; text: look.time(shade.wallClock.time); color: look.c.on; font.pixelSize: look.clock }
                }
                Label {
                    visible: !notes.count
                    anchors { horizontalCenter: notes.horizontalCenter; bottom: parent.bottom; bottomMargin: look.s48 * 3 }
                    text: shade.mayRead ? "No Notifications" : "Unlock to see notifications"
                    color: look.c.sub; font.pixelSize: look.body
                }
                ListView {
                    id: notes
                    property bool clearable
                    function seen() {
                        var ids = []
                        for (var i in contentItem.children) if (contentItem.children[i].note) ids.push(contentItem.children[i].note.id)
                        if (ids.length && shade.mayRead) phone.notificationsSeen(ids)
                    }
                    anchors { bottom: clear.top; bottomMargin: look.s8 }
                    x: shade.wide ? parent.width / 2 : shade.side
                    width: parent.width - x - shade.side
                    height: Math.min(contentHeight, clear.y - look.s24 - (shade.wide ? look.s8 : head.y + head.height))
                    clip: true
                    spacing: look.s8
                    boundsBehavior: Flickable.StopAtBounds
                    model: shade.mayRead && messages.populated ? messages : null
                    delegate: Note { note: modelData; width: notes.width }
                    remove: Transition { NumberAnimation { property: "opacity"; to: 0; duration: look.quick } }
                    displaced: Transition { NumberAnimation { property: "y"; duration: look.calm } }
                }
                NotificationListModel { id: messages }
                MouseArea {
                    id: clear
                    visible: notes.count > 0
                    anchors { horizontalCenter: notes.horizontalCenter; bottom: parent.bottom }
                    width: all.width + 2 * look.s16; height: look.s48
                    onClicked: {
                        var gone = []
                        for (var i = 0; i < messages.itemCount; i++) { var n = messages.get(i); if (n && n.userRemovable) gone.push(n) }
                        gone.forEach(function (n) { n.removeRequested() })
                    }
                    Rectangle { anchors { fill: parent; topMargin: look.s8; bottomMargin: look.s8 } radius: height / 2; color: look.c.chip }
                    Label { id: all; anchors.centerIn: parent; text: "Clear All"; color: look.c.on }
                }
            }

            /* ---------- quick controls ---------- */

            Item {
                id: controls
                width: pager.width; height: pager.height
                MouseArea { anchors.fill: parent; onClicked: shade.hide() }
                readonly property real step: shade.itemSize + look.s12
                readonly property real pair: step + shade.itemSize
                readonly property real half: 4 * step - look.s12
                // six rows, and on its side three and three: what is asked for by its row finds its half by itself
                readonly property real begin: shade.wide ? (width - 2 * half - look.s24) / 2 : look.gutter
                readonly property real start: shade.wide ? look.s32 : height - 6 * step - 2 * look.s48 - look.s12 - look.s8
                onStartChanged: shade.controlsTop = start
                function cx(c, r) { return begin + (shade.wide && (r === 2 || r === 3 || r === 5) ? half + look.s24 : 0) + c * step }
                function cy(r) { return start + (shade.wide ? [0, 1, 0, 1, 2, 2, 3][r] : r) * step }

                Rectangle { x: controls.cx(0, 0); y: controls.cy(0); width: controls.pair; height: width; radius: look.r24; color: look.c.chip }
                Repeater {
                    model: [["flight", 0, 0], ["mobile", 1, 0], ["wlan", 0, 1], ["bt", 1, 1]]
                    Loader {
                        x: controls.cx(0, 0) + look.s16 + modelData[1] * (width + look.s12); y: controls.cy(0) + look.s16 + modelData[2] * (width + look.s12)
                        width: (controls.pair - 2 * look.s16 - look.s12) / 2; height: width
                        sourceComponent: switchButton
                        onLoaded: { item.icon = modelData[0]; item.round = true }
                    }
                }

                Rectangle {
                    id: player
                    readonly property bool some: playing || music.playbackStatus === Mpris.Paused
                    readonly property bool playing: music.playbackStatus === Mpris.Playing
                    x: controls.cx(2, 0); y: controls.cy(0)
                    width: controls.pair; height: width; radius: look.r24
                    color: look.c.chip
                    Label {
                        id: song
                        x: look.s16; y: look.s16
                        width: parent.width - 2 * x
                        wrapMode: Text.Wrap; maximumLineCount: 2; elide: Text.ElideRight
                        text: player.some ? music.metaData.title || music.identity : "Nothing Playing"
                        color: look.c.on
                    }
                    Label {
                        x: look.s16
                        anchors { top: song.bottom; topMargin: look.s4 }
                        width: parent.width - 2 * x
                        elide: Text.ElideRight
                        text: player.some ? (music.metaData.contributingArtist || "").toString() : "Music controls show up\u00a0here"
                        wrapMode: player.some ? Text.NoWrap : Text.Wrap
                        color: look.c.sub; font.pixelSize: look.tiny
                    }
                    Row {
                        visible: player.some
                        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: look.s12 }
                        spacing: look.s8
                        Repeater {
                            model: ["previous", player.playing ? "pause" : "play", "next"]
                            MouseArea {
                                width: look.s48; height: width
                                onClicked: index === 0 ? music.previous() : index === 1 ? music.playPause() : music.next()
                                Glyph { anchors.centerIn: parent; width: look.s24; name: modelData; color: look.c.on }     // filled, so smaller than the line drawings
                            }
                        }
                    }
                }

                Repeater {
                    model: [["rot", 0, 2], ["silent", 1, 2], ["dnd", 0, 3], ["torch", 1, 3], ["loc", 0, 4], ["hot", 1, 4], ["vpn", 2, 4], ["save", 3, 4]]
                    Loader {
                        x: controls.cx(modelData[1], modelData[2]); y: controls.cy(modelData[2])
                        width: shade.itemSize; height: width
                        sourceComponent: switchButton
                        onLoaded: item.icon = modelData[0]
                    }
                }
                Loader {
                    id: bright
                    x: controls.cx(2, 2); y: controls.cy(2); width: shade.itemSize; height: controls.pair
                    sourceComponent: slider
                    onLoaded: {
                        item.icon = "bri"
                        item.auto = Qt.binding(function () { return display.ambientLightSensorEnabled && display.autoBrightnessEnabled })
                        item.value = Qt.binding(function () { return display.brightness / Math.max(1, display.maximumBrightness) })
                    }
                    // With the light sensor on, the whole way up makes a dark room's screen only a little brighter: so the finger turns that off, and a tap on again
                    Connections {
                        target: bright.item
                        onMoved: { display.autoBrightnessEnabled = false; display.brightness = Math.max(1, Math.round(to * display.maximumBrightness)) }
                        onTapped: { if (!bright.item.auto) display.ambientLightSensorEnabled = true; display.autoBrightnessEnabled = !bright.item.auto }
                    }
                }
                Loader {
                    id: loud
                    x: controls.cx(3, 2); y: controls.cy(2); width: shade.itemSize; height: controls.pair
                    sourceComponent: slider
                    onLoaded: { item.icon = "vol"; item.value = Qt.binding(function () { return sound.volume / Math.max(1, sound.maximumVolume) }) }
                    Connections { target: loud.item; onMoved: sound.volume = Math.min(sound.restrictedVolume, Math.round(to * sound.maximumVolume)) }
                }
                Repeater {
                    model: ["shot", "set", "amb", "lock"]
                    Loader {
                        id: plain
                        x: controls.cx(index, 5); y: controls.cy(5)
                        width: shade.itemSize; height: width
                        sourceComponent: plainButton
                        onLoaded: item.icon = modelData
                        Connections { target: plain.item; onClicked: shade.run(modelData) }
                    }
                }
                MouseArea {
                    x: controls.cx(0, 6); y: controls.cy(6)
                    width: controls.half; height: look.s48
                    onClicked: if (shade.may()) { stayOn.set(!stayOn.on); shade.hint = stayOn.on ? "The screen never turns off: uses much more battery" : "" }
                    Rectangle { anchors.fill: parent; radius: height / 2; color: stayOn.on ? look.c.accent : look.c.chip }
                    Label { anchors.centerIn: parent; text: "Keep Screen On"; color: stayOn.on ? look.c.onAccent : look.c.on }
                }
                Row {
                    x: controls.cx(0, 5); y: controls.cy(6) + (shade.wide ? 0 : look.s48 + look.s12)
                    spacing: look.s12
                    Repeater {
                        model: ["Power Off", "Restart"]
                        MouseArea {
                            id: power
                            property bool sure
                            width: controls.pair; height: look.s48
                            onClicked: if (!sure) sure = true; else if (index) shade.system.restart(); else shade.system.powerOff()
                            Connections { target: shade; onExposedChanged: power.sure = false }
                            Timer { interval: 4000; running: power.sure; onTriggered: power.sure = false }
                            Rectangle { anchors.fill: parent; radius: height / 2; color: power.sure ? look.c.bad : look.c.chip }
                            Label { anchors.centerIn: parent; text: power.sure ? "Tap Again" : modelData; color: power.sure ? look.c.menu : look.c.on }
                        }
                    }
                }
            }
        }
    }

    Label {
        anchors { horizontalCenter: parent.horizontalCenter; top: parent.top; topMargin: shade.controlsTop - height - look.s12 }    // above the first row
        text: shade.hint
        visible: pager.currentIndex === 1
        color: look.c.sub; font.pixelSize: look.tiny
    }
    Row {                                   // which page this is; tap to switch
        id: tabs
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: look.s8 }
        spacing: look.s8
        Repeater {
            model: ["Notifications", "Controls"]
            MouseArea {
                width: look.tab; height: look.s48
                onClicked: pager.currentIndex = index
                Label { anchors.centerIn: parent; text: modelData; color: pager.currentIndex === index ? look.c.on : look.c.sub; }
            }
        }
    }
}
