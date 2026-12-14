import QtQuick 2.6

// A soft shadow around its parent, or around "of". A picture made by shadow.py, so it costs next to nothing.
BorderImage {
    property Item of: parent
    property string form: "card"
    readonly property real out: look.dropOut
    x: (of === parent ? 0 : of.x) - out
    y: (of === parent ? 0 : of.y) - out
    width: of.width + 2 * out
    height: of.height + 2 * out
    opacity: look.drop
    visible: opacity > 0
    source: "icons/shadow-" + form + ".png"
    readonly property int rim: (sourceSize.width - 1) / 2
    border { left: rim; right: rim; top: rim; bottom: rim }
}
