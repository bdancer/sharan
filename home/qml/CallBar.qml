import QtQuick 2.6
import Nemo.DBus 2.0
import org.nemomobile.lipstick 0.1
import org.nemomobile.voicecall 1.0

// A call that goes on while its window is out of the way: a tap brings it back
MouseArea {
    id: bar

    readonly property var call: calls.activeVoiceCall
    height: look.s48
    visible: !!call
    onClicked: if (Lipstick.compositor.calls.lowered) Lipstick.compositor.calls.lift(); else caller.call("showOngoing", [])
    VoiceCallManager { id: calls }
    DBusInterface { id: caller; service: "com.jolla.voicecall.ui"; path: "/"; iface: "com.jolla.voicecall.ui" }
    Rectangle { anchors.fill: parent; radius: height / 2; color: look.hue.green }
    Glyph { id: sign; x: look.gutter; width: look.s24; anchors.verticalCenter: parent.verticalCenter; file: "icons/icon-m-call.png"; color: look.light }
    Label {
        anchors { left: sign.right; leftMargin: look.s12; right: length.left; rightMargin: look.s8; verticalCenter: parent.verticalCenter }
        elide: Text.ElideRight
        text: bar.call ? "Return to Call" : ""
    }
    Label {
        id: length
        readonly property int seconds: bar.call ? Math.floor(bar.call.duration) : 0
        anchors { right: parent.right; rightMargin: look.gutter; verticalCenter: parent.verticalCenter }
        text: Math.floor(seconds / 60) + ":" + ("0" + seconds % 60).slice(-2)
    }
}
