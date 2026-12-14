import QtQuick 2.6

// Digits to type a code or a number with. "code" is shown as dots, unless it is a number to call.
Item {
    id: pad

    property string title
    property string note
    property bool bad                       // the note is about a mistake
    property int least: 1
    property int most: 42
    property bool open                      // a number to call: can be read
    property string action: "OK"
    property string other                   // what the button below does instead
    property string code
    property bool waiting
    signal entered(string code)
    signal otherPressed()
    signal left()

    readonly property real key: 3 * look.s24 + look.s4
    function clear() { code = "" }
    function shake() { shiver.restart() }

    MouseArea { anchors.fill: parent }      // nothing goes through to what is below
    Column {
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: look.s48 }
        spacing: look.s24
        Column {
            anchors.horizontalCenter: parent.horizontalCenter
            spacing: look.s8
            Label { anchors.horizontalCenter: parent.horizontalCenter; text: pad.title; color: look.c.on; font.pixelSize: look.title }
            Label {
                anchors.horizontalCenter: parent.horizontalCenter
                width: pad.width - 2 * look.gutter; height: 2 * look.s24
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.Wrap
                text: pad.note; color: pad.bad ? look.c.bad : look.c.sub
            }
        }
        Item {                              // a dot for every digit
            id: dots
            anchors.horizontalCenter: parent.horizontalCenter
            width: pad.width - 2 * look.gutter; height: look.s32
            Row {
                visible: !pad.open
                anchors.centerIn: parent
                spacing: Math.min(look.s12, (dots.width - pad.code.length * look.s12) / Math.max(1, pad.code.length))
                Repeater { model: pad.code.length; Rectangle { width: look.s12; height: width; radius: width / 2; color: look.c.on } }
            }
            Label { visible: pad.open; anchors.centerIn: parent; text: pad.code; color: look.c.on; font { family: look.clockFace + "," + look.semibold; pixelSize: look.heading } }
            SequentialAnimation {
                id: shiver
                NumberAnimation { target: dots; property: "anchors.horizontalCenterOffset"; to: look.s12; duration: 60 }
                NumberAnimation { target: dots; property: "anchors.horizontalCenterOffset"; to: -look.s12; duration: 90 }
                NumberAnimation { target: dots; property: "anchors.horizontalCenterOffset"; to: 0; duration: 60 }
            }
        }
        Grid {
            anchors.horizontalCenter: parent.horizontalCenter
            columns: 3; columnSpacing: look.s24; rowSpacing: look.s16
            Repeater {
                model: ["1", "2", "3", "4", "5", "6", "7", "8", "9", "back", "0", "ok"]
                MouseArea {
                    id: button
                    readonly property bool ready: modelData === "ok" ? pad.code.length >= pad.least : modelData !== "back" || pad.code !== ""
                    width: pad.key; height: width
                    enabled: !pad.waiting && ready
                    opacity: ready ? 1 : .4
                    onClicked: {
                        if (modelData === "ok") { pad.entered(pad.code); return }
                        if (modelData === "back") pad.code = pad.code.slice(0, -1)
                        else if (pad.code.length < pad.most) pad.code += modelData
                    }
                    onPressAndHold: if (modelData === "back") pad.clear()
                    Rectangle {
                        anchors.fill: parent; radius: width / 2
                        color: modelData === "ok" ? look.c.accent : button.pressed ? look.c.press : look.c.chip
                    }
                    Label {
                        visible: !sign.visible
                        anchors.centerIn: parent
                        text: modelData === "ok" ? pad.action : modelData
                        color: modelData === "ok" ? look.c.onAccent : look.c.on
                        font { family: modelData === "ok" ? look.semibold : look.clockFace + "," + look.semibold; weight: Font.Normal; pixelSize: modelData === "ok" ? look.body : look.heading }
                    }
                    Glyph { id: sign; visible: modelData === "back"; anchors.centerIn: parent; file: "icons/icon-m-backspace-keypad.png"; color: look.c.on }
                }
            }
        }
        Item {
            anchors.horizontalCenter: parent.horizontalCenter
            width: pad.width - 2 * look.gutter; height: look.s48
            Repeater {
                model: [pad.other, "Cancel"]
                MouseArea {
                    visible: !!modelData
                    x: index ? parent.width - width : 0
                    width: word.width + 2 * look.gutter; height: look.s48
                    onClicked: index ? pad.left() : pad.otherPressed()
                    Label { id: word; anchors.centerIn: parent; text: modelData; color: look.c.sub }
                }
            }
        }
    }
}
