import QtQuick 2.6
import Sailfish.Silica 1.0 as Silica
import Amber.Mpris 1.0
import org.nemomobile.lipstick 0.1
import Nemo.Configuration 1.0
import org.nemomobile.devicelock 1.0
import com.jolla.lipstick 0.1
import com.jolla.settings.system 1.0
import "../main"
import "weather.js" as W

// What the lock screen shows: date and time, notifications, music, torch and camera. Swipe up to unlock.
Item {
    id: lock

    readonly property real u: Math.min(width, height) / 387
    property bool dim               // the dark always-on screen: time only
    property color ink: look.light
    property real lift
    readonly property bool unlocked: Desktop.deviceLockState === DeviceLock.Unlocked
    readonly property bool mayRead: unlocked || (Desktop.deviceLockState === DeviceLock.Locked && Desktop.settings.lock_screen_events && Desktop.settings.lock_screen_events_allowed)

    property real callBar           // the bar of a call going on stands where the player or the notifications would begin
    Component.onCompleted: Lipstick.compositor.loaded.lock = true        // see alive() in Home.qml

    function unlock() { Lipstick.compositor.unlock() }
    function swiped(left, up) {
        if (up > 60 * u && up > Math.abs(left)) unlock()
        else if (left > 80 * u && left > Math.abs(up)) { openCamera(); left = 0 }
        if (left && camera) camera.cancel()
        back.start()
    }
    readonly property var camera: Desktop.instance && Desktop.instance.shell ? Desktop.instance.shell.camera : null      // see Camera.qml
    readonly property bool hasCamera: Lipstick.compositor.cameraLayer.canActivate
    readonly property var weather: Desktop.instance && Desktop.instance.shell ? Desktop.instance.shell.weather : null
    Binding { target: lock.weather; property: "onLock"; value: !!lock.weather && lock.weather.choice.lock && lock.visible && !lock.dim }
    function hideWeather() { if (panel.item) panel.item.hide(true) }
    function openCamera() { if (hasCamera && !(camera && camera.open(camera.app, true))) Lipstick.compositor.cameraLayer.edgeFilter.gestureTriggered() }

    onVisibleChanged: { hideWeather(); back.stop(); lift = 0; clock.time = new Date() }
    FontLoader { id: medium; source: "fonts/Medium.ttf" }
    FontLoader { id: semibold; source: "fonts/Semibold.ttf" }
    FontLoader { id: clockFace; source: "fonts/Clock.ttf" }
    ConfigurationValue { id: hours; key: "/sailfish/i18n/lc_timeformat24h" }
    Look { id: look }
    Notch { id: notch }
    QtObject {                      // the rows below ask this before they open something
        id: shade
        function may() { if (!lock.unlocked) lock.unlock(); return lock.unlocked }
        function hide() { lock.unlock() }
        function swiped(up) { lock.swiped(0, up) }
    }
    Connections { target: Lipstick.compositor; onDisplayAboutToBeOn: clock.time = new Date(); onDisplayAboutToBeOff: lock.hideWeather() }

    MouseArea {
        property real x0
        property real y0
        anchors.fill: parent
        enabled: !lock.dim
        preventStealing: true       // or Jolla's sideways panning takes it
        onPressed: { back.stop(); x0 = mouse.x; y0 = mouse.y }
        onPositionChanged: {
            lock.lift = Math.max(0, y0 - mouse.y)
            if (!lock.camera || !lock.hasCamera) return
            if (x0 - mouse.x > Math.max(24 * u, Math.abs(y0 - mouse.y))) lock.camera.finger(lock.camera.app); else lock.camera.cancel()
        }
        onReleased: {
            var p = mapToItem(sky, x0, y0)
            if (sky.visible && panel.item && Math.max(Math.abs(x0 - mouse.x), Math.abs(y0 - mouse.y)) < 10 * u && sky.contains(Qt.point(p.x, p.y))) { panel.item.show(); back.start() }
            else lock.swiped(x0 - mouse.x, y0 - mouse.y)
        }
        onCanceled: { if (lock.camera) lock.camera.cancel(); back.start() }
    }
    NumberAnimation { id: back; target: lock; property: "lift"; to: 0; duration: look.calm; easing.type: Easing.OutCubic }

    Item {
        width: parent.width
        height: parent.height
        y: -lock.lift * .5
        opacity: 1 - Math.min(.8, lock.lift / (300 * u))

        Column {
            y: notch.bottom + look.s32
            width: parent.width
            Timer { id: clock; property date time: new Date(); interval: 5000; repeat: true; running: lock.visible; onTriggered: time = new Date() }
            Label { anchors.horizontalCenter: parent.horizontalCenter; text: Qt.formatDate(clock.time, "dddd, MMMM d"); color: lock.ink; font.pixelSize: look.title }
            Label { anchors.horizontalCenter: parent.horizontalCenter; color: lock.ink
                text: hours.value === "24" ? Qt.formatTime(clock.time, "HH:mm") : Qt.formatTime(clock.time, "h:mm ap").replace(/[^\d:]/g, "")
                font { family: clockFace.name + "," + semibold.name; weight: Font.Normal; pixelSize: look.bigClock }
            }
            Row {                           // the weather; a tap on it opens the panel, see the MouseArea above: swipes go on from here too
                id: sky
                readonly property var view: !lock.dim && lock.weather && lock.weather.choice.lock ? lock.weather.view : null
                visible: !!view
                anchors.horizontalCenter: parent.horizontalCenter
                height: look.s48
                spacing: look.s8
                Sky { anchors.verticalCenter: parent.verticalCenter; width: look.skySmall; kind: !sky.view ? "" : W.stormy(sky.view) ? "storm" : sky.view.kind }
                Label { anchors.verticalCenter: parent.verticalCenter; text: sky.view ? W.temp(sky.view.t, lock.weather.units) : ""; font { family: clockFace.name + "," + semibold.name; weight: Font.Normal; pixelSize: look.degreesSmall } }
                Label { anchors.verticalCenter: parent.verticalCenter; width: Math.min(implicitWidth, lock.width / 2 + look.s48); elide: Text.ElideRight; text: sky.view ? W.line(sky.view, lock.weather.units) : "" }
            }
        }

        ListView {
            id: notes
            visible: !lock.dim
            x: look.gutter
            width: parent.width - 2 * x
            anchors { bottom: player.visible ? player.top : bottom.top; bottomMargin: player.visible ? look.s8 : player.low }
            height: Math.min(contentHeight, lock.height * .47)
            clip: true
            interactive: contentHeight > height
            spacing: look.s8
            model: messages.populated ? messages : null
            delegate: Note { note: modelData; width: notes.width; masked: !lock.mayRead; solid: true }
            JollaNotificationListModel { id: messages }
        }

        Rectangle {
            id: player
            // an app may stay there as a player long after its music: a browser does for as long as it runs
            readonly property bool some: music.playbackStatus === Mpris.Playing || music.playbackStatus === Mpris.Paused
            visible: !lock.dim && some
            x: look.gutter
            width: parent.width - 2 * x
            height: look.s48 + 2 * look.s12
            radius: look.r16
            color: look.c.menu
            readonly property real low: look.s24 + (lock.callBar ? lock.callBar + look.s8 : 0)
            anchors { bottom: bottom.top; bottomMargin: low }
            MprisController { id: music }
            Column {
                anchors { left: parent.left; leftMargin: look.gutter; right: keys.left; rightMargin: look.s8; verticalCenter: parent.verticalCenter }
                Label { width: parent.width; elide: Text.ElideRight; text: music.metaData.title || music.identity || ""; color: look.c.onMenu; font.pixelSize: look.small }
                Label { width: parent.width; elide: Text.ElideRight; text: (music.metaData.contributingArtist || "").toString(); visible: !!text; color: look.c.onMenu; opacity: .72; font.pixelSize: look.tiny }
            }
            Row {
                id: keys
                anchors { right: parent.right; rightMargin: look.s8; verticalCenter: parent.verticalCenter }
                spacing: look.s8
                Repeater {
                    model: ["previous", music.playbackStatus === Mpris.Playing ? "pause" : "play", "next"]
                    MouseArea {
                        width: look.s48; height: width
                        onClicked: index === 0 ? music.previous() : index === 1 ? music.playPause() : music.next()
                        Glyph { anchors.centerIn: parent; name: modelData; color: look.c.onMenu }
                    }
                }
            }
        }

        Item {
            id: bottom
            visible: !lock.dim
            width: parent.width
            height: look.s48 + look.s8 + look.s32
            anchors.bottom: parent.bottom
            Flashlight { id: torch }
            Repeater {
                model: ["torch", "camera"]
                MouseArea {
                    id: round
                    readonly property bool on: index === 0 && torch.flashlightOn
                    visible: index === 0 || lock.hasCamera
                    x: index ? parent.width - width - look.s32 : look.s32       // as far from the side as from the bottom
                    width: look.s48 + look.s8; height: width
                    onPressed: if (index && lock.camera) lock.camera.finger(lock.camera.app)
                    onReleased: if (index && lock.camera && !containsMouse) lock.camera.cancel()
                    onCanceled: if (index && lock.camera) lock.camera.cancel()
                    onClicked: index ? lock.openCamera() : torch.toggleFlashlight()
                    Rectangle { anchors.fill: parent; radius: width / 2; color: round.on ? look.light : round.pressed ? look.smokeDown : look.smoke }
                    Glyph { anchors.centerIn: parent; name: modelData; color: round.on ? look.dark : look.light }
                }
            }
            Label { anchors.horizontalCenter: parent.horizontalCenter; y: (look.s48 + look.s8 - height) / 2; text: "Swipe up to unlock"; color: look.light; font { family: medium.name; pixelSize: look.small } }
            Rectangle { anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: look.s8 } width: look.handle; height: look.groove; radius: height / 2; color: look.light }
        }
    }

    Loader { id: panel; anchors.fill: parent; asynchronous: true; active: !!lock.weather; sourceComponent: Forecast { fromX: .5; fromY: 3 * look.s48 } }
}
