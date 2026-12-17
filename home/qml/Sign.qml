import QtQuick 2.6
import "signs.js" as Signs

// A sign of the status bar or the volume by its name in signs.js, as high as the clock's digits. Battery and Wi-Fi are wider than high.
Glyph {
    id: glyph
    property string sign
    // "status-battery-low-<tenths>" and "status-battery-charge-<tenths>": the empty battery in the color of the others, what is left
    // in red, or in green with the bolt over it
    readonly property bool charge: /^status-battery-charge-\d+$/.test(sign)
    readonly property string low: /^status-battery-(low|charge)-\d+$/.test(sign) ? sign.split("-").pop() : ""
    height: look.signs
    width: visible ? height * implicitWidth / Math.max(1, implicitHeight) : 0
    sourceSize: Qt.size(0, 0)
    file: sign ? Signs.file(low ? "status-battery-0" : sign) : ""
    visible: sign !== ""
    smooth: true
    mipmap: true
    Glyph {
        anchors.fill: parent
        visible: !!glyph.low
        sourceSize: Qt.size(0, 0)
        file: glyph.low ? Signs.file("status-battery-" + (glyph.charge ? "charge-" : "") + "fill-" + glyph.low) : ""
        color: look.ink(glyph.charge ? 3 : 0)
        smooth: true
        mipmap: true
    }
    Glyph {
        anchors.fill: parent
        visible: glyph.charge
        sourceSize: Qt.size(0, 0)
        file: glyph.charge ? Signs.file("status-battery-bolt") : ""
        color: glyph.color
        smooth: true
        mipmap: true
    }
}
