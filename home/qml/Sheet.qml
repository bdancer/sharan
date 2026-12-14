import QtQuick 2.6

// The card behind the system's questions. Another program's dialog fills `area` from the top edge; the card keeps clear of the notch.
Rectangle {
    property rect area: Qt.rect(0, 0, parent.width, parent.height)
    readonly property bool upright: area.y < 1 && area.x < 1 && area.width > phone.width - 2 && area.width < phone.height - 2

    x: area.x + look.s8
    y: area.y + (upright && look.cutout ? look.underNotch : look.s8)
    width: area.width - 2 * look.s8
    height: area.y + area.height - y + (area.height < parent.height - look.s24 ? look.s8 : 0)
    radius: look.r24
    color: look.c.page ? look.c.menu : look.c.sheet
    border { width: 1; color: look.c.line }
}
