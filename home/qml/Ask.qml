import QtQuick 2.6

// A question of the home screen's own with what has to be typed for it: the password of a network, the code of a Bluetooth device, a VPN.
// What is typed goes back to the one who asked, and nowhere else.
Rectangle {
    id: ask

    property string title
    property string text
    property string code                    // large, to be compared or typed somewhere else
    property string bad                     // what went wrong before
    property var fields: []                 // { name, label, secret, value, least, digits }
    property var words: ["Cancel", "OK"]    // the last one is the yes
    property bool shown
    property var typed: ({})
    readonly property bool ready: fields.every(function (f) { return (ask.typed[f.name] || "").length >= (f.least || 0) })
    default property alias more: below.data
    signal done(bool yes, var values)

    // What connman describes for a network or a VPN: each field with a type, whether it is needed, and perhaps a value
    function describe(details) {
        var names = { Passphrase: "Password", Identity: "User Name", Username: "User Name" }, list = []
        for (var name in details) {
            var d = details[name]
            if (d.Requirement === "informational" || d.Requirement === "control" || d.Requirement === "alternate") continue
            list.push({ name: name, label: names[name] || name, secret: d.Type === "password" || /password|passphrase|pin$/i.test(name),
                        least: d.Type === "psk" ? 8 : d.Requirement === "mandatory" ? 1 : 0, value: d.Value || "" })
        }
        return list
    }
    function type(name, text) { var t = typed; t[name] = text; typed = t }
    onFieldsChanged: { var start = {}; fields.forEach(function (f) { start[f.name] = f.value || "" }); typed = start }

    x: look.s8; y: look.underNotch
    width: phone.width - 2 * x; height: rows.height + 2 * look.s16; radius: look.r24
    color: look.c.page ? look.c.menu : look.c.sheet
    MouseArea { anchors.fill: parent }
    Column {
        id: rows
        y: look.s16
        width: parent.width
        spacing: look.s12
        Label { x: look.gutter; width: parent.width - 2 * x; elide: Text.ElideRight; maximumLineCount: 2; wrapMode: Text.Wrap; text: ask.title; color: look.c.on; font.pixelSize: look.title }
        Label { x: look.gutter; width: parent.width - 2 * x; visible: text !== ""; wrapMode: Text.Wrap; text: ask.text; color: look.c.sub; font { family: look.medium; pixelSize: look.body } }
        Label { x: look.gutter; visible: text !== ""; text: ask.code; color: look.c.on; font { family: look.clockFace + "," + look.semibold; weight: Font.Normal; pixelSize: look.degrees; letterSpacing: look.s4 } }
        Label { x: look.gutter; width: parent.width - 2 * x; visible: text !== ""; wrapMode: Text.Wrap; text: ask.bad; color: look.c.bad }
        Repeater {
            model: ask.shown ? ask.fields : []
            Column {
                x: look.gutter
                width: rows.width - 2 * x
                spacing: look.s4
                Label { text: modelData.label; color: look.c.sub; font.pixelSize: look.tiny }
                Rectangle {
                    width: parent.width; height: look.s48; radius: look.r12; color: look.c.chip
                    TextInput {
                        id: input
                        anchors { left: parent.left; right: eye.left; top: parent.top; bottom: parent.bottom; leftMargin: look.gutter }
                        verticalAlignment: Text.AlignVCenter
                        clip: true
                        text: modelData.value || ""
                        echoMode: modelData.secret && !eye.open ? TextInput.Password : TextInput.Normal
                        inputMethodHints: (modelData.digits ? Qt.ImhDigitsOnly : Qt.ImhNoAutoUppercase) | Qt.ImhNoPredictiveText | (modelData.secret ? Qt.ImhSensitiveData : 0)
                        color: look.c.on
                        font { family: look.medium; pixelSize: look.body }
                        onTextChanged: ask.type(modelData.name, text)
                        onAccepted: if (ask.ready) ask.done(true, ask.typed)
                        Component.onCompleted: if (index === 0) forceActiveFocus()
                    }
                    MouseArea {
                        id: eye
                        property bool open
                        anchors.right: parent.right
                        width: modelData.secret ? word.width + 2 * look.gutter : look.gutter; height: parent.height
                        onClicked: open = !open
                        Label { id: word; visible: !!modelData.secret; anchors.centerIn: parent; text: eye.open ? "Hide" : "Show"; color: look.c.accent }
                    }
                }
            }
        }
        Item { id: below; width: parent.width; height: childrenRect.height; visible: height > 0 }
        Row {
            anchors { right: parent.right; rightMargin: look.gutter }
            spacing: look.s8
            Repeater {
                model: ask.words
                MouseArea {
                    readonly property bool yes: index === ask.words.length - 1 && index > 0
                    width: its.width + 2 * look.gutter; height: look.s48
                    enabled: !yes || ask.ready
                    opacity: enabled ? 1 : .4
                    onClicked: ask.done(yes, ask.typed)
                    Rectangle { anchors.fill: parent; radius: height / 2; color: parent.yes ? look.c.accent : look.c.chip }
                    Label { id: its; anchors.centerIn: parent; text: modelData; color: parent.yes ? look.c.onAccent : look.c.on }
                }
            }
        }
    }
}
