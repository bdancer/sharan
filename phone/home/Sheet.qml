import QtQuick 2.6
import Sailfish.Silica 1.0

// The card behind the system's questions. Jolla's dialogs fill `area` from the top edge; the card keeps clear of the notch.
Rectangle {
    property rect area: Qt.rect(0, 0, parent.width, parent.height)

    x: area.x + look.s8
    y: area.y + (area.y < 1 && area.x < 1 && area.width > Screen.width - 2 && area.width < Screen.height - 2 && look.cutout ? look.underNotch : look.s8)
    width: area.width - 2 * look.s8
    height: area.y + area.height - y + (area.height < parent.height - look.s24 ? look.s8 : 0)
    radius: look.r24
    color: look.c.page ? look.c.menu : look.c.sheet
    border { width: 1; color: look.c.line }
    Look { id: look }
}
