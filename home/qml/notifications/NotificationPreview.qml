import QtQuick 2.6
import org.nemomobile.lipstick 0.1
import ".."

// A new notification comes down from the top edge for a moment. A tap opens it, a swipe up or to a side puts it away.
Item {
    id: preview

    property var note: null                 // stays while it goes away
    readonly property var next: notificationPreviewPresenter.notification
    readonly property var wallClock: Lipstick.compositor.clock
    readonly property bool masked: !Lipstick.compositor.system.mayRead
    property bool open
    // the lock screen shows it in its list already, and a banner would lie on the clock
    readonly property bool listed: Lipstick.compositor.lock.lit && !Lipstick.compositor.front && !(next && next.isTransient)

    width: phone.width; height: phone.height
    Connections { target: Lipstick.compositor.shade; onShownChanged: if (Lipstick.compositor.shade.shown) preview.open = false }
    onNextChanged: if (next) { note = next; card.x = 0; open = !listed && !Lipstick.compositor.shade.shown; if (open) stay.restart(); else done() } else open = false
    function done() { if (!open && card.y <= -card.height) { note = null; following.start() } }

    Timer { id: stay; interval: 5000; running: preview.open && !touch.pressed; onTriggered: preview.open = false }
    // the next one is asked for when this turn is over: the presenter is still busy with the one that went
    Timer {
        id: following
        interval: 1
        onTriggered: notificationPreviewPresenter.showNextNotification()
    }

    Turned {
        id: area
        clip: false
        Item {
            id: card
            readonly property string title: !preview.note ? "" : preview.masked ? preview.note.appName : preview.note.previewSummary || preview.note.appName
            readonly property string text: !preview.note ? "" : preview.masked ? "Unlock to read" : preview.note.previewBody
            readonly property real edge: look.s8
            x: 0
            width: Math.min(parent.width, phone.width); height: rows.height + 2 * look.s12
            anchors.horizontalCenterOffset: 0
            y: preview.open ? area.notch : -height - look.s8
            opacity: 1 - Math.min(1, Math.abs(x) / width)
            Behavior on y { NumberAnimation { duration: look.calm; easing.type: Easing.OutCubic; onRunningChanged: if (!running) preview.done() } }

            Shadow { of: sheet }
            Rectangle {
                id: sheet
                x: card.edge; width: card.width - 2 * x; height: card.height
                radius: look.r16; color: look.c.menu
                Face { id: face; x: look.gutter - card.edge; y: look.s12; note: preview.note }
                Column {
                    id: rows
                    x: face.x + face.width + look.s12; y: look.s12
                    width: parent.width - x - look.gutter
                    spacing: look.s4
                    Label { width: parent.width; elide: Text.ElideRight; text: card.title.split("\n")[0]; color: look.c.onMenu; font.pixelSize: look.body }
                    Label { visible: text !== ""; width: parent.width; elide: Text.ElideRight; wrapMode: Text.Wrap; maximumLineCount: 2; text: card.text; color: look.c.onMenu; opacity: .72; font.family: look.medium }
                    Row {
                        visible: !preview.masked && buttons.count > 0
                        spacing: look.s8
                        Repeater {
                            id: buttons
                            model: preview.note ? (preview.note.remoteActions || []).filter(function (a) { return a.displayName && a.name !== "default" && a.name !== "app" && a.type !== "input" }) : []
                            MouseArea {
                                z: 2
                                width: word.width + 2 * look.s16; height: look.s48
                                onClicked: {                // like the tap on the banner: a locked phone asks for its code first
                                    var n = preview.note, name = modelData.name
                                    preview.open = false
                                    Lipstick.compositor.lock.unlock(function () { if (n) n.actionInvoked(name, "") })
                                }
                                Rectangle { anchors { fill: parent; topMargin: look.s8; bottomMargin: look.s8 } radius: height / 2; color: look.c.accent }
                                Label { id: word; anchors.centerIn: parent; text: modelData.displayName; color: look.c.onAccent }
                            }
                        }
                    }
                }
            }
            MouseArea {
                id: touch
                property real x0
                property real y0
                property bool moved
                anchors.fill: parent
                z: -1
                preventStealing: true
                onPressed: { var p = mapToItem(area, mouse.x, mouse.y); x0 = p.x; y0 = p.y; moved = false }
                onPositionChanged: {
                    var p = mapToItem(area, mouse.x, mouse.y)
                    if (moved || Math.abs(p.x - x0) > look.s12) { moved = true; card.x = p.x - x0 }
                    if (!moved && y0 - p.y > look.s12) { moved = true; preview.open = false }
                }
                onReleased: {
                    if (Math.abs(card.x) > card.width * .3) preview.open = false
                    else if (moved) home.start()
                    else Lipstick.compositor.lock.unlock(function () { if (preview.note) preview.note.actionInvoked("default"); preview.open = false })
                }
                onCanceled: home.start()
            }
            NumberAnimation { id: home; target: card; property: "x"; to: 0; duration: look.quick }
        }
    }
}
