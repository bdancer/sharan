import QtQuick 2.6
import Sailfish.Silica 1.0
import Sailfish.Silica.private 1.0 as Ink
import "signs.js" as Signs

// A sign of the status bar or the volume, asked for by the name of Jolla's icon: our drawing if we have one, otherwise the system's own.
SilicaItem {
    id: sign
    property string source
    property color color: palette.primaryColor
    // "...status-battery-low-<tenths>" and "...-charge-<tenths>": the empty battery in the color of the others, what is left in red,
    // or in green with the bolt over it
    readonly property bool charge: /status-battery-charge-\d+$/.test(String(source))
    readonly property string low: (String(source).match(/status-battery-(?:low|charge)-(\d+)$/) || ["", ""])[1]
    readonly property string ours: Signs.file(low ? "status-battery-0" : source)
    implicitWidth: ours ? implicitHeight * image.implicitWidth / Math.max(1, image.implicitHeight) : image.implicitWidth     // battery and Wi-Fi are wider than high
    implicitHeight: ours ? Theme.iconSizeExtraSmall : image.implicitHeight
    HighlightImage {
        id: image
        anchors.fill: parent
        fillMode: Image.PreserveAspectFit
        source: sign.ours ? Qt.resolvedUrl(sign.ours) : sign.source
        color: sign.color
    }
    HighlightImage {
        anchors.fill: parent
        visible: !!sign.low
        fillMode: Image.PreserveAspectFit
        source: sign.low ? Qt.resolvedUrl(Signs.file("status-battery-" + (sign.charge ? "charge-" : "") + "fill-" + sign.low)) : ""
        color: sign.charge ? Ink.Skin.c.ink[3] : Theme.errorColor
    }
    HighlightImage {
        anchors.fill: parent
        visible: sign.charge
        fillMode: Image.PreserveAspectFit
        source: sign.charge ? Qt.resolvedUrl(Signs.file("status-battery-bolt")) : ""
        color: sign.color
    }
}
