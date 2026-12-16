import QtQuick 2.6

// What the test programs show: made up, like every name and message in the tests
Rectangle {
    id: page
    property int taps
    readonly property real wide: turned ? height : width
    color: kind === "dialog" || kind === "overlay" ? "transparent" : paint
    Rectangle { visible: kind === "overlay"; y: 1500; width: parent.width; height: parent.height - y; color: "#16161e" }
    MouseArea { anchors.fill: parent; enabled: kind !== "overlay"; onClicked: console.log("APP tap " + ++page.taps) }
    Item {
        anchors.centerIn: parent
        width: page.wide; height: turned ? parent.width : parent.height; rotation: turned ? 90 : 0
        Text { x: 46; y: kind === "overlay" ? 1560 : 120; width: page.wide - 92; wrapMode: Text.Wrap; color: "white"; font.pixelSize: 64; text: name + (page.taps ? " · " + page.taps : "") }
        Column {
            visible: kind === "" && field === ""
            x: 46; y: 260; spacing: 30
            Repeater { model: 9; Rectangle { width: page.wide - 92; height: 170; radius: 40; color: "#22ffffff" } }
        }
        // Something to type in, of the kind that was asked for. What stands in it is said in the log, for the tests of the keyboard.
        Rectangle {
            visible: field !== ""
            x: 46; y: 230; width: page.wide - 92; height: field === "free" ? 420 : 130; radius: 30; color: "#22ffffff"
            TextEdit {
                id: lines
                anchors { fill: parent; margins: 30 }
                visible: field === "free"; focus: visible
                wrapMode: TextEdit.Wrap; color: "white"; font.pixelSize: 54
                onTextChanged: console.log("APP text " + JSON.stringify(text))
                onCursorPositionChanged: console.log("APP cursor " + cursorPosition)
            }
            TextInput {
                anchors { fill: parent; margins: 30 }
                visible: field !== "free" && field !== ""; focus: visible
                clip: true; color: "white"; font.pixelSize: 54
                echoMode: [TextInput.Normal, TextInput.Password][+(field === "hidden")]
                inputMethodHints: ({ plain: Qt.ImhNoAutoUppercase + Qt.ImhNoPredictiveText, words: Qt.ImhNoAutoUppercase, number: Qt.ImhDigitsOnly, phone: Qt.ImhDialableCharactersOnly,
                                     email: Qt.ImhEmailCharactersOnly, url: Qt.ImhUrlCharactersOnly })[field] || Qt.ImhNone
                onTextChanged: console.log("APP text " + JSON.stringify(text))
                onAccepted: console.log("APP enter")
            }
        }
    }
}
