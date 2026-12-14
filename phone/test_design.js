// node test_design.js    the rules of DESIGN.md that can be checked without the phone: contrast in every theme, no loose distances
const fs = require("fs"), vm = require("vm"), path = require("path")
const T = vm.createContext({}); vm.runInContext(fs.readFileSync(__dirname + "/home/themes.js", "utf8").replace(".pragma library", ""), T)
const rgb = h => { h = h.slice(1); const a = h.length === 8 ? parseInt(h.slice(0, 2), 16) / 255 : 1; h = h.slice(-6); return [0, 2, 4].map(i => parseInt(h.slice(i, i + 2), 16)).concat(a) }
const over = (a, b) => [0, 1, 2].map(i => a[i] * a[3] + b[i] * (1 - a[3])).concat(1)
const light = c => { const [r, g, b] = c.slice(0, 3).map(v => (v /= 255) <= .03928 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4); return .2126 * r + .7152 * g + .0722 * b }
const ratio = (a, b) => { const x = light(over(a, b)), y = light(b); return (Math.max(x, y) + .05) / (Math.min(x, y) + .05) }
let bad = []
for (const t of T.list) {
    // what lies behind: the theme's page; Glass stands on Jolla's ambience, which is dark here: the middle of our blurred wallpaper
    const page = rgb(t.page || "#2a3350"), on = k => over(rgb(t[k]), page)
    const pairs = [["on", page], ["sub", page], ["accent", page], ["bad", t.page ? page : on("menu")]]
    for (const s of ["panel", "sheet", "shade"]) pairs.push(["on", on(s)], ["sub", on(s)])
    for (const s of ["chip", "press"]) pairs.push(["on", on(s)], ["sub", on(s)])
    pairs.push(["onMenu", on("menu")], ["bad", on("menu")], ["onAccent", on("accent")])
    const card = over(rgb(t.chip), rgb(t.shade)), off = over(rgb(t.off), card)
    pairs.push(["on", off])
    // the weather's own colors, see Look.qml; a dark theme takes them from its palette
    const look = fs.readFileSync(__dirname + "/home/Look.qml", "utf8"), side = n => look.match(new RegExp(` ${n}: c\\.light \\? (.*)`))[1].split(" : ")[t.light ? 0 : 1].match(/"#[0-9a-f]{6}"/g).map(s => s.slice(1, -1))
    for (const c of t.light ? ["rain", "warmth"].flatMap(side) : [t.ink[5], t.ink[2], t.bad]) if (t.page) pairs.push([c, rgb("#" + t.sheet.slice(-6))])
    for (const i of [0, 2, 3, 5]) if (!t.ink[i]) bad.push(`${t.name}: no ink ${i}`)
    for (const c of t.ink.filter(Boolean)) if (ratio(rgb(c), card) < 1.9) bad.push(`${t.name}: ${c} is hard to see on a card, ${ratio(rgb(c), card).toFixed(2)}`)
    for (const [c, i] of [["#0000ff", 5], ["#e60003", 0], ["#88cc00", 3], ["#bb00cc", 6], ["#9ECE6A", 3]]) if (T.near(t, c) !== t.ink[i]) bad.push(`${t.name}: ${c} became ${T.near(t, c)}`)
    if (T.near(t, "#777777") !== t.sub) bad.push(`${t.name}: grey is not grey`)
    pairs.push([side("warnInk")[0], rgb(side("warnBack")[0])])
    if (ratio(off, card) < 1.25) bad.push(`${t.name}: a button that is off looks like its card, ${ratio(off, card).toFixed(2)}`)
    for (const [ink, ground] of pairs) { const r = ratio(rgb(t[ink] || ink), ground); if (r < 4.5) bad.push(`${t.name}: ${ink} on ${ground.slice(0, 3).map(Math.round)} is ${r.toFixed(2)}`) }
}
// Colours, sizes, distances, radii, text sizes and durations have names in Look.qml (and Skin.qml). Numbers are left to fingers: how far is a swipe.
// Dress.qml holds the first values of Jolla's own colour settings.
const walk = d => fs.readdirSync(d, { withFileTypes: true }).flatMap(e => e.isDirectory() ? walk(path.join(d, e.name)) : [path.join(d, e.name)])
const rules = [[/"#[0-9a-fA-F]{3,8}"|"(white|black|red|blue|green|gray|grey)"|Qt\.rgba\([\d.]/, "colour"], [/duration: \d/, "duration"], [/[\d.]+ \* (\w+\.)?u\b/, "size"],
               [/\b(\w*[mM]argins?|\w*[sS]pacing|\w*[pP]adding|radius|pixelSize): ([3-9]|\d\d)/, "distance"]]
for (const f of ["home", "settings", "silica"].flatMap(d => walk(path.join(__dirname, d))).filter(f => f.endsWith(".qml") && !/(Look|Skin|Dress)\.qml$/.test(f)))
    fs.readFileSync(f, "utf8").split("\n").forEach((l, i) => { for (const [r, what] of rules) if (r.test(l.replace(/\/\/.*/, "")) && !(what === "size" && /mouse|lift|speed|Math\.(abs|max)|contentY|\bx < /.test(l))) bad.push(`${path.relative(__dirname, f)}:${i + 1} ${what} written out: ${l.trim().slice(0, 90)}`) })
console.log(bad.length ? bad.join("\n") : "ok, contrast and names"); process.exitCode = bad.length ? 1 : 0
