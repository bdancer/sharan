import QtQuick 2.6
import org.nemomobile.lipstick 0.1
import ".."

// The volume while its keys are pressed: a small pill under the camera. Both keys together take a picture of the screen.
Item {
    id: volume

    property var keys: ({})
    property bool warning                   // louder than the ears like for long, the person has to agree once
    readonly property bool ringing: !volumeControl.callActive && volumeControl.mediaState === 0
    readonly property bool mute: volumeControl.volume === 0

    width: phone.width; height: phone.height
    Connections {
        target: volumeControl
        onVolumeChanged: volume.show()
        onVolumeKeyPressed: {
            volume.keys[key] = true
            if (volume.keys[Qt.Key_VolumeUp] && volume.keys[Qt.Key_VolumeDown]) { hide.stop(); volumeControl.windowVisible = false; Lipstick.compositor.shade.run("shot") }
            else volume.show()
        }
        onVolumeKeyReleased: delete volume.keys[key]
        onShowAudioWarning: { volume.warning = true; volume.show() }
        onWindowVisibleChanged: if (volumeControl.windowVisible) volume.show()
    }
    function show() { if (volumeControl.windowVisible) { pill.open = true; if (!warning) hide.restart(); else hide.stop() } }
    Timer { id: hide; interval: 1500; onTriggered: pill.open = false }

    Turned {
        id: area
        Rectangle {
            id: pill
            property bool open
            readonly property real barX: look.gutter + look.s24 + look.s12
            anchors.horizontalCenter: parent.horizontalCenter
            y: open ? area.notch : -height - look.s8
            width: 240 * look.u; height: look.s48; radius: height / 2
            color: look.c.menu
            Behavior on y { NumberAnimation { duration: look.quick; easing.type: Easing.OutCubic; onRunningChanged: if (!running && !pill.open) volumeControl.windowVisible = false } }
            Sign { x: look.gutter; anchors.verticalCenter: parent.verticalCenter; sign: volume.ringing ? volume.mute ? "system-ringtone-mute" : "system-ringtone" : volume.mute ? "system-volume-mute" : "system-volume"; color: look.c.onMenu }
            Rectangle { id: groove; x: pill.barX; width: parent.width - x - look.s24; height: look.s8; radius: height / 2; anchors.verticalCenter: parent.verticalCenter; color: look.c.onMenu; opacity: .2 }
            Rectangle {
                x: groove.x; width: groove.width * volumeControl.volume / Math.max(1, volumeControl.maximumVolume); height: groove.height; radius: height / 2
                anchors.verticalCenter: parent.verticalCenter
                color: volumeControl.volume > volumeControl.safeVolume && volumeControl.safeVolume ? look.c.bad : look.c.page ? look.c.accent : look.c.onMenu
                Behavior on width { NumberAnimation { duration: look.quick } }
            }
        }
        Rectangle {
            visible: volume.warning
            anchors { horizontalCenter: parent.horizontalCenter; top: pill.bottom; topMargin: look.s12 }
            width: phone.width - 2 * look.gutter; height: text.height + 2 * look.s16 + buttons.height; radius: look.r24
            color: look.c.menu
            Label {
                id: text
                x: look.gutter; y: look.s16; width: parent.width - 2 * x
                wrapMode: Text.Wrap
                text: "Loud sound over a long time can harm your hearing. Turn the volume up anyway?"
                color: look.c.onMenu; font.pixelSize: look.body
            }
            Row {
                id: buttons
                anchors { right: parent.right; rightMargin: look.s8; bottom: parent.bottom }
                Repeater {
                    model: ["Keep It Low", "Turn Up"]
                    MouseArea {
                        width: word.width + 2 * look.gutter; height: look.s48 + look.s8
                        onClicked: { volumeControl.setWarningAcknowledged(index === 1); volume.warning = false; volume.show() }
                        Label { id: word; anchors.centerIn: parent; text: modelData; color: index ? look.c.bad : look.c.accent }
                    }
                }
            }
        }
    }
}
