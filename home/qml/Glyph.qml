import QtQuick 2.6

// One of our line drawings (icons/*.png) in any color.
Image {
    property string name                // "cc-<name>"
    property string file: name ? "icons/cc-" + name + ".png" : ""
    property color color: look.light
    width: look.glyph
    height: width
    sourceSize.width: Math.ceil(width)
    fillMode: Image.PreserveAspectFit
    source: file ? "image://tint/" + String(Qt.lighter(color, 1)).slice(1) + String(Qt.resolvedUrl(file)).replace("file://", "") : ""
}
