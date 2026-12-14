import QtQuick 2.6
import "signs.js" as Signs

// A sign of the status bar or the volume by its name in signs.js, as high as the clock's digits. Battery and Wi-Fi are wider than high.
Glyph {
    property string sign
    height: look.signs
    width: visible ? height * implicitWidth / Math.max(1, implicitHeight) : 0
    sourceSize: Qt.size(0, 0)
    file: sign ? Signs.file(sign) : ""
    visible: sign !== ""
    smooth: true
    mipmap: true
}
