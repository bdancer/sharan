import QtQuick 2.6

// What a row of a list or menu looks like under the finger. Only the first and the last row have the list's round corners.
Item {
    property bool first
    property bool last
    property alias radius: shape.radius
    property alias color: shape.color

    anchors.fill: parent
    clip: true
    Rectangle {
        id: shape
        y: parent.first ? 0 : -radius
        width: parent.width
        height: parent.height - y + (parent.last ? 0 : radius)
    }
}
