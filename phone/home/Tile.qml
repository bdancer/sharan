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

    Rectangle {
        anchors.fill: parent
        visible: !tile.drawn && tile.iconId !== ""
        radius: look.curve(tile.size)
        gradient: Gradient {
            GradientStop { position: 0; color: Parts.Skin.classic ? look.paper : look.tileTop }
            GradientStop { position: 1; color: Parts.Skin.classic ? look.paper : look.tileLow }
        }
        LauncherIcon {
            anchors.centerIn: parent
            size: Math.round(tile.size * .76)
            icon: tile.drawn ? "" : tile.iconId
        }
    }
}
