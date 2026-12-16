// node test.js [folder with the word lists as data.py index makes them]
// The keyboard's arithmetic without a phone: every layout's keys, fingers, the text before the cursor, words, emoji, and what belongs to the data.
// The words are made up; whatever is said about layouts and lists is asked of all of them.
const fs = require("fs"), assert = require("assert"), vm = require("vm"), path = require("path")
const here = __dirname, lists = process.argv[2]
let checks = 0
const ok = (what, why) => { ++checks; assert(what, why) }
const eq = (a, b, why) => { ++checks; assert.strictEqual(JSON.stringify(a), JSON.stringify(b), why) }
const load = (name, more) => {
    const context = vm.createContext(Object.assign({ console }, more))
    vm.runInContext(fs.readFileSync(path.join(here, name), "utf8").replace(/^\.(pragma|import).*$/gm, ""), context)
    return context
}
const E = load("engine.js"), L = load("layouts.js").all, D = load("emojis.js"), M = load("emoji.js", { Data: D })
const codes = Object.keys(L)

/* ---------- every layout: the keys lie beside each other, inside the screen, and each is found where it is drawn ---------- */
ok(codes.length > 50)
eq(fs.readFileSync(here + "/layouts.txt", "utf8"), codes.map(c => c + "\t" + L[c].name + "\n").join(""), "layouts.txt names what layouts.js has")
for (const code of codes) {
    const l = L[code]
    ok(l.name && l.rows.length >= 3 && l.comma[0] && l.dot[0] && l.money, code)
    ok(!l.words || fs.existsSync(`${here}/words/${l.words}.txt`), code + " names a list that is there")
    ok(!l.find || fs.existsSync(`${here}/emoji/names-${l.find}.txt`), code + " names emoji names that are there")
    for (const wide of [false, true]) for (const page of ["letters", "signs", "more"]) for (const type of [0, 1, 2, 3, 4]) for (const all of [false, true]) {
        const w = wide ? 852 : 387, pad = wide ? 25 : 0, why = [code, wide, page, type, all].join(" ")
        const b = E.keys(l, { w, wide, page, type, numbers: all, comma: all, globe: all, emoji: all, pad })
        const rows = {}
        b.keys.forEach(k => (rows[k.y] = rows[k.y] || []).push(k))
        eq(Object.keys(rows).length * (wide ? 46 : 53), b.height, why)
        for (const y in rows) {
            const row = rows[y].sort((a, b) => a.x - b.x)
            row.forEach((k, i) => {
                ok(k.w >= 25 && k.fw >= 25 && k.x >= pad - 1e-6 && k.x + k.w <= w - pad + 1e-6 && k.fx >= k.x - 1e-6 && k.fx + k.fw <= k.x + k.w + 1e-6, why + " " + k.text + " " + k.w)
                ok(!i || k.x >= row[i - 1].x + row[i - 1].w - 1e-6, why + " overlaps at " + k.text)
                eq(b.keys[E.at(b.keys, k.fx + k.fw / 2, k.y + k.h / 2)], k, why)
                ok(k.kind !== "char" || k.text && k.upper && k.more.indexOf("") < 0, why)
                ok(k.more.length !== 1 && k.more.every((m, n) => k.more.indexOf(m) === n), why + " held " + k.text)
            })
        }
        const kinds = b.keys.map(k => k.kind)
        ok(kinds.filter(k => k === "enter").length === 1 && kinds.filter(k => k === "back").length === 1, why)
        if (type === 1 || type === 2) { eq(b.keys.length, 16, why); continue }
        eq(kinds.filter(k => k === "space").length + kinds.filter(k => k === "page").length, page === "letters" ? 2 : 3, why)
        eq(kinds.indexOf("globe") >= 0, all, why)
        eq(kinds.indexOf("shift") >= 0, page === "letters" && l.upper !== false, why)
        const texts = b.keys.filter(k => k.kind === "char").map(k => k.text)
        if (page === "letters") l.rows.forEach(r => r.forEach(t => ok(texts.indexOf(t) >= 0, why + " lacks " + t)))
        if (type === 4) ok(texts.indexOf("/") >= 0, why)
        if (type === 3) ok(texts.indexOf("@") >= 0, why)
        if (all && page !== "more") "1234567890".split("").forEach(d => ok(texts.indexOf(d) >= 0, why))
        if (page !== "letters") ok(texts.indexOf(page === "signs" ? l.money : l.money === "€" ? "$" : "€") >= 0, why + " has no money")
    }
    const letters = E.keys(l, { w: 387, page: "letters" }).keys.filter(k => k.kind === "char")
    ok(l.upper === false ? letters.every(k => k.upper === k.text) : letters.some(k => k.upper !== k.text), code + " capitals")
    ok(E.places(letters).every(p => p.length === 3 && p[1] >= 0 && p[2] >= 0), code)
}
// on its side, split: two halves in the lower corners, the cutout's one beside it, every row parted in its middle
for (const code of codes) {
    const l = L[code]
    for (const page of ["letters", "signs", "more"]) for (const type of [0, 3, 4]) for (const all of [false, true]) for (const ends of [[33, 8], [8, 33]]) {
        const why = ["split", code, page, type, all, ends].join(" ")
        const b = E.keys(l, { w: 852, wide: true, page, type, numbers: all, comma: all, globe: all, emoji: all, split: ends })
        const [at, w] = [b.halves, b.half], halves = [b.keys.filter(k => k.x < at[1]), b.keys.filter(k => k.x >= at[1])]
        ok(w >= 193 && w < 215 && at[0] === ends[0] && Math.abs(at[1] + w - (852 - ends[1])) < 1e-6 && at[0] + w + 300 < at[1], why)
        halves.forEach((keys, n) => {
            const rows = {}
            keys.forEach(k => (rows[k.y] = rows[k.y] || []).push(k))
            eq(Object.keys(rows).length * 46, b.height, why + " rows of half " + n)
            for (const y in rows) rows[y].sort((a, b) => a.x - b.x).forEach((k, i, row) => {
                ok(k.w >= 25 && k.x >= at[n] - 1e-6 && k.x + k.w <= at[n] + w + 1e-6 && k.fx >= k.x - 1e-6 && k.fx + k.fw <= k.x + k.w + 1e-6, why + " " + k.text + " " + k.w)
                ok(!i || k.x >= row[i - 1].x + row[i - 1].w - 1e-6, why + " overlaps at " + k.text)
                eq(b.keys[E.at(b.keys, k.fx + k.fw / 2, k.y + k.h / 2)], k, why)
            })
        })
        eq(E.at(b.keys, (at[0] + w + at[1]) / 2, b.height - 1), -1, why + ": nothing between the halves")
        const kinds = halves.map(h => h.map(k => k.kind)), count = (n, kind) => kinds[n].filter(k => k === kind).length
        ok(count(1, "enter") === 1 && count(1, "back") === 1 && count(0, "enter") + count(0, "back") === 0, why)
        ok(count(0, "space") === 1 && count(1, "space") === 1 && count(0, "page") === (page === "letters" ? 1 : 2) && count(1, "page") === 0, why)
        eq(count(0, "globe"), all ? 1 : 0, why)
        eq(count(0, "shift"), page === "letters" && l.upper !== false ? 1 : 0, why)
        const texts = halves.map(h => h.filter(k => k.kind === "char").map(k => k.text))
        if (page === "letters") l.rows.forEach(r => r.forEach((t, i) => ok(texts[i < Math.ceil(r.length / 2) ? 0 : 1].indexOf(t) >= 0, why + " " + t + " in its half")))
        if (type === 4) ok(texts[1].indexOf("/") >= 0, why)
        if (all && page !== "more") "1234567890".split("").forEach((d, i) => ok(texts[i < 5 ? 0 : 1].indexOf(d) >= 0, why + " " + d))
    }
}
{
    const half = (b, n) => b.keys.filter(k => (k.x < b.halves[1]) === !n)
    const rows = (code, page) => {
        const b = E.keys(L[code], { w: 852, wide: true, page: page || "letters", comma: true, globe: true, emoji: true, split: [33, 8] })
        return [0, 1].map(n => [0, 1, 2, 3].map(r => half(b, n).filter(k => k.y === r * 46).map(k => k.kind === "char" ? k.text : k.kind).join(" ")))
    }
    eq(rows("en"), [["q w e r t", "a s d f g", "shift z x c v", "page globe emoji space"], ["y u i o p", "h j k l", "b n m back", "space , . enter"]])
    eq(rows("ru")[0][0], "й ц у к е н"); eq(rows("ru")[1][2], "т ь б ю back"); eq(rows("ar")[0][2], "ذ ء ؤ ر ى", "no shift")
    eq(rows("en", "signs"), [["1 2 3 4 5", "- / : ; (", "page . , ?", "page globe emoji space"], ["6 7 8 9 0", ") $ & @ \"", "! ' back", "space , . enter"]])
    eq(E.keys(L.en, { w: 852, wide: true, page: "letters", split: [33, 8] }).half, 193.5, "five keys of the upright keyboard")
}

