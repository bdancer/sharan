import QtQuick 2.6
import org.nemomobile.lipstick 0.1

// What the home screen asks by itself: over the apps, under the lock screen
Item {
    id: question
    property bool open
    readonly property bool shown: open && !Lipstick.compositor.locked
    visible: opacity > 0
    enabled: shown
    opacity: shown ? 1 : 0
    Behavior on opacity { NumberAnimation { duration: look.quick } }
    signal left()
    Rectangle { anchors.fill: parent; color: look.black; opacity: .5 }
    MouseArea { anchors.fill: parent; onClicked: question.left() }
}
