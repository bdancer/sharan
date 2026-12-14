import QtQuick 2.6

// One notification: tap opens it, swiping it sideways clears it.
MouseArea {
    id: row

    property var note
    property bool masked        // the phone is locked and may not tell what it says
    property bool solid         // lies on the wallpaper, so it needs a full background
    readonly property color ink: solid ? look.c.onMenu : look.c.on
    readonly property color faint: solid ? Qt.rgba(ink.r, ink.g, ink.b, .72) : look.c.sub
    readonly property var actions: (!masked && note && note.remoteActions || []).filter(function (a) { return a.displayName && a.name !== "default" && a.name !== "app" && a.type !== "input" })
    property real x0
    property real y0
    property bool sliding

    height: body.height + 2 * look.s12
    onPressed: { preventStealing = solid && !!ListView.view && !ListView.view.interactive; x0 = mouse.x; y0 = mouse.y; sliding = false }
    onPositionChanged: {
        if (!sliding && note.userRemovable && Math.abs(mouse.x - x0) > 7 * u) { sliding = true; preventStealing = true }
        if (sliding) sheet.x += mouse.x - x0 - sheet.x
    }
    onReleased: {
        preventStealing = false
        if (solid && !sliding && y0 - mouse.y > 20 * u) { sliding = true; shade.swiped(y0 - mouse.y) }    // a swipe up that began on this row
        if (Math.abs(sheet.x) > width * .35) note.removeRequested(); else back.start()
    }
    onCanceled: { preventStealing = false; back.start() }
    onClicked: if (!sliding) act("")
    // On a locked phone the tap is kept until the code was right. name: of a button, none for the notification itself
    function act(name) {
        var n = note, go = function () { if (!n) return; if (name) n.actionInvoked(name, ""); else { n.actionInvoked("default"); shade.hide() } }
        if (shade.may(go)) go()
    }
    NumberAnimation { id: back; target: sheet; property: "x"; to: 0; duration: look.calm; easing.type: Easing.OutCubic }

    Item {
        id: sheet
        width: row.width
        height: row.height
        opacity: 1 - Math.abs(x) / width
        Rectangle { anchors.fill: parent; radius: look.r16; color: solid ? look.c.menu : row.pressed ? look.c.press : look.c.chip }
        Face { id: icon; x: look.gutter; y: look.s12; note: row.note }
        Column {
            id: body
            spacing: look.s4
            x: icon.x + icon.width + look.s12; y: look.s12
            width: parent.width - x - look.gutter
            Item {
                width: parent.width; height: title.height
                Label { id: title; width: parent.width - when.width - look.s8; elide: Text.ElideRight; color: row.ink; font.pixelSize: look.body
                        text: row.note ? (!row.masked && row.note.summary || row.note.appName || "Notification").split("\n")[0] : "" }
                Label { id: when; anchors { right: parent.right; baseline: title.baseline } color: row.faint; font.pixelSize: look.tiny
                        text: row.note ? look.ago(row.note.timestamp, wallClock.time) : "" }
            }
            Label { visible: !!text; width: parent.width; wrapMode: Text.Wrap; maximumLineCount: 3; elide: Text.ElideRight; color: row.faint; font { family: look.medium; pixelSize: look.small }
                    text: !row.note ? "" : row.masked ? "Unlock to read" : row.note.body || "" }
            Flow {
                visible: row.actions.length > 0
                width: parent.width
                spacing: look.s8
                Repeater {
                    model: row.actions
                    MouseArea {
                        width: name.width + 2 * look.s16; height: look.s48
                        onClicked: row.act(modelData.name)
                        Rectangle { anchors { fill: parent; topMargin: look.s8; bottomMargin: look.s8 } radius: height / 2; color: look.c.accent }
                        Label { id: name; anchors.centerIn: parent; text: modelData.displayName; color: look.c.onAccent }
                    }
                }
            }
        }
    }
}
