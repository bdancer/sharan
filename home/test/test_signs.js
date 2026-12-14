// node test_signs.js    every sign that the home screen can ask for has a drawing, and every app of the icon sets
const fs = require("fs"), vm = require("vm"), assert = require("assert")
const S = vm.createContext({}); vm.runInContext(fs.readFileSync(__dirname + "/../qml/signs.js", "utf8").replace(".pragma library", ""), S)
const drawn = fs.readdirSync(__dirname + "/../qml/icons").filter(f => /^icon-(status|system|m)-/.test(f)).map(f => f.slice(5, -4)).sort()
assert.deepStrictEqual([...S.have].map(n => S.file(n).slice(11, -4)).sort(), drawn, "signs.js and home/icons differ")
assert.strictEqual(S.file("image://theme/icon-m-jolla"), "icons/icon-m-this-phone.png")
const SIZE = { m: 96, s: 48, l: 144, splus: 72 }          // they are shown at their own size in some places
for (const f of fs.readdirSync(__dirname + "/../qml/icons")) {
    const size = SIZE[(f.match(/^icon-(m|s|l|splus)-/) || [])[1]], png = fs.readFileSync(__dirname + "/../qml/icons/" + f)
    if (size) assert.deepStrictEqual([png.readUInt32BE(16), png.readUInt32BE(20)], [size, size], f)
}
// every sign that our own files ask for by its name
const qml = __dirname + "/../qml/", asked = new Set()
for (const f of fs.readdirSync(qml, { recursive: true }).filter(f => /\.(qml|js)$/.test(f)))
    for (const [, name] of fs.readFileSync(qml + f, "utf8").matchAll(/"((?:status|system-(?:volume|ringtone))[\w-]*[a-z0-9])"/g)) asked.add(name)
for (let i = 0; i < 5; i++) asked.add("status-wlan-" + i)
const F = vm.createContext({}); vm.runInContext(fs.readFileSync(qml + "senders.js", "utf8").replace(".pragma library", ""), F)
for (const k in F.SIGNS) asked.add("m-" + F.SIGNS[k][0])

// the network: state, strength, is there a card, how many cards, slot
for (const [args, sign] of [
    [["registered", 55, true, 1, 0], "cellular-3"], [["registered", 55, true, 1, 1], "cellular-3"],     // one card, in either slot: no number
    [["registered", 100, true, 2, 0], "cellular-sim1-5"], [["registered", 1, true, 2, 1], "cellular-sim2-1"],
    [["registered", 0, true, 1, 0], "cellular-0"], [["registered", 140, true, 1, 0], "cellular-5"],
    [["roaming", 40, true, 1, 0], "cellular-roaming-2"], [["roaming", 40, true, 2, 1], "cellular-roaming-2"],
    [["searching", 0, true, 1, 0], "no-cellular"], [["denied", 80, true, 2, 1], "no-cellular"], [["", 0, true, 1, 0], "no-cellular"],
    [["", 0, false, 1, 1], ""], [["", 0, false, 0, 0], "no-sim"], [["", 0, false, 0, 1], ""],       // an empty slot beside a card says nothing
]) {
    assert.strictEqual(S.cell(...args), sign && "status-" + sign, args.join())
    assert(!sign || S.file("status-" + sign), "no drawing: " + sign)
}
assert(asked.size > 20, "found only " + asked.size)
assert.deepStrictEqual([...asked].filter(n => !S.file("image://theme/icon-" + n)), [], "not drawn")
// the icon sets: names of apps, and every sign and page has its drawing in all sets (art.py made them)
const I = vm.createContext({}); vm.runInContext(fs.readFileSync(__dirname + "/../qml/icons.js", "utf8").replace(".pragma library", ""), I)
const kept = "/home/x/launcherIcon/apkd_launcher_"
for (const [icon, name] of [["icon-launcher-phone", "phone"], ["sharan-browser", "browser"], ["/usr/share/icons/hicolor/86x86/apps/sharan-browser.png#serial=2", "browser"], [kept + "com_whatsapp-a.png#serial=1", "known-whatsapp"], ["icon-launcher-sat", ""], ["", ""], ["/usr/share/x-y.png", ""], [kept + "com_whatsapp-com_whatsapp_Main.png", "known-whatsapp"],
    [kept + "com_ubercab_eats-a.png", "known-food"], [kept + "com_ubercab-a.png", "known-taxi"], [kept + "com_xbrowser-a.png", ""], [kept + "org_example_mybank-a.png", "known-bank"], [kept + "com_discordia-a.png", ""],
    [kept + "com_google_android_gms-a.png", ""], [kept + "com_google_android_apps_authenticator2-a.png", "known-authenticator"]]) assert.strictEqual(I.app(icon), name, icon)
assert.strictEqual(I.sign("image://theme/icon-m-file-pdf?#fff"), "files-file-pdf"); assert.strictEqual(I.sign("icon-m-file-folder-light"), "files-file-folder"); assert.strictEqual(I.sign("image://theme/icon-m-add"), "")
for (const set of ["night", "color", "water"]) for (const n of I.all()) assert(fs.existsSync(`${__dirname}/../qml/art/${set}/${n}.png`), `no ${n} in ${set}`)
for (const n of I.CLASSIC) assert(fs.existsSync(`${__dirname}/../qml/art/classic/${n}.png`), n)
console.log("ok,", asked.size, "signs")
