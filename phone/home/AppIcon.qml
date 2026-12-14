import QtQuick 2.6

// One app or folder on the home screen, in the dock or in an open folder.
MouseArea {
    id: icon

    property string key
    readonly property var folder: home.layout.folders[key]
    readonly property var app: home.apps[key]
    property bool fixed                     // inside an open folder: no rearranging
    property real pressX
    property real pressY
    property bool held
    property bool swept                     // the finger went on: no tap any more, wherever it is lifted
    readonly property bool dragging: home.dragKey === key && !fixed

    width: look.cell
    height: look.cellHeight
    preventStealing: held || (home.editing && !fixed)
    opacity: dragging ? 0 : 1
    scale: home.target === key ? 1.12 : 1
    Behavior on scale { NumberAnimation { duration: look.quick } }
    Behavior on x { enabled: home.editing; NumberAnimation { duration: look.calm; easing.type: Easing.OutCubic } }
    Behavior on y { enabled: home.editing; NumberAnimation { duration: look.calm; easing.type: Easing.OutCubic } }

    onPressed: {
        pressX = mouse.x; pressY = mouse.y; held = swept = false
        if (!home.editing) { hold.restart(); home.camera.finger(app) }
    }
    onPositionChanged: {
        var far = Math.abs(mouse.x - pressX) + Math.abs(mouse.y - pressY) > 10 * u
        if (far) { swept = true; hold.stop(); home.camera.cancel() }
        if (fixed) return
        var p = mapToItem(home, mouse.x, mouse.y)
        if (dragging) home.drag(p.x, p.y)
        else if (far && (held || home.editing)) { home.closeMenu(); home.editing = true; home.startDrag(key, p.x, p.y) }
    }
    onReleased: {
        hold.stop()
        if (!containsMouse) home.camera.cancel()
        if (dragging) home.drop()
        // a swipe up that began a little too high, on the dock
        else if (parent === dockItems && !held && !home.editing && pressY - mouse.y > Math.max(40 * u, Math.abs(mouse.x - pressX))) home.goHome()
    }
    onCanceled: { hold.stop(); home.camera.cancel(); if (dragging) home.drop() }
    onClicked: {
        if (held || swept) return
        if (folder) home.openFolder = key
        else if (!home.editing && app) home.launch(app, tile)
    }

    Timer {
        id: hold
        interval: 460
        onTriggered: { icon.held = true; home.camera.cancel(); home.showMenu(icon.key, icon) }
    }

    Item {
        id: body
        anchors.fill: parent

        SequentialAnimation on rotation {
            running: home.editing && !icon.fixed && home.visible
            loops: Animation.Infinite
            onRunningChanged: if (!running) body.rotation = 0
            NumberAnimation { to: 1.1; duration: look.quick }
            NumberAnimation { to: -1.1; duration: look.quick }
        }

        Item {
            id: tile
            x: look.cellGap
            width: look.tile; height: width
            scale: icon.pressed && !icon.dragging ? .93 : 1
            Behavior on scale { NumberAnimation { duration: look.quick } }

            Tile { visible: !icon.folder; app: icon.app || null; size: parent.width }

            Rectangle {
                visible: !!icon.folder
                anchors.fill: parent
                radius: look.curve(look.tile)
                color: look.c.panel
                Grid {
                    id: grid
                    readonly property real side: look.s48        // 9 on each side, and about 8 to the round corners
                    x: (parent.width - side) / 2; y: x
                    columns: icon.folder && icon.folder.apps.length > 4 ? 3 : 2; spacing: look.s4
                    Repeater {
                        model: icon.folder ? icon.folder.apps.slice(0, 9) : []
                        Tile { app: home.apps[modelData] || null; size: (grid.side - (grid.columns - 1) * look.s4) / grid.columns }
                    }
                }
            }

            Rectangle {
                anchors.fill: parent
                radius: look.curve(look.tile)
                color: look.veil
                visible: !!icon.app && icon.app.isUpdating
                Label {
                    anchors.centerIn: parent
                    text: icon.app && icon.app.updatingProgress >= 0 && icon.app.updatingProgress <= 100 ? icon.app.updatingProgress + "%" : "…"
                }
            }
        }

        Label {
            anchors { top: tile.bottom; topMargin: look.s4; horizontalCenter: parent.horizontalCenter }
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            elide: Text.ElideRight
            font.pixelSize: look.tiny
            style: icon.fixed ? Text.Normal : Text.Raised; styleColor: look.shadow
            text: icon.folder ? icon.folder.name : icon.app ? icon.app.title : ""
            color: icon.fixed ? look.c.on : look.light
            visible: icon.parent !== dockItems
        }

        MouseArea {                         // take it off the home screen
            visible: home.editing && !icon.folder && !icon.fixed
            x: tile.x + look.s4 - width / 2; y: look.s4 - height / 2        // its middle is on the corner of the picture
            width: look.s48; height: width
            onClicked: home.takeOff(icon.key)
            Rectangle {
                anchors.centerIn: parent
                width: look.badge; height: width; radius: width / 2
                color: look.paper
                Rectangle { anchors.centerIn: parent; width: look.s12; height: look.line; color: look.dark }
            }
        }
    }
}