// the layouts that are switched on
const first = codes[0], second = codes[1]
eq(E.enabled([first + ".qml", "no_such.qml", second.toUpperCase().replace("-", "_") + ".qml", first], L, ""), [first, second])
eq(E.enabled([], L, second.replace("-", "_") + "_XX"), [second.split("-")[0]])
eq(E.enabled(undefined, L, "nothing"), [first])
eq(E.enabled(second, L, ""), [second])

/* ---------- fingers ---------- */
{
    const typed = [], fingers = {}
    const down = (id, text) => { E.waiting(fingers).forEach(f => typed.push(f.text)); E.down(fingers, id, { kind: "char", text }) }
    const up = id => { const f = E.up(fingers, id); if (f && !f.done) typed.push(f.text) }
    down(1, "a"); down(2, "b"); up(1); down(1, "c"); up(1); up(2)          // b is still held while a goes up and c comes and goes
    eq(typed.join(""), "abc")
    down(5, "x"); down(6, "y"); down(7, "z"); up(7); up(5); up(6)
    eq(typed.join(""), "abcxyz")
    eq(Object.keys(fingers), [])
    E.down(fingers, 1, { kind: "shift" }); down(2, "q"); up(2); eq(E.up(fingers, 1).kind, "shift")
    eq(typed.join(""), "abcxyzq")
    eq(E.up(fingers, 9), undefined)
}

