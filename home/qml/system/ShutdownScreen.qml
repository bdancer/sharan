import QtQuick 2.6
import ".."

// The last thing on the screen before the phone goes off
Rectangle {
    width: phone.width; height: phone.height
    color: look.black
    opacity: 0
    Component.onCompleted: opacity = 1
    Behavior on opacity { NumberAnimation { duration: look.slow } }
    MouseArea { anchors.fill: parent }
    Label {
        anchors.centerIn: parent
        width: parent.width - 2 * look.gutter
        horizontalAlignment: Text.AlignHCenter
        wrapMode: Text.Wrap
        text: shutdownMode === "reboot" ? "Restarting" : shutdownMode === "userswitch" ? "Switching to " + user : shutdownMode === "userswitchFailed" ? "The user could not be changed" : "Goodbye"
        font.pixelSize: look.heading
    }
}
