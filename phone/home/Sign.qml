import QtQuick 2.6
import Sailfish.Silica 1.0
import "signs.js" as Signs

// A sign of the status bar or the volume, asked for by the name of Jolla's icon: our drawing if we have one, otherwise the system's own.
SilicaItem {
    id: sign
    property string source
    property color color: palette.primaryColor
    readonly property string ours: Signs.file(source)
    implicitWidth: ours ? implicitHeight * image.implicitWidth / Math.max(1, image.implicitHeight) : image.implicitWidth     // battery and Wi-Fi are wider than high
    implicitHeight: ours ? Theme.iconSizeExtraSmall : image.implicitHeight
    HighlightImage {
        id: image
        anchors.fill: parent
        fillMode: Image.PreserveAspectFit
        source: sign.ours ? Qt.resolvedUrl(sign.ours) : sign.source
        color: sign.color
    }
}