/* ---------- the text before the cursor ---------- */
eq(E.word("Blafe tum"), "tum"); eq(E.word("blafe "), ""); eq(E.word("zorn's"), "zorn's"); eq(E.word("(zorn"), "zorn"); eq(E.word("a1b"), "b")
eq(E.word("zorń"), "zorń"); eq(E.word("x 😀zo"), "zo"); eq(E.word(""), ""); eq(E.word("'zo"), "zo")
eq(E.said("Blafe tumbo quiff zo"), ["Blafe", "tumbo", "quiff"]); eq(E.said("Blafe, tumbo "), ["tumbo"]); eq(E.said("zo"), []); eq(E.said("Blafe. "), [])
ok(E.capital("", ".")); ok(E.capital("Blafe. ", ".")); ok(E.capital("Blafe?  ", ".")); ok(E.capital("zorn\n", ".")); ok(E.capital("zorn։ ", "։"))
ok(!E.capital("Blafe.", ".")); ok(!E.capital("Blafe ", ".")); ok(!E.capital("Blafe, ", ".")); ok(!E.capital("q.v. ", ".")); ok(E.capital("zorn。 ", "."))
eq(E.wordLeft("blafe tumbo quiff"), 12); eq(E.wordLeft("blafe tumbo "), 6); eq(E.wordLeft("blafe"), 0); eq(E.wordLeft("a\nb"), 2)
ok(E.isSign(",") && !E.isSign("a") && !E.isSign(".."))

