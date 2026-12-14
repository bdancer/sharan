import QtQuick 2.6
import org.nemomobile.lipstick 0.1

// What a computer may do when the phone is plugged into it
MouseArea {
    id: usb

    readonly property var names: ({ "charging_only": "Charging Only", "mtp_mode": "File Transfer", "developer_mode": "Developer Mode", "connection_sharing": "USB Tethering",
                                    "pc_suite": "PC Suite", "adb_mode": "Android Debugging", "diag_mode": "Diagnostics" })        // as in Settings
    // in the order above: what changes nothing comes first. None is marked: the question comes while no mode is chosen yet
    readonly property var modes: Object.keys(names).filter(function (m) { return usbModeSelector.supportedModes.indexOf(m) >= 0 && usbModeSelector.availableModes.indexOf(m) >= 0 })

    visible: opacity > 0
    enabled: usbModeSelector.windowVisible && !Lipstick.compositor.locked
    opacity: enabled ? 1 : 0
    Behavior on opacity { NumberAnimation { duration: look.quick } }
    onClicked: usbModeSelector.windowVisible = false
    Rectangle { anchors.fill: parent; color: look.black; opacity: .5 }
    Rectangle {
        x: look.s8; y: parent.height - height - look.s8
        width: parent.width - 2 * x; height: rows.height + 2 * look.s16; radius: look.r24
        color: look.c.page ? look.c.menu : look.c.sheet
        MouseArea { anchors.fill: parent }
        Column {
            id: rows
            y: look.s16
            width: parent.width
            Label { x: look.gutter; height: look.s48; verticalAlignment: Text.AlignVCenter; text: "USB"; color: look.c.on; font.pixelSize: look.title }
            Repeater {
                model: usb.modes
                MouseArea {
                    id: row
                    width: rows.width; height: look.s48
                    onClicked: { usbModeSelector.setMode(modelData); usbModeSelector.windowVisible = false }
                    Rectangle { anchors.fill: parent; color: look.c.press; visible: row.pressed }
                    Rectangle { x: look.gutter; width: parent.width - 2 * x; height: 1; color: look.c.line }
                    Label { x: look.gutter; anchors.verticalCenter: parent.verticalCenter; text: usb.names[modelData]; color: look.c.on; font { family: look.medium; pixelSize: look.body } }
                }
            }
        }
    }
}
