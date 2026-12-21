// node test_signs.js    every icon the status bar, the volume, the list of Settings and the notifications can ask for has a drawing, or is left to the theme on purpose
const fs = require("fs"), vm = require("vm"), path = require("path"), assert = require("assert")
const S = vm.createContext({}); vm.runInContext(fs.readFileSync(__dirname + "/home/signs.js", "utf8").replace(".pragma library", ""), S)
const drawn = fs.readdirSync(__dirname + "/home/icons").filter(f => /^icon-(status|system|m)-/.test(f)).map(f => f.slice(5, -4)).sort()
assert.deepStrictEqual([...S.have].sort(), drawn, "signs.js and home/icons differ")
const SIZE = { m: 96, s: 48, l: 144, splus: 72 }          // they are shown at their own size in some places
for (const f of fs.readdirSync(__dirname + "/home/icons")) {
    const size = SIZE[(f.match(/^icon-(m|s|l|splus)-/) || [])[1]], png = fs.readFileSync(__dirname + "/home/icons/" + f)
    if (size) assert.deepStrictEqual([png.readUInt32BE(16), png.readUInt32BE(20)], [size, size], f)
}
const THEME = /^status-charge-extension$/
const stock = __dirname + "/../stock-5.2.0.23/", bar = stock + "lipstick-jolla-home-qt5/statusarea/"
const files = fs.readdirSync(bar).map(f => bar + f).concat(stock + "qml/Sailfish/Lipstick/BatteryStatusIndicator.qml", stock + "lipstick-jolla-home-qt5/volumecontrol/VolumeControl.qml")
const asked = new Set()
for (const f of files) {
    const text = fs.readFileSync(f, "utf8")
    for (const [, name] of text.matchAll(/icon-((?:status|system)-[\w-]*)/g)) if (!name.endsWith("-")) asked.add(name); else if (name !== "status-") for (let i = 0; i < 5; i++) asked.add(name + i)
    if (/icon-status-" \+/.test(text)) for (const [, name] of text.matchAll(/"((?:battery|charge|powersave|no-|invalid|cellular-|strength-)[\w-]*)"/g)) if (!name.endsWith("-")) asked.add("status-" + name); else for (let i = 0; i < 6; i++) asked.add("status-" + name + i)
}
const entries = stock + "jolla-settings/entries/"
for (const f of fs.readdirSync(entries).filter(f => /json$/.test(f))) for (const [, name] of fs.readFileSync(entries + f, "utf8").matchAll(/icon-(m-[\w-]+)/g)) asked.add(name)
const F = vm.createContext({}); vm.runInContext(fs.readFileSync(__dirname + "/home/senders.js", "utf8").replace(".pragma library", ""), F)
for (const k in F.SIGNS) { asked.add("m-" + F.SIGNS[k][0]); assert(S.file("m-" + F.SIGNS[k][0]), "no drawing for " + k) }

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
assert(asked.size > 90, "found only " + asked.size)
const missing = [...asked].filter(n => !S.file("image://theme/icon-" + n) && !THEME.test(n))
assert.deepStrictEqual(missing, [], "neither drawn nor left to the theme")
// the icon sets: names of apps, and every sign and page has its drawing in all sets (art.py made them)
const I = vm.createContext({}); vm.runInContext(fs.readFileSync(__dirname + "/home/icons.js", "utf8").replace(".pragma library", ""), I)
const kept = "/home/x/launcherIcon/apkd_launcher_"
for (const [icon, name] of [["icon-launcher-phone", "phone"], ["sharan-browser", "browser"], ["/usr/share/icons/hicolor/86x86/apps/sharan-browser.png#serial=2", "browser"], [kept + "com_whatsapp-a.png#serial=1", "known-whatsapp"], ["icon-launcher-sat", ""], ["", ""], ["/usr/share/x-y.png", ""], [kept + "com_whatsapp-com_whatsapp_Main.png", "known-whatsapp"],
    [kept + "com_ubercab_eats-a.png", "known-food"], [kept + "com_ubercab-a.png", "known-taxi"], [kept + "com_xbrowser-a.png", ""], [kept + "org_example_mybank-a.png", "known-bank"], [kept + "com_discordia-a.png", ""],
    [kept + "com_google_android_gms-a.png", ""], [kept + "com_google_android_apps_authenticator2-a.png", "known-authenticator"]]) assert.strictEqual(I.app(icon), name, icon)
assert.strictEqual(I.sign("image://theme/icon-m-file-pdf?#fff"), "files-file-pdf"); assert.strictEqual(I.sign("icon-m-file-folder-light"), "files-file-folder"); assert.strictEqual(I.sign("image://theme/icon-m-add"), "")
for (const set of ["night", "color", "water"]) for (const n of I.all()) assert(fs.existsSync(`${__dirname}/build/art/${set}/${n}.png`), `no ${n} in ${set}`)
for (const n of I.CLASSIC) assert(fs.existsSync(`${__dirname}/build/art/classic/${n}.png`), n)
const pages = [...fs.readFileSync(__dirname + "/settings/MainPage.qml", "utf8").match(/colours: \(\{([\s\S]*?)\}\)/)[1].matchAll(/(\w+): look/g)].map(m => m[1])
for (const p of pages) assert(I.page(p), "no drawing for the page " + p)
console.log("ok,", [...asked].filter(n => S.file("image://theme/icon-" + n)).length, "drawn,", [...asked].filter(n => THEME.test(n)).length, "left to the theme")
