// node test_camera.js    what home/Camera.qml tells the camera app, and that another camera never hears of it
const fs = require("fs"), vm = require("vm"), assert = require("assert")
const text = fs.readFileSync(__dirname + "/home/Camera.qml", "utf8")
const functions = text.match(/^    function [\s\S]*?^    }$|^    function .*}$/gm).join("\n")
const find = text.match(/readonly property var app: (\{[\s\S]*?\n    \})/)[1]
const item = (filePath, mine) => ({ filePath, readValue: k => mine && k === "X-Maemo-Service" ? "local.Camera" : "" })
const mine = item("/a/camera.desktop", true), other = item("/a/jolla-camera.desktop"), same = item("/a/camera.desktop", true)
function at({ apps = { o: other, m: mine }, open = -1, onLock = null, display = true } = {}) {
    const said = []
    const c = vm.createContext({ apps, warm: false, call: (m, a) => { assert.strictEqual(a.length, 0); said.push(m) },
        Lipstick: { compositor: { visible: display, cameraLayer: { window: { window: onLock }, edgeFilter: { gestureTriggered: () => said.push("layer") } } } },
        Desktop: { instance: { switcher: { windowIndexOf: () => open, activateWindowFor: () => said.push("front") } } } })
    c.app = vm.runInContext(`(function () ${find})()`, c)
    vm.runInContext(functions, c)
    c.said = said
    return c
}
const run = (options, steps, want, result) => { const c = at(options), r = steps(c); assert.strictEqual(c.said.join(), want); if (result !== undefined) assert.strictEqual(r, result) }
run({}, c => { c.finger(mine); return c.open(same) }, "Warm,Show", true)
run({}, c => { c.finger(mine); c.finger(mine); c.cancel(); c.cancel() }, "Warm,Cancel")         // moves come many times
run({}, c => c.cancel(), "")
run({}, c => c.open(mine), "Show", true)                                                         // from the keyboard, no finger before
run({}, c => { c.finger(other); c.finger(undefined); return c.open(other) }, "", false)
run({ apps: { o: other } }, c => { c.finger(c.app); c.finger(other); return c.open(c.app, true) }, "", false)      // ours is not installed
run({ display: false }, c => c.finger(mine), "")
run({ open: 2 }, c => c.open(mine), "front", true)
run({ open: 2 }, c => c.open(mine, true), "front", true)
run({}, c => { c.finger(mine); return c.open(mine, true) }, "Warm,layer", true)                  // the layer says Show itself
run({ onLock: {}, open: 0 }, c => c.open(mine), "layer", true)
console.log("ok, camera")