/* ---------- words: a made-up list, in the form data.py index gives ---------- */
const fold = JSON.parse(fs.readFileSync(here + "/words/fold.json", "utf8"))
const folded = (w, keep) => w.toLowerCase().split("").map(c => keep.indexOf(c) < 0 && fold.fold[c] !== undefined ? fold.fold[c] : c).join("")
const often = (w, f) => w + String.fromCharCode(0xE000 + f)
function made(words, next, keep) {
    const list = words.map(([w, f]) => [folded(w, keep), w.toLowerCase(), w, f]).sort((a, b) => a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : a[1] < b[1] ? -1 : a[1] > b[1] ? 1 : a[2] < b[2] ? -1 : 1)
    return JSON.stringify({ keep, all: list.map(l => "\n" + often(l[2], l[3])).join(""), first: "\n", next: Object.keys(next).map(a => "\n" + a + "\t" + next[a].map(n => often(n[0], n[1])).join("\t")).join("") })
}
function worker(files) {
    const out = []
    const context = load("words.js", {
        WorkerScript: { sendMessage: m => out.push(m) },
        XMLHttpRequest: function () { this.open = (_, name) => { this.name = name }; this.send = () => { this.responseText = files(this.name) } }
    })
    return m => { out.length = 0; context.WorkerScript.onMessage(m); return out[0] }
}
const file = name => name === "words/fold.json" ? JSON.stringify(fold) : fs.readFileSync(name.startsWith("emoji/") ? path.join(here, name) : path.join(lists, path.basename(name)), "utf8")
{
    const words = [["zorn", 200], ["zornik", 180], ["blafe", 190], ["tumbo", 185], ["quiff", 170], ["plumé", 160], ["Q", 200], ["Zanzi", 150], ["mo", 200], ["zorb", 60], ["éte", 150], ["ete", 100]]
    const keys = [["q", 0, 0], ["w", 1, 0], ["e", 2, 0], ["r", 3, 0], ["t", 4, 0], ["z", 0, 2], ["x", 1, 2], ["b", 4, 2], ["n", 5, 2], ["m", 6, 2], ["o", 8, 0], ["p", 9, 0], ["l", 8, 1], ["a", 0, 1], ["f", 3, 1], ["é", 10, 0]]
    const next = { blafe: [["tumbo", 90], ["quiff", 20]] }
    const ask = worker(name => name === "words/made.json" ? made(words, next, "") : name === "words/kept.json" ? made(words, next, "é") : name === "words/gone.json" ? "" : file(name))
    ask({ load: ["made"], own: [["grufty", 3], ["snarp", 1]], keys })
    const texts = (word, before) => ask({ word, before: before || [], question: 1 }).words.map(w => w.text)
    eq(texts("zor"), ["zor", "zorn", "zornik"]); eq(texts("Zor"), ["Zor", "Zorn", "Zornik"]); eq(texts("ZOR")[1], "ZORN")
    eq(texts("blaf")[1], "blafe"); eq(texts("plume")[1], "plumé"); eq(texts("plum")[1], "plumé"); eq(texts("zanzi")[1], "Zanzi")
    eq(texts("zprn")[1], "zorn", "a key beside"); eq(texts("bafe")[1], "blafe", "a letter is missing"); eq(texts("tummbo")[1], "tumbo", "one too many")
    eq(texts("qiuff")[1], "quiff", "swapped"); eq(texts("motumbo")[1], "mo tumbo", "ran together"); eq(texts("zorn"), ["zorn", "zornik"])
    eq(texts("t", ["blafe"])[1], "tumbo", "what comes after the word before"); eq(texts("xx"), ["xx"]); eq(texts("gruf")[1], "grufty", "a learned word")
    ok(texts("snar").indexOf("snarp") < 0, "typed once is not learned yet"); eq(ask({ word: "grufty", before: [], question: 1 }).words[0], { text: "grufty", own: true })
    const fix = (word, before) => ask({ word, before: before || [], question: 1 }).fix
    eq(fix("zprn"), "zorn"); eq(fix("zorn"), ""); eq(fix("q"), "Q", "a word of one letter that is always a capital"); eq(fix("xqzv"), ""); eq(fix("Zprn", ["blafe"]), "", "a name is left alone")
    eq(fix("grufty"), "", "what was learned is right"); eq(fix("plume"), "plumé"); eq(fix("ete"), "")
    eq(ask({ before: ["blafe"], question: 2 }).words.map(w => w.text), ["tumbo", "quiff"]); eq(ask({ before: [], question: 2 }).words, [])
    eq(ask({ typed: "snarp" }), { keep: "snarp", list: "made" }); eq(ask({ typed: "zorn" }), undefined); eq(ask({ typed: "snarp" }).keep, "snarp")
    eq(texts("snar")[1], "snarp", "three times: learned"); ask({ forget: "snarp" }); ok(texts("snar").indexOf("snarp") < 0)
    // a letter with a key of its own is no accent in that layout
    ask({ load: ["kept"], own: [], keys })
    eq(texts("ete"), ["ete"]); eq(texts("ét")[1], "éte"); eq(texts("plume")[1], "plumé", "one wrong letter now"); eq(fix("plume"), "", "and not a sure one: the keys are far apart"); eq(texts("zor")[1], "zorn")
    ask({ load: [], own: [] }); eq(ask({ word: "zor", before: [], question: 3 }), undefined, "no list, no answer")
    // the lists are a package of their own: without it the keyboard asks and gets no answer, and nothing breaks
    ask({ load: ["gone"], own: [] }); eq(ask({ word: "zor", before: [], question: 4 }), undefined, "a list that is not installed")
    ask({ load: ["made", "gone"], own: [] }); eq(texts("zor"), ["zor", "zorn", "zornik"], "the lists that are there still answer")
}
// every real list: read as the phone reads it, its words are found, beginnings are completed
if (lists) {
    const names = fs.readdirSync(here + "/words").filter(n => n.endsWith(".txt") && !n.endsWith("-next.txt")).map(n => n.slice(0, -4))
    ok(names.length > 30)
    for (const name of names) {
        const ask = worker(file), all = fs.readFileSync(`${here}/words/${name}.txt`, "utf8").split("\n").slice(1).filter(Boolean).map(l => l.split(/ (?=\d+$)/))
        const words = all.sort((a, b) => b[1] - a[1]).slice(0, 40000).map(x => x[0])         // those that data.py packs
        const layout = L[name], spots = E.places(E.keys(layout, { w: 387, page: "letters" }).keys)
        ok(words.length >= 10000 && words.length <= 40000, name)
        ask({ load: [name], own: [], keys: spots })
        for (let i = 0; i < words.length; i += 997) {
            const w = words[i], a = ask({ word: w, before: [], question: 1 })
            eq(a.words[0].text, w, name)
            eq(a.fix, w.length === 1 && w === w.toLowerCase() && a.fix ? a.fix : "", `${name}: ${w} is a word and stays`)
            if (w.length > 3) ok(ask({ word: w.slice(0, -1), before: [], question: 1 }).words.length > 1, `${name}: ${w} has a beginning that is completed`)
        }
        const letters = [].concat(...layout.rows, ...(layout.upper || [])).filter(k => k.length === 1).join("")
        const typable = words.slice(0, 300).filter(w => w.toLowerCase().split("").every(c => letters.indexOf(c) >= 0 || layout.more[c] || Object.keys(layout.more).some(k => layout.more[k].indexOf(c) >= 0) || "'-".indexOf(c) >= 0))
        ok(typable.length > 250, `${name}: its layout types its commonest words (${typable.length} of 300)`)
    }
}

