import QtQuick 2.6
import org.nemomobile.lipstick 0.1

// The screen as the app in front holds it: what pops up over a turned app is turned too
Item {
    id: turned
    readonly property int angle: Lipstick.compositor ? Lipstick.compositor.angle : 0
    readonly property real notch: angle === 0 ? look.underNotch : look.s8
    anchors.centerIn: parent
    width: angle % 180 ? phone.height : phone.width
    height: angle % 180 ? phone.width : phone.height
    rotation: angle
}
