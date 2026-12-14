import QtQuick 2.6

// Apps as rows on a dark sheet: the All apps page and the search results. An app that stands in for one of the
// phone's own has an arrow, which shows that one below it.
ListView {
    id: list

    property var keys: []
    property string open                    // the app whose original is shown
    readonly property real rowH: look.s32 + 2 * look.s12
    readonly property real fullHeight: (count + (model.indexOf(open) >= 0 ? 1 : 0)) * rowH

    model: keys.filter(function (k) { return !keys.some(function (n) { return home.originals[n] === k }) })
    clip: true
    boundsBehavior: Flickable.DragOverBounds
    delegate: Item {
        id: entry
        readonly property string key: modelData
        readonly property string original: home.originals[key] || ""
        readonly property bool opened: original && list.open === key
        readonly property real above: y - list.contentY

        width: list.width
        height: opened ? 2 * list.rowH : list.rowH
        clip: true
        Behavior on height { NumberAnimation { duration: look.quick; easing.type: Easing.OutCubic } }

        Repeater {
            model: entry.original ? [entry.key, entry.original] : [entry.key]
            MouseArea {
                id: row
                readonly property var app: home.apps[modelData]
                readonly property bool inner: index === 1

                y: index * list.rowH
                visible: !inner || entry.height > list.rowH
                width: list.width
                height: list.rowH
                onPressed: home.camera.finger(app)
                onReleased: if (!containsMouse) home.camera.cancel()
                onCanceled: home.camera.cancel()
                onClicked: home.launch(app, tile)
                onPressAndHold: { home.camera.cancel(); home.showMenu(modelData, row) }

                Press {                     // round only where the row lies in a corner of the sheet
                    first: entry.above + row.y < radius; last: entry.above + row.y + height > list.height - radius
                    radius: look.r16; color: look.c.press; visible: row.pressed
                }
                Tile { id: tile; x: look.gutter + (row.inner ? look.s32 + look.s12 : 0); anchors.verticalCenter: parent.verticalCenter; size: look.s32; app: row.app || null }
                Label {
                    id: name
                    x: tile.x + tile.width + look.s12
                    width: (arrow.visible ? arrow.x : parent.width - look.gutter) - x
                    anchors.verticalCenter: parent.verticalCenter
                    elide: Text.ElideRight
                    color: look.c.on
                    font.pixelSize: look.body
                    text: !row.app ? "" : (home.isOriginal(modelData) ? "Original " : "") + home.nameOf(row.app)
                }
                Rectangle { visible: row.inner; x: name.x; width: parent.width - x; height: 1; color: look.c.line }
                MouseArea {
                    id: arrow
                    readonly property bool more: !entry.opened
                    visible: entry.original !== "" && !row.inner
                    anchors.right: parent.right
                    width: look.s24 + 2 * look.gutter; height: parent.height
                    onClicked: list.open = entry.opened ? "" : entry.key
                    Press { first: entry.above < radius; last: false; radius: look.r16; color: look.c.press; visible: arrow.pressed }
                    Glyph { file: "icons/icon-m-down.png"; anchors.centerIn: parent; width: look.s24; color: look.c.sub; rotation: entry.opened ? 180 : 0; Behavior on rotation { NumberAnimation { duration: look.quick } } }
                }
            }
        }
        Rectangle { visible: index > 0; y: list.verticalLayoutDirection === ListView.BottomToTop ? parent.height - 1 : 0; x: look.gutter + look.s32 + look.s12; width: parent.width - x; height: 1; color: look.c.line }
    }
}
