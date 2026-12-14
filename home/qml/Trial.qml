import QtQuick 2.6

// After "sharan-home on": nobody has said yet that this home screen works on this phone. Without an answer the original comes back, see
// src/switch.h.
Rectangle {
    id: trial

    property real ends: phone.trialEnds()
    property int seconds: 1
    readonly property bool on: ends > 0
    readonly property var words: ["Go Back", "Keep"]

    function finish(yes) { ends = 0; phone.keepHome(yes) }
    visible: on
    x: look.s8; y: look.underNotch
    width: phone.width - 2 * x; height: rows.height + 2 * look.s16; radius: look.r24
    color: look.c.page ? look.c.menu : look.c.sheet
    MouseArea { anchors.fill: parent }
    Timer {
        interval: 500; repeat: true; running: trial.on; triggeredOnStart: true
        onTriggered: { trial.seconds = Math.ceil((trial.ends - Date.now()) / 1000); if (trial.seconds <= 0) trial.finish(false) }
    }
    Column {
        id: rows
        x: look.gutter; y: look.s16
        width: parent.width - 2 * x
        spacing: look.s12
        Label { width: parent.width; text: "Keep This Home Screen?"; color: look.c.on; font.pixelSize: look.title }
        Label { width: parent.width; wrapMode: Text.Wrap; color: look.c.sub; font { family: look.medium; pixelSize: look.body }
            text: "If you don't answer, the original comes back in " + Math.floor(trial.seconds / 60) + ":" + ("0" + trial.seconds % 60).slice(-2) + "." }
        Row {
            anchors.right: parent.right
            spacing: look.s8
            Repeater {
                model: trial.words
                MouseArea {
                    width: word.width + 2 * look.gutter; height: look.s48
                    onClicked: trial.finish(index === 1)
                    Rectangle { anchors.fill: parent; radius: height / 2; color: index ? look.c.accent : look.c.chip }
                    Label { id: word; anchors.centerIn: parent; text: modelData; color: index ? look.c.onAccent : look.c.on }
                }
            }
        }
    }
}
