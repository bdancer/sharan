import QtQuick 2.6

// An app's icon in the shared shape. Apps without a drawing in the chosen set get their own icon on a tile.
Item {
    id: tile

    property var app
    property real size
    property string iconId: app ? look.plain(app.iconId) : ""
    readonly property string drawn: look.app(iconId)
    readonly property bool full: !drawn && phone.fillsTile(iconId)     // its picture goes to the edges: a plate behind it would be a frame
    readonly property bool calendar: iconId === "icon-launcher-calendar"

    width: size
    height: size

    Image {
        anchors.fill: parent
        source: tile.drawn
        smooth: true
        mipmap: true
    }

    Column {
        visible: tile.calendar && look.classic
        anchors.centerIn: parent
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            text: Qt.formatDate(wallClock.time, "ddd"); color: look.hue.blue
            font { pixelSize: Math.max(1, tile.size * .18); family: look.semibold }
        }
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            text: wallClock.time.getDate(); color: look.dark
            font { pixelSize: Math.max(1, tile.size * .5); family: look.medium }
        }
    }

    Text {                                  // the drawn sets have room for the number below the rings
        visible: tile.calendar && !look.classic
        anchors { horizontalCenter: parent.horizontalCenter; verticalCenter: parent.verticalCenter; verticalCenterOffset: tile.size * .125 }
        text: wallClock.time.getDate(); color: look.dark
        font { pixelSize: Math.max(1, tile.size * .37); family: look.semibold }
    }

    Rectangle {
        anchors.fill: parent
        visible: !tile.drawn && tile.iconId !== "" && !tile.full
        radius: look.curve(tile.size)
        gradient: Gradient {
            GradientStop { position: 0; color: look.classic ? look.paper : look.tileTop }
            GradientStop { position: 1; color: look.classic ? look.paper : look.tileLow }
        }
        Image {
            anchors.centerIn: parent
            width: Math.round(tile.size * .76); height: width
            sourceSize: Qt.size(width, height)
            fillMode: Image.PreserveAspectFit
            source: tile.drawn || tile.full || !tile.iconId ? "" : /^(image|file):/.test(tile.iconId) ? tile.iconId : "image://theme/" + tile.iconId
        }
    }
    Image {
        visible: tile.full
        anchors.fill: parent
        sourceSize: Qt.size(Math.round(width), Math.round(height))
        source: tile.full ? "image://round/" + tile.iconId : ""
    }
}
