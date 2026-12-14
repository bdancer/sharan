import QtQuick 2.6
import org.nemomobile.lipstick 0.1

// Windows of one kind over each other: questions, calls and alarms, the keyboard, what pops up for a moment
Item {
    id: stack

    property string kind
    property var frames: []                 // the last one is in front
    readonly property Item front: frames.length && !lowered ? frames[frames.length - 1] : null
    property bool lowered                   // the call goes on, its window is out of the way

    width: parent ? parent.width : 0
    height: parent ? parent.height : 0

    function has(id) { return frames.some(function (f) { return f.windowId === id }) }
    function add(window) { lowered = false; frames = frames.concat([frame.createObject(stack, { window: window, windowId: window.windowId })]) }
    function drop(id) {
        var gone = frames.filter(function (f) { return f.windowId === id })[0]
        if (!gone) return
        gone.window = null                  // nothing more is asked of a window that goes, see Windows.qml
        frames = frames.filter(function (f) { return f !== gone })
        if (!frames.length) lowered = false
        gone.destroy()
    }
    function lower() { lowered = true }
    function lift() { lowered = false }

    Component {
        id: frame
        Item {
            id: one
            property Item window
            property int windowId
            readonly property bool turnedByUs: false
            readonly property bool asks: stack.kind === "dialog" || stack.kind === "alarm"
            readonly property rect area: where.value && where.value.width ? where.value : Qt.rect(0, 0, width, height)

            width: stack.width; height: stack.height
            visible: !stack.lowered && (!asks || stack.front === one)
            Component.onCompleted: { window.parent = one; if (visible) tell() }         // it may have been told something else when it was here before
            onVisibleChanged: tell()
            function tell() { if (window && !window.isInProcess && window.surface) window.surface.visibility = visible ? 5 : 3 }      // full screen, minimized

            WindowProperty { id: where; windowId: one.asks ? one.windowId : 0; property: "BACKGROUND_RECT" }
            Rectangle { visible: one.asks; anchors.fill: parent; color: look.black; opacity: .5 }
            Sheet { visible: one.asks && !(one.window && one.window.isInProcess); area: one.area }
        }
    }
}
