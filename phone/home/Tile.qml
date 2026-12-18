import QtQuick 2.6
import Sailfish.Lipstick 1.0
import Sailfish.Silica.private 1.0 as Parts

// An app's icon in the shared shape. Apps without a drawing in the chosen set get their own icon on a tile.
Item {
    id: tile

    property var app
    property real size
    property string iconId: app ? app.iconId : ""
    readonly property string drawn: Parts.Skin.app(iconId)
    readonly property bool calendar: iconId === "icon-launcher-calendar"
    // An app's own picture that goes to the edges gets no plate, which would be a frame (as RoundPictures::fills)
    readonly property string picture: {
        var id = iconId.replace(/#serial=\d+$/, "")
        return drawn || !id ? "" : /^(file|image):/.test(id) ? id : id.charAt(0) === "/" ? "file://" + id : "image://theme/" + id
    }
    property bool full: false

    width: size
    height: size

    Image {
        anchors.fill: parent
        source: tile.drawn
        smooth: true
        mipmap: true
    }

    Column {
        visible: tile.calendar && Parts.Skin.classic
        anchors.centerIn: parent
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            text: Qt.formatDate(wallClock.time, "ddd"); color: look.hue.blue
            font { pixelSize: Math.max(1, tile.size * .18); family: semibold.name }
        }
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            text: wallClock.time.getDate(); color: look.dark
            font { pixelSize: Math.max(1, tile.size * .5); family: medium.name }
        }
    }

    Text {                                  // the drawn sets have room for the number below the rings
        visible: tile.calendar && !Parts.Skin.classic
        anchors { horizontalCenter: parent.horizontalCenter; verticalCenter: parent.verticalCenter; verticalCenterOffset: tile.size * .125 }
        text: wallClock.time.getDate(); color: look.dark
        font { pixelSize: Math.max(1, tile.size * .37); family: semibold.name }
    }

    Canvas {                                // looks at the middles of the sides and the corners of our shape
        id: probe
        width: 62; height: 62
        opacity: 0                          // not visible: false, which would never paint
        readonly property string picture: tile.picture
        onPictureChanged: check()
        Component.onCompleted: check()
        onImageLoaded: requestPaint()
        function check() { tile.full = false; if (picture) { if (isImageLoaded(picture)) requestPaint(); else loadImage(picture) } }
        onPaint: {
            var c = getContext("2d")
            c.clearRect(0, 0, 62, 62)
            if (!picture || !isImageLoaded(picture))
                return
            c.drawImage(picture, 0, 0, 62, 62)
            var a = c.getImageData(0, 0, 62, 62).data, inside = Math.floor(62 * 17 / 62 * .293) + 2
            var solid = function (x, y) { return a[(y * 62 + x) * 4 + 3] > 240 && a[((61 - y) * 62 + 61 - x) * 4 + 3] > 240 }
            tile.full = solid(31, 1) && solid(1, 31) && solid(inside, inside) && solid(61 - inside, inside)
            c.clearRect(0, 0, 62, 62)
        }
    }

    Image {
        visible: tile.full
        anchors.fill: parent
        sourceSize: Qt.size(Math.round(width), Math.round(height))
        source: tile.full ? tile.picture : ""
        smooth: true
    }

    Rectangle {
        anchors.fill: parent
        visible: !tile.drawn && tile.iconId !== "" && !tile.full
        radius: look.curve(tile.size)
        gradient: Gradient {
            GradientStop { position: 0; color: Parts.Skin.classic ? look.paper : look.tileTop }
            GradientStop { position: 1; color: Parts.Skin.classic ? look.paper : look.tileLow }
        }
        LauncherIcon {
            anchors.centerIn: parent
            size: Math.round(tile.size * .76)
            icon: tile.drawn || tile.full ? "" : tile.iconId
        }
    }
}