/* ---------- emoji ---------- */
const all = [].concat(...D.groups.map(g => g.list.split(" ")))
ok(D.groups.length === 8 && all.length > 1500 && new Set(all).size === all.length)
D.groups.forEach(g => ok(fs.existsSync(`${here}/icons/${g.icon}.png`), g.icon))
all.forEach(e => ok(fs.existsSync(`${here}/emoji/${M.file(e)}.png`), "no picture of " + e))
const skin = D.skin.split(" ")
ok(skin.length > 100)
skin.forEach(e => { const t = M.tones(e); eq(t.length, 6, e); t.forEach(x => ok(fs.existsSync(`${here}/emoji/${M.file(x)}.png`), "no picture of " + x)) })
eq(M.tones(all[0]), [])
eq(fs.readdirSync(here + "/emoji").filter(n => n.endsWith(".png")).length, all.length + 5 * skin.length, "no picture too many")
for (const e of all.concat(M.tones(skin[0]))) {              // Backspace takes the whole of each, the cursor never stands inside
    const text = "ab" + e
    eq(M.start(text, text.length), 2, e)
    for (let i = 3; i < text.length; ++i) ok(M.inside(text + "c", i), e + " at " + i)
    ok(!M.inside(text + "c", text.length) && !M.inside(text + e, text.length))
}
eq(M.start("ab", 2), 1); eq(M.start("á", 2), 0); eq(M.file("☺️"), "263a")
{
    const ask = worker(file), names = fs.readdirSync(here + "/emoji").filter(n => n.startsWith("names-")).map(n => n.slice(6, -4))
    ok(names.length > 40)
    for (const name of names) {
        const lines = fs.readFileSync(`${here}/emoji/names-${name}.txt`, "utf8").split("\n").filter(l => l && l[0] !== "#")
        ok(lines.length > 1000, name)
        for (let i = 0; i < lines.length; i += 211) {
            const parts = lines[i].split(" ")
            ok(all.indexOf(parts[0]) >= 0, name + " names " + parts[0])
            ok(ask({ find: parts.slice(1, 8).join(" "), files: [name], question: 1 }).emoji.indexOf(parts[0]) >= 0, `${name}: ${parts[1]} finds ${parts[0]}`)
            ok(ask({ find: parts[1].toUpperCase().slice(0, Math.max(2, parts[1].length - 1)), files: [name], question: 1 }).emoji.length > 0, name)
        }
        eq(ask({ find: " ", files: [name], question: 1 }).emoji, [])
    }
}

/* ---------- what goes out with it ---------- */
for (const name of ["LatinIME-Apache-2.0", "CommonVoice-CC0", "Unicode-3.0", "Unicode-CLDR-41", "OFL-NotoColorEmoji", "Tabler-MIT"]) ok(fs.statSync(`${here}/../licenses/${name}.txt`).size > 500, name)
console.log(checks + " checks ok" + (lists ? "" : ", without the real word lists"))
