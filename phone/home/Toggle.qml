import QtQuick 2.6

// A row with a switch
MouseArea {
    id: toggle
    property string icon
    property string text
    property bool on
    height: look.s48
    Glyph { id: sign; x: look.gutter; anchors.verticalCenter: parent.verticalCenter; visible: !!toggle.icon; width: look.s24; source: toggle.icon ? "icons/icon-m-" + toggle.icon + ".png" : ""; color: look.c.sub }
    Label { x: look.gutter + (toggle.icon ? sign.width + look.s12 : 0); anchors.verticalCenter: parent.verticalCenter; text: toggle.text; color: look.c.on; font { family: medium.name; pixelSize: look.body } }
    Rectangle {
        anchors { right: parent.right; rightMargin: look.gutter; verticalCenter: parent.verticalCenter }
        width: look.s48; height: look.s24 + look.s4; radius: height / 2
        color: toggle.on ? look.go : look.track
        Rectangle {
            x: toggle.on ? parent.width - width - look.s4 : look.s4
            anchors.verticalCenter: parent.verticalCenter
            width: parent.height - 2 * look.s4; height: width; radius: width / 2
            color: look.light
            Behavior on x { NumberAnimation { duration: look.quick } }
        }
    }
}
