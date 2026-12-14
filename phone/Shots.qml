import QtQuick 2.6
import Sailfish.Silica 1.0

// Test copy only, in a program with Jolla's own parts: runs the steps of original.py and takes the pictures.
Item {
    id: shots
    property Item window
    readonly property var pageStack: window.pageStack
    property var steps: []
    property int at
    readonly property string here: "file:///home/defaultuser/phone-home/original/"

    function all(name) {
        var out = [], walk = function (i) { if (!i.visible) return; if (i[name] !== undefined) out.push(i); for (var n = 0; n < (i.children || []).length; n++) walk(i.children[n]) }
        walk(window)
        return out
    }
    property var after
    function later(f) { after = f }
    function next() {
        if (at === steps.length) { console.log("SHOTS DONE"); return }
        try { eval(steps[at][1]) } catch (e) { console.log("SHOT ERROR", steps[at][0], e) }
        settle.start()
    }
    function take() {
        var name = steps[at++][0]
        if (name === "-") return next()
        for (var top = window; top.parent && top.parent.parent;) top = top.parent
        top.grabToImage(function (r) { console.log("SHOT", name, r.saveToFile("/home/defaultuser/phone-home/original/shots/" + name + ".png")); next() }, Qt.size(top.width, top.height))
    }
    Timer { id: settle; interval: 1200; onTriggered: { if (shots.after) { var f = shots.after; shots.after = null; f(); return settle.start() } shots.take() } }
    Timer {
        interval: 4000; running: true
        onTriggered: {
            var r = new XMLHttpRequest
            r.open("GET", shots.here + "steps.json")
            r.onreadystatechange = function () { if (r.readyState === XMLHttpRequest.DONE) { shots.steps = JSON.parse(r.responseText); shots.next() } }
            r.send()
        }
    }
}
