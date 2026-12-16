import QtQuick 2.6
import org.nemomobile.lipstick 0.1
import Nemo.Configuration 1.0

// The window of an app. Swiping up from the bottom edge shrinks it under the finger: home, or its card when the finger pauses.
Item {
    id: frame

    property Item window
    property int windowId
    property string path                            // its desktop file, "" when nobody knows
    property bool overLock
    readonly property var app: windows.apps[path] || null
    readonly property bool shown: windows.front === windowId
    readonly property bool covers: presence === 1 && !lift      // nothing of what is below can be seen
    property real presence: 0
    property real lift                              // how far it is swiped up

    // Programs that can't turn themselves are turned here, and only those that say so get the strip beside the camera hole
    readonly property bool turnedByUs: !!window && (window.isXdg || window.isAlien)
    readonly property int wanted: turnedByUs ? Lipstick.compositor.angleOf(Lipstick.compositor.screenOrientation) : 0
    property int turn                               // what its picture is drawn for: the old one stays until the program has drawn the new one
    readonly property bool whole: !!app && app.readValue("X-Sharan-Full-Screen") === "true"
    readonly property size room: wanted % 180 ? Qt.size(height - hole(wanted), width - keyboard) : Qt.size(width, height - hole(wanted) - keyboard)
    function hole(turn) { return whole || turn === 180 ? 0 : look.cutout }
    // A program with the whole screen keeps clear of the camera hole itself: it is told how far it is turned, so that it knows
    // which edge the hole is on
    ConfigurationValue { id: told; key: "/sharan/turn" }
    readonly property int tell: shown && whole && turnedByUs ? turn : -1
    onTellChanged: if (tell >= 0) told.value = tell
    onWantedChanged: { late.restart(); follow() }
    function follow() { if (!window || turn % 180 === wanted % 180 || window.width > window.height === (wanted % 180 === 90)) turn = wanted }
    Connections { target: frame.window; onWidthChanged: frame.follow(); onHeightChanged: frame.follow() }
    Timer { id: late; interval: 600; onTriggered: frame.turn = frame.wanted }           // one that can't have another shape
    readonly property real keyboard: shown ? Lipstick.compositor.keyboard : 0

    readonly property real liftScale: Math.max(.3, 1 - .75 * lift / Math.max(1, height))
    readonly property real liftMiddle: height * (1 - liftScale / 2) - .45 * lift
    property bool paused

    width: parent ? parent.width : 0
    height: parent ? parent.height : 0
    z: shown ? 1 : 0
    visible: presence > 0
    opacity: presence
    transform: [
        Scale { origin.x: frame.width / 2; origin.y: frame.height; xScale: frame.liftScale; yScale: xScale },
        Translate { y: -frame.lift * .45 }
    ]
    Behavior on presence { id: fade; NumberAnimation { duration: look.quick } }

    onShownChanged: { leaving.stop(); if (shown) lift = 0; presence = shown ? 1 : 0 }
    onPresenceChanged: if (!presence) lift = 0
    onRoomChanged: fit()
    onTurnedByUsChanged: fit()
    // a window whose program has ended may still be here for a moment, held by its card's picture: it has nothing to make larger
    function fit() { if (turnedByUs && window.surface && room.width > 0 && room.height > 0) window.resize(room) }
    Component.onCompleted: { window.parent = holder; turn = wanted; fit(); presence = shown ? 1 : 0 }

    // A window nobody sees is told so, and may rest
    readonly property bool awake: visible && Lipstick.compositor.visible && (overLock || !Lipstick.compositor.locked)
    onAwakeChanged: if (window && window.surface) window.surface.visibility = awake ? 5 : 3         // full screen, minimized

    Timer { id: rest; interval: 140; onTriggered: frame.paused = frame.lift > frame.height * .1 }
    property real seenLift
    onLiftChanged: if (Math.abs(lift - seenLift) > look.s8) { seenLift = lift; paused = false; rest.restart() }
    function release(way, speed, canceled) {
        rest.stop()
        if (canceled || way < look.s48 && speed < .5 * look.u) { leaving.to = 0; leaving.restart() }
        else if (paused && !overLock) { Lipstick.compositor.home.showCards(liftScale, liftMiddle); windows.front = 0 }
        else { leaving.to = height * .9; leaving.restart(); windows.front = 0 }
        paused = false
    }
    NumberAnimation { id: leaving; target: frame; property: "lift"; duration: look.quick; easing.type: Easing.OutCubic }

    Rectangle { anchors.fill: parent; color: look.c.page || look.dark }
    Item {
        id: holder
        width: frame.turn % 180 ? frame.height : frame.width
        height: frame.turn % 180 ? frame.width : frame.height
        anchors.centerIn: parent
        rotation: frame.turn
        Binding { target: frame.window; when: frame.turnedByUs; property: "x"; value: frame.turn === 90 ? frame.hole(90) : 0 }
        Binding { target: frame.window; when: frame.turnedByUs; property: "y"; value: frame.turn ? 0 : frame.hole(0) }
    }
}
