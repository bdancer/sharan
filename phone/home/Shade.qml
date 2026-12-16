import QtQuick 2.6
import QtQml.Models 2.1
import Sailfish.Silica 1.0 as Silica
import Amber.Mpris 1.0
import org.nemomobile.lipstick 0.1
import org.nemomobile.devicelock 1.0
import org.nemomobile.systemsettings 1.0
import com.jolla.lipstick 0.1
import com.jolla.settings 1.0
import "../main"
import "../statusarea" as Jolla
import "../volumecontrol" as Jolla

// Pulled down from the top edge: notifications on the left page, quick controls on the right one.
// Takes the place of Jolla's TopMenu, so it has the properties TopMenuWindow and the compositor ask for.
Item {
    id: shade

    readonly property real u: width / 387
    readonly property real itemSize: (width - 2 * look.gutter - 3 * look.s12) / 4     // four quick controls side by side
    readonly property Item exposedArea: back
    readonly property bool expanded: false
    readonly property var pull: Lipstick.compositor.topMenuLayer
    readonly property bool exposed: pull.exposed
    readonly property bool unlocked: Desktop.deviceLockState === DeviceLock.Unlocked
    readonly property bool mayRead: unlocked || (Desktop.deviceLockState === DeviceLock.Locked && Desktop.settings.lock_screen_events && Desktop.settings.lock_screen_events_allowed)
    property string hint
    property real controlsTop
    property alias page: pager.currentIndex

    signal shutdown()
    signal reboot()

    width: parent.width
    implicitHeight: 1e5         // TopMenuWindow cuts it down to the screen
    onExposedChanged: {
        hint = ""
        if (!exposed) { notes.seen(); Lipstick.compositor.pullRight = false; return }
        pager.positionViewAtIndex(controlsFirst ? 1 : 0, ListView.SnapPosition)
    }
    readonly property bool controlsFirst: Lipstick.compositor.pullRight || Lipstick.compositor.powerKeyPressed
    onControlsFirstChanged: if (controlsFirst) pager.positionViewAtIndex(1, ListView.SnapPosition)

    Component.onCompleted: Lipstick.compositor.loaded.menu = true        // see alive() in Home.qml
    function hide() { pull.hide() }
    // What needs an unlocked phone asks for the code first. Returns true when it may go on.
    function may() {
        if (unlocked) return true
        Lipstick.compositor.unlock()
        hide()
        return false
    }
    function openApp(path) {
        var app = Desktop.instance.shell.apps[path]
        if (!app || !may()) return
        hide()
        Desktop.instance.switcher.activateWindowFor(app)
    }

    function run(what) {
        if (what === "set") openApp("/usr/share/applications/jolla-settings.desktop")
        else if (what === "shot") { hide(); snap.start() }
        else if (what === "lock") { hide(); Lipstick.compositor.setDisplayOff() }
        else if (may()) { hide(); Lipstick.compositor.goToSwitcher(true); Desktop.instance.shell.reset(); Desktop.instance.shell.theming = true }
    }

    FontLoader { id: medium; source: "fonts/Medium.ttf" }
    FontLoader { id: semibold; source: "fonts/Semibold.ttf" }
    Look { id: look }
    Notch { id: notch }
    StayOn { id: stayOn; display: display }
    SettingsModel { id: settings; path: []; depth: 2; readonly property bool ready: count > 0 }
    DisplaySettings { id: display }
    VolumeControl { id: sound }
    MprisController { id: music }
    Jolla.Screenshot { id: camera }
    Timer { id: snap; interval: 700; onTriggered: camera.capture() }

    Rectangle { id: back; anchors.fill: parent; color: look.c.shade }
    Jolla.StatusBar { color: look.c.on; updatesEnabled: shade.exposed; shadowVisible: false }

    // One of the phone's own switches from its settings, drawn our way. It does the work and knows what may be changed while locked.
    Component {
        id: switchButton
        MouseArea {
            id: button
            property string path
            property string icon
            property bool round
            readonly property var entry: settings.ready ? settings.objectForPath(path) : null
            property Item control: holder.item ? holder.item.item : null
            readonly property bool on: !!control && control.checked
            property bool asked

            opacity: control && control.available !== false ? 1 : .4
            onOnChanged: if (asked) { asked = false; shade.hint = icon === "rot" ? on ? "Rotation Locked" : "The Screen Turns With the Phone" : control.name + (on ? " On" : " Off") }
            onClicked: if (control) { asked = true; shade.hint = icon === "rot" ? "" : control.name; control.clicked(null) }
            onPressAndHold: if (control && control.settingsPageEntryPath && shade.may()) { shade.hide(); control.goToSettings() }

            Loader {
                id: holder
                active: !!button.entry
                visible: false
                sourceComponent: SettingComponentLoader { id: entryLoader; settingsObject: button.entry }
            }
            Binding { target: button.control; when: !!button.control; property: "userAccessRestricted"; value: !shade.unlocked && !!button.control && button.control.privileged === true }
            Connections { target: button.control; ignoreUnknownSignals: true; onRequestUserAccess: shade.may() }

            Rectangle { anchors.fill: parent; radius: button.round ? width / 2 : look.r24; color: button.on ? look.c.accent : button.round ? look.c.off : look.c.chip; scale: button.pressed ? .94 : 1 }
            Glyph { anchors.centerIn: parent; name: button.icon; color: button.on ? look.c.onAccent : look.c.on }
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
                text: "Auto"; font { family: medium.name; pixelSize: look.small }
                color: parent.shown > .85 ? look.c.onAccent : look.c.on
            }
            Glyph { anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: (parent.width - height) / 2 } name: parent.icon; color: parent.shown > .25 ? look.c.onAccent : look.c.on }
        }
    }

    ListView {
        id: pager
        anchors { fill: parent; bottomMargin: look.s48 + 2 * look.s8 }
        orientation: ListView.Horizontal
        snapMode: ListView.SnapOneItem
        highlightRangeMode: ListView.StrictlyEnforceRange
        highlightMoveDuration: 260
        boundsBehavior: Flickable.StopAtBounds
        cacheBuffer: width * 2
        model: ObjectModel {

            /* ---------- notifications ---------- */

            Item {
                width: pager.width; height: pager.height
                MouseArea { anchors.fill: parent; onClicked: shade.hide() }

                Column {
                    id: head
                    y: notch.bottom + look.s32
                    width: parent.width
                    Label { anchors.horizontalCenter: parent.horizontalCenter; text: Qt.formatDate(clock.time, "dddd, MMMM d"); color: look.c.on; font.pixelSize: look.title }
                    Label { anchors.horizontalCenter: parent.horizontalCenter; text: Qt.formatTime(clock.time, "HH:mm"); color: look.c.on; font.pixelSize: look.clock }
                    Timer { id: clock; property date time: new Date(); interval: 5000; repeat: true; triggeredOnStart: true; running: shade.exposed; onTriggered: time = new Date() }
                }
                Label {
                    visible: !notes.count
                    anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: look.s48 * 3 }
                    text: shade.mayRead ? "No Notifications" : "Unlock to see notifications"
                    color: look.c.sub; font.pixelSize: look.body
                }
                ListView {
                    id: notes
                    property bool clearable
                    function seen() {
                        var ids = []
                        for (var i in contentItem.children) if (contentItem.children[i].note) ids.push(contentItem.children[i].note.id)
                        if (ids.length && shade.mayRead) messages.markAsDisplayed(ids)
                    }
                    anchors { bottom: clear.top; bottomMargin: look.s8 }
                    x: look.gutter
                    width: parent.width - 2 * x
                    height: Math.min(contentHeight, clear.y - head.y - head.height - look.s24)
                    clip: true
                    spacing: look.s8
                    boundsBehavior: Flickable.StopAtBounds
                    model: shade.mayRead && messages.populated ? messages : null
                    delegate: Note { note: modelData; width: notes.width }
                    remove: Transition { NumberAnimation { property: "opacity"; to: 0; duration: look.quick } }
                    displaced: Transition { NumberAnimation { property: "y"; duration: look.calm } }
                }
                JollaNotificationListModel { id: messages }
                MouseArea {
                    id: clear
                    visible: notes.count > 0
                    anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom }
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
                readonly property real start: height - 6 * step - 2 * look.s48 - look.s12 - look.s8
                onStartChanged: shade.controlsTop = start
                function cx(c) { return look.gutter + c * step }
                function cy(r) { return start + r * step }

                Rectangle { x: controls.cx(0); y: controls.cy(0); width: controls.pair; height: width; radius: look.r24; color: look.c.chip }
                Repeater {
                    model: [["connectivity/flight/enable_switch", "flight", 0, 0], ["connectivity/mobile/context0", "mobile", 1, 0],
                            ["connectivity/wlan/enable_switch", "wlan", 0, 1], ["connectivity/bluetooth/enable_switch", "bt", 1, 1]]
                    Loader {
                        x: controls.cx(0) + look.s16 + modelData[2] * (width + look.s12); y: controls.cy(0) + look.s16 + modelData[3] * (width + look.s12)
                        width: (controls.pair - 2 * look.s16 - look.s12) / 2; height: width
                        sourceComponent: switchButton
                        onLoaded: { item.path = "system_settings/" + modelData[0]; item.icon = modelData[1]; item.round = true }
                    }
                }

                Rectangle {
                    id: player
                    readonly property bool some: playing || music.playbackStatus === Mpris.Paused
                    readonly property bool playing: music.playbackStatus === Mpris.Playing
                    x: controls.cx(2); y: controls.cy(0)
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
                    model: [["look_and_feel/display/orientation_lock", "rot", 0, 2], ["look_and_feel/sounds/silence_switch", "silent", 1, 2],
                            ["look_and_feel/sounds/do_not_disturb_switch", "dnd", 0, 3], ["look_and_feel/topmenu/flashlight/enable_switch", "torch", 1, 3],
                            ["connectivity/gps_and_location/enable_location", "loc", 0, 4], ["connectivity/tethering/wlan_hotspot_switch", "hot", 1, 4],
                            ["connectivity/vpn/enable_switch", "vpn", 2, 4], ["system/battery/battery_saving_switch", "save", 3, 4]]
                    Loader {
                        x: controls.cx(modelData[2]); y: controls.cy(modelData[3])
                        width: shade.itemSize; height: width
                        sourceComponent: switchButton
                        onLoaded: { item.path = "system_settings/" + modelData[0]; item.icon = modelData[1] }
                    }
                }
                Loader {
                    id: bright
                    x: controls.cx(2); y: controls.cy(2); width: shade.itemSize; height: controls.pair
                    sourceComponent: slider
                    onLoaded: { item.icon = "bri"; item.auto = Qt.binding(function () { return display.ambientLightSensorEnabled && display.autoBrightnessEnabled }); item.value = Qt.binding(function () { return display.brightness / Math.max(1, display.maximumBrightness) }) }
                    // With the light sensor on, the whole way up makes a dark room's screen only a little brighter: so the finger turns that off, and a tap on again
                    Connections {
                        target: bright.item
                        onMoved: { display.autoBrightnessEnabled = false; display.brightness = Math.max(1, Math.round(to * display.maximumBrightness)) }
                        onTapped: { if (!bright.item.auto) display.ambientLightSensorEnabled = true; display.autoBrightnessEnabled = !bright.item.auto }
                    }
                }
                Loader {
                    id: loud
                    x: controls.cx(3); y: controls.cy(2); width: shade.itemSize; height: controls.pair
                    sourceComponent: slider
                    onLoaded: { item.icon = "vol"; item.value = Qt.binding(function () { return sound.volume / Math.max(1, sound.maximumVolume) }) }
                    // this control of its own hears of a change by the keys only when the sound system has made it, which lags
                    Connections { target: Lipstick.compositor; onVolumeNowChanged: if (Lipstick.compositor.volumeNow >= 0) loud.item.value = Lipstick.compositor.volumeNow / Math.max(1, sound.maximumVolume) }
                    Connections { target: sound; onVolumeChanged: loud.item.value = sound.volume / Math.max(1, sound.maximumVolume) }
                    Connections { target: loud.item; onMoved: sound.volume = Math.min(sound.restrictedVolume, Math.round(to * sound.maximumVolume)) }
                }
                Repeater {
                    model: ["shot", "set", "amb", "lock"]
                    Loader {
                        id: plain
                        x: controls.cx(index); y: controls.cy(5)
                        width: shade.itemSize; height: width
                        sourceComponent: plainButton
                        onLoaded: item.icon = modelData
                        Connections { target: plain.item; onClicked: shade.run(modelData) }
                    }
                }
                MouseArea {
                    x: controls.cx(0); y: controls.cy(6)
                    width: parent.width - 2 * x; height: look.s48
                    onClicked: if (shade.may()) { stayOn.set(!stayOn.on); shade.hint = stayOn.on ? "The screen never turns off: uses much more battery" : "" }
                    Rectangle { anchors.fill: parent; radius: height / 2; color: stayOn.on ? look.c.accent : look.c.chip }
                    Label { anchors.centerIn: parent; text: "Keep Screen On"; color: stayOn.on ? look.c.onAccent : look.c.on }
                }
                Row {
                    x: controls.cx(0); y: controls.cy(6) + look.s48 + look.s12
                    spacing: look.s12
                    Repeater {
                        model: ["Power Off", "Restart"]
                        MouseArea {
                            id: power
                            property bool sure
                            width: controls.pair; height: look.s48
                            onClicked: if (!sure) sure = true; else if (index) shade.reboot(); else shade.shutdown()
                            Connections { target: shade; onExposedChanged: power.sure = false }
                            Timer { interval: 4000; running: power.sure; onTriggered: power.sure = false }
                            Rectangle { anchors.fill: parent; radius: height / 2; color: power.sure ? look.c.bad : look.c.chip }
                            Label { anchors.centerIn: parent; text: power.sure ? "Tap again" : modelData; color: power.sure ? look.c.menu : look.c.on }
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
