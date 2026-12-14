import QtQuick 2.6
import "emoji.js" as Emoji
import "emojis.js" as Data

// All emoji in groups, the recently used ones first; a held one shows its skin colors. The pictures are drawn in advance from an open
// color font (see data.py): this Qt draws no color fonts.
MouseArea {
    id: panel
    readonly property real u: kb.u
    readonly property real cell: 46 * u
    property int group                      // 0: recently used
    property var list: []
    property var tones: []                  // of the held emoji, itself the first one
    property int tone

    function open(n) {
        if (!n && !kb.recent.length) n = 1
        group = n
        list = n ? Data.groups[n - 1].list.split(" ") : kb.recent
        grid.contentY = 0
    }
    Component.onCompleted: open(0)

    Item {
        id: head
        width: parent.width
        height: 35 * u
        Text {
            anchors { left: parent.left; leftMargin: 17 * u; verticalCenter: parent.verticalCenter }
            font { family: kb.family; pixelSize: 12.4 * u }
            color: kb.sub
            text: panel.group ? Data.groups[panel.group - 1].name : "Recently Used"
        }
        MouseArea {
            id: search
            anchors.right: parent.right
            width: 52 * u
            height: parent.height
            onClicked: { kb.emoji = false; kb.page = "letters"; kb.seeking = true }
            Icon { anchors.centerIn: parent; width: 20 * u; name: "search"; color: search.pressed ? kb.c.accent : kb.c.on }
        }
    }
    GridView {
        id: grid
        readonly property int across: Math.floor(width / panel.cell)
        x: (8 + kb.notch) * u
        y: head.height
        width: panel.width - 2 * x
        height: Math.floor((foot.y - y) / panel.cell) * panel.cell          // whole rows, also when the keyboard lies on its side
        clip: true
        cellWidth: width / across
        cellHeight: panel.cell
        cacheBuffer: 3 * cellHeight
        boundsBehavior: Flickable.StopAtBounds
        snapMode: GridView.SnapToRow        // no half row under the title
        model: panel.list
        delegate: Item {
            width: grid.cellWidth
            height: grid.cellHeight
            Image { anchors.centerIn: parent; width: 26 * u; height: width; asynchronous: true; source: "emoji/" + Emoji.file(modelData) + ".png" }
        }
        MouseArea {
            id: finger
            property bool done              // the hold typed something: no tap after it
            readonly property int at: pressed && !panel.tones.length ? grid.indexAt(mouseX, mouseY) : -1
            parent: grid.contentItem
            width: grid.width
            height: Math.max(grid.contentHeight, grid.height)
            preventStealing: panel.tones.length > 0
            onPressed: { done = false; hold.restart() }
            onPositionChanged: if (panel.tones.length) panel.tone = Math.max(0, Math.min(panel.tones.length - 1, Math.floor((mouse.x - colors.x - 3 * u) / panel.cell)))
            onReleased: {
                hold.stop()
                if (!panel.tones.length) return
                kb.put(panel.tones[panel.tone])
                panel.tones = []
                done = true
            }
            onCanceled: {
                hold.stop()
                panel.tones = []
            }
            onClicked: {
                var n = grid.indexAt(mouse.x, mouse.y)
                if (n >= 0 && !done) { kb.tick(); kb.put(panel.list[n]) }
            }
            Timer {
                id: hold
                interval: kb.holdTime
                onTriggered: {
                    var n = grid.indexAt(finger.mouseX, finger.mouseY), list = n < 0 ? [] : Emoji.tones(panel.list[n])
                    if (!list.length) return
                    panel.tone = 0
                    panel.tones = list
                    colors.x = Math.max(0, Math.min((n % grid.across + .5) * grid.cellWidth - colors.width / 2, grid.width - colors.width))
                    colors.y = Math.max(grid.contentY, Math.floor(n / grid.across) * grid.cellHeight - colors.height)
                    kb.tick()
                }
            }
        }
        Rectangle {
            id: colors
            parent: grid.contentItem
            z: 2
            visible: panel.tones.length > 0
            width: panel.tones.length * panel.cell + 6 * u
            height: panel.cell + 6 * u
            radius: 11 * u
            color: kb.card
            border { width: kb.thin; color: kb.shade }
            Rectangle { x: 3 * u + panel.tone * panel.cell; y: 3 * u; width: panel.cell; height: width; radius: 8 * u; color: kb.c.accent }
            Repeater {
                model: panel.tones
                Item {
                    x: 3 * u + index * panel.cell
                    y: 3 * u
                    width: panel.cell
                    height: width
                    Image { anchors.centerIn: parent; width: 26 * u; height: width; source: "emoji/" + Emoji.file(modelData) + ".png" }
                }
            }
        }
        Rectangle {
            parent: grid.contentItem
            z: -1
            visible: finger.at >= 0
            x: finger.at % grid.across * grid.cellWidth
            y: Math.floor(finger.at / grid.across) * grid.cellHeight
            width: grid.cellWidth
            height: grid.cellHeight
            radius: 11 * u
            color: kb.face
        }
    }
    Row {
        id: foot
        x: 4 * u + kb.notch * u
        anchors { bottom: parent.bottom; bottomMargin: kb.wide ? 0 : 24 * u }
        height: 50 * u
        MouseArea {
            id: back
            width: 52 * u
            height: parent.height
            onClicked: kb.emoji = false
            Text { anchors.centerIn: parent; font { family: kb.family; pixelSize: 16 * u } color: back.pressed ? kb.c.accent : kb.c.on; text: "ABC" }
        }
        Repeater {
            model: Data.groups.length + 1
            MouseArea {
                width: (panel.width - 2 * foot.x - 104 * u) / (Data.groups.length + 1)
                height: foot.height
                onPressed: panel.open(index)
                Rectangle { visible: index === panel.group; anchors.centerIn: parent; width: 30 * u; height: 30 * u; radius: 15 * u; color: kb.face }
                Icon { anchors.centerIn: parent; width: 20 * u; name: index ? Data.groups[index - 1].icon : "clock"; color: index === panel.group ? kb.c.on : kb.sub }
            }
        }
        MouseArea {
            id: erase
            width: 52 * u
            height: parent.height
            onPressed: { kb.tick(); kb.erase(); again.interval = 400; again.start() }
            onReleased: again.stop()
            onCanceled: again.stop()
            Timer { id: again; repeat: true; onTriggered: { interval = 70; kb.erase() } }
            Icon { anchors.centerIn: parent; width: 22 * u; name: "backspace"; color: erase.pressed ? kb.c.accent : kb.c.on }
        }
    }
}
