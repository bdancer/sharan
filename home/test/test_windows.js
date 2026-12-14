// node test_windows.js    which app a window belongs to, by the command lines of its process and of those that started it
const fs = require("fs"), assert = require("assert"), vm = require("vm")
const W = vm.createContext({}); vm.runInContext(fs.readFileSync(__dirname + "/../qml/windows.js", "utf8").replace(".pragma library", ""), W)
const apps = [
    { path: "/a/notes.desktop", exec: "/usr/bin/invoker --type=silica-qt5 -s /usr/bin/test-notes" },
    { path: "/a/atlas.desktop", exec: "/usr/bin/sailjail -p atlas.desktop /usr/bin/atlas --map %U" },
    { path: "/a/plain.desktop", exec: "plain" },
]
for (const [chain, path] of [
    [[["/usr/bin/test-notes"]], "/a/notes.desktop"],
    [[["/usr/bin/atlas", "--map"], ["/usr/bin/firejail", "--", "/usr/bin/atlas"]], "/a/atlas.desktop"],
    [[["plain"]], "/a/plain.desktop"],
    [[["/usr/bin/something-else"]], ""],
    [[], ""],
]) assert.strictEqual(W.appOf(chain, apps) || "", path, JSON.stringify(chain))
console.log("ok")
