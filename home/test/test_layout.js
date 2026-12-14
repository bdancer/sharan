// node test_layout.js
const fs = require("fs"), assert = require("assert"), vm = require("vm")
const L = vm.createContext({}); vm.runInContext(fs.readFileSync(__dirname + "/../qml/layout.js", "utf8").replace(".pragma library", ""), L)
const eq = (a, b) => assert.strictEqual(JSON.stringify(a), JSON.stringify(b))
const all = s => [].concat(...s.pages, s.dock, ...Object.values(s.folders).map(f => f.apps)).filter(i => !s.folders[i]).sort()
const D = n => `/usr/share/applications/${n}.desktop`
const ids = ["jolla-camera", "a", "b", "voicecall-ui", "c"].map(D)
let s = L.fit(null, ids)
eq(s.dock, [D("voicecall-ui"), D("jolla-camera")]); eq(s.pages, [[D("a"), D("b"), D("c")]])
L.stack(s, D("a"), D("c"), "Folder"); L.tidy(s)
eq(s.pages, [[D("b"), "f1"]]); eq(s.folders.f1.apps, [D("c"), D("a")]); eq(all(s), ids.slice().sort())
L.stack(s, D("b"), "f1"); eq(s.pages, [["f1"]]); assert(L.has(s, D("b")))
L.pluck(s, D("b")); L.tidy(s); assert(!L.has(s, D("b")))                     // taken off home
s = L.fit(JSON.parse(JSON.stringify(s)), ids.concat(D("new")))                // survives a restart, b stays off, new app appears
eq(s.pages, [["f1", D("new")]])
s = L.fit(s, [D("voicecall-ui"), D("new")]); eq(s.folders, {}); eq(all(s), [D("new"), D("voicecall-ui")])  // uninstalled
const many = Array.from({ length: 50 }, (_, i) => D("x" + i)); s = L.fit(null, many)
eq(s.pages.map(p => p.length), [24, 24, 2]); eq(all(s), many.slice().sort())
L.moveToPage(s, many[49], 0, 0); L.tidy(s); eq(s.pages.map(p => p.length), [24, 24, 2]); eq(all(s), many.slice().sort())
for (let i = 0; i < 6; i++) L.moveToDock(s, many[i], 0); assert.strictEqual(s.dock.length, 4); eq(all(s), many.slice().sort())
L.moveToDock(s, s.dock[3], 0); assert.strictEqual(s.dock.length, 4)
eq(L.fit(null, []).pages, [[]]); eq(L.fit({}, ["q"]).pages, [["q"]])
// away for a moment (an update): everything stands where it was, also a folder that was empty meanwhile
s = L.fit(null, ids); L.stack(s, D("a"), D("c"), "Folder"); L.tidy(s); L.fit(s, ids.concat(D("d"))); L.pluck(s, D("d"))
const before = JSON.stringify([s.pages, s.dock, s.folders]), later = JSON.parse(JSON.stringify(L.fit(JSON.parse(JSON.stringify(s)), [D("b")])))
eq(all(later), [D("b")]); const again = L.fit(JSON.parse(JSON.stringify(later)), ids.concat(D("d")))
assert.strictEqual(JSON.stringify([again.pages, again.dock, again.folders]), before); eq(again.gone, {})
assert(!L.has(again, D("d")))                                                // was taken off home, stays off
eq(L.fit(JSON.parse(JSON.stringify(later)), [D("b")], "", true).gone, {})     // still away at the next start: forgotten
console.log("ok")
// the first dock, in its order and with the default browser; later it is the user's
const named = ["jolla-camera", "other", "sailfish-browser", "jolla-messages", "x", "voicecall-ui"].map(D)
s = L.fit(null, named, D("other")); eq(s.dock, ["voicecall-ui", "jolla-messages", "other", "jolla-camera"].map(D)); eq(all(s), named.slice().sort())
L.moveToDock(s, D("voicecall-ui"), 3); eq(L.fit(JSON.parse(JSON.stringify(s)), named, D("sailfish-browser")).dock, s.dock)
// what a new folder is called
const kinds = (n, c) => L.kinds(D(n), c), call = (folders, a, b) => L.folderName({ folders }, a, b), F = (...names) => Object.fromEntries(names.map((n, i) => ["f" + i, { name: n }]))
eq(call({}, kinds("jolla-gallery"), kinds("jolla-camera")), "Photos & Video")
eq(call({}, kinds("jolla-settings"), kinds("jolla-clock")), "Tools")                                       // both share it
eq(call({}, kinds("jolla-camera"), kinds("a", "Qt;Game;BoardGame;")), "Games")                             // nothing shared: the one dropped on
eq(call({}, kinds("jolla-camera"), kinds("a", "Qt;")), "Photos & Video")                                   // which has none: the other
eq(call(F("Photos & Video"), kinds("jolla-gallery"), kinds("jolla-camera")), "Folder")                     // taken, and no other name
eq(call(F("Games"), kinds("a", "Audio;"), kinds("b", "Game;")), "Music")                                   // taken: the other app's
eq(call(F("Folder"), kinds("a"), kinds("b")), "Folder 2"); eq(call(F("Folder", "Folder 2"), kinds("a"), kinds("b")), "Folder 3")
eq(kinds("maps", "Maps;Utility;"), ["Travel", "Tools"])
// icons near the thumb: 9 apps take 3 rows, so 3 rows stay empty above them
eq([0, 4, 5, 9, 24, 99].map(n => L.emptyRows(n, true)), [5, 5, 4, 3, 0, 0]); eq(L.emptyRows(9, false), 0)
eq([0, 2, 9].map(n => L.topRow(n, false)), [0, 2, 4]); eq([0, 20, 21, 24].map(n => L.topRow(n, true)), [0, 0, 4, 4])
eq(L.slotAt(1, 3, 9, true), 1); eq(L.slotAt(1, 5, 9, true), 9); eq(L.slotAt(3, 0, 9, true), 3); eq(L.slotAt(-2, 9, 9, false), 20)
// a newer app takes the place of the one it stands in for, once
s = L.fit(null, ["voicecall-ui", "jolla-messages", "sailfish-browser", "jolla-camera", "b"].map(D), D("sailfish-browser"))
const newer = Object.assign({}, { [D("cam")]: D("jolla-camera"), [D("web")]: D("sailfish-browser") }), now = s.known.concat(D("cam"), D("web"))
s = L.fit(JSON.parse(JSON.stringify(s)), now, "", true, newer); eq(s.dock, ["voicecall-ui", "jolla-messages", "web", "cam"].map(D)); eq(s.pages, [[D("b")]])
L.putBack(s, D("jolla-camera"), { page: 0, n: 0 }); s = L.fit(JSON.parse(JSON.stringify(s)), now, "", true, newer); eq(s.pages, [["jolla-camera", "b"].map(D)])
// an app whose file got another name keeps its place: in the dock, in a folder, and when the layout has seen it go already
s = L.fit(null, ["voicecall-ui", "old-web", "a", "b", "c"].map(D), D("old-web")); L.stack(s, D("a"), D("b"), "Folder"); L.tidy(s)
const byName = { [D("web")]: D("old-web"), [D("a2")]: D("a"), [D("z2")]: D("z") }, after = ["voicecall-ui", "web", "a2", "b", "c"].map(D)
let r = L.fit(L.rename(JSON.parse(JSON.stringify(s)), byName), after, "", true)
eq(r.dock, ["voicecall-ui", "web"].map(D)); eq(r.folders.f1.apps, ["b", "a2"].map(D)); eq(r.pages, [["f1", D("c")]]); eq(all(r), after.slice().sort())
r = L.fit(JSON.parse(JSON.stringify(s)), after)                               // as a home screen did that knew nothing of names: at the end
eq(r.dock, [D("voicecall-ui")]); eq(r.pages[0].slice(-2), ["web", "a2"].map(D))
r = L.fit(L.rename(JSON.parse(JSON.stringify(r)), byName), after, "", true); eq(r.dock, ["voicecall-ui", "web"].map(D)); eq(r.gone, {}); eq(all(r), after.slice().sort())
eq(L.rename(null, byName), null); eq(L.fit(L.rename(JSON.parse(JSON.stringify(r)), byName), after, "", true).dock, r.dock)   // and nothing more the next time
console.log("ok, thumb rows")
