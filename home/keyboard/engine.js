.pragma library
// The keyboard's arithmetic: where the keys of a layout are, which one a finger means, what the text before the cursor says.
// Nothing of Qt in here: test.js runs it in node. Sizes are in units, 387 of them are the screen's short side.

var ROW = 53, ROW_WIDE = 46, SIDE = 54, SLIM = 35
var BOTTOM = { page: [50, 80], small: [46, 64], mark: [38, 60], enter: [65, 110] }      // upright, sideways
var DIGITS = "1234567890".split("")
var PAGES = {
    signs: [DIGITS, ["-", "/", ":", ";", "(", ")", "$", "&", "@", "\""]],
    more: [["[", "]", "{", "}", "#", "%", "^", "*", "+", "="], ["_", "\\", "|", "~", "<", ">", "€", "£", "¥", "•"]]
}
var LAST = [".", ",", "?", "!", "'"]
// what a held sign offers, itself among them
var HELD = { "-": "-–—", "/": "/÷", "<": "<«‹", ">": ">»›", "&": "&§", "@": "©@®™", "\"": "«»„“”\"", "•": "·•°", ".": ".…", "?": "¿?", "!": "¡!", "'": "‘’'`´",
             "%": "%‰", "+": "+±", "=": "=≠≈", "*": "*×", "#": "#№" }
var PADS = {
    number: ["1", "2", "3", "back", "4", "5", "6", "-", "7", "8", "9", "+", ".", "0", ",", "enter"],
    phone: ["1", "2", "3", "back", "4", "5", "6", "+", "7", "8", "9", "#", "*", "0", ",", "enter"]
}
// content types, as Maliit numbers them
var NUMBER = 1, PHONE = 2, EMAIL = 3, URL = 4

function upperRows(layout) {
    return layout.upper === false ? layout.rows : layout.upper || layout.rows.map(function (r) { return r.map(function (k) { return k.toUpperCase() }) })
}
// A held letter offers these, itself in the middle
function held(layout, text, shifted) {
    var list = shifted && layout.moreUpper ? layout.moreUpper[text] : layout.more[shifted ? text.toLowerCase() : text]
    if (list && shifted && !layout.moreUpper) list = list.map(function (m) { return m.toUpperCase() })
    if (!list) {
        var signs = HELD[text]
        if (!signs) return []
        list = signs.split("")
    }
    list = list.filter(function (m, i) { return list.indexOf(m) === i })
    if (list.indexOf(text) === -1) list.splice(list.length >> 1, 0, text)     // the key's own letter in the middle
    return list
}
function currencies(layout) {
    return [layout.money, "€", "$", "£", "¥", "¢"].filter(function (m, i, all) { return all.indexOf(m) === i })
}

// Every key of what is to be seen. o: w (units), wide, page (letters, signs, more), type (content), numbers, comma, globe, emoji,
// pad (free at both ends), split (two halves, see split()), half (left, right: only that half, as wide as w).
// A key: kind, x y w h (where it is touched), fx fw (where it is drawn), text, upper, more, moreUpper.
function keys(layout, o) {
    if (o.split) return split(layout, o)
    var from = o.pad || 0, to = o.w - from, W = to - from, h = o.wide ? ROW_WIDE : ROW, b = o.wide && !o.half ? 1 : 0, list = [], y = 0
    var left = o.half !== "right", right = o.half !== "left"       // which ends of the rows are there
    function part(r) { var m = Math.ceil(r.length / 2); return !o.half ? r : left ? r.slice(0, m) : r.slice(m) }      // T | Y, G | H, V | B
    function put(kind, x, w, text, more) {
        more = more && more.length > 1 ? more : []
        var one = { kind: kind, x: x, y: y, w: w, h: h, fx: x, fw: w, text: text || "", upper: text || "", more: more, moreUpper: more }
        list.push(one)
        return one
    }
    // letters in cells of one width, centered; the outer ones are touched up to the ends
    function row(texts, uppers, left, right, cell, more) {
        var x = left + (right - left - texts.length * cell) / 2
        texts.forEach(function (t, i) {
            var one = put("char", i ? x + i * cell : left, 0, t, more ? more(t, false) : held(layout, t, false))
            one.fx = x + i * cell
            one.fw = cell
            one.w = (i === texts.length - 1 ? right : one.fx + cell) - one.x
            if (uppers) {
                one.upper = uppers[i]
                one.moreUpper = held(layout, uppers[i], true)
            }
        })
        y += h
    }
    function sign(t) {
        if (t === layout.money || t === "$" || t === "€") return currencies(layout)
        var at = DIGITS.indexOf(t)
        return at >= 0 && layout.digits ? [t, layout.digits[at]] : held(layout, t, false)
    }
    var pad = o.type === NUMBER ? PADS.number : o.type === PHONE ? PADS.phone : null
    if (pad) {
        pad.forEach(function (t, i) {
            var x = from + i % 4 * W / 4
            if (t === "back" || t === "enter") put(t, x, W / 4)
            else put("char", x, W / 4, t, t === "." ? [".", ","] : [])
            if (i % 4 === 3) y += h
        })
        return { keys: list, height: y }
    }
    var letters = o.page === "letters", all = letters ? layout.rows : PAGES[o.page], rows = all.map(part), uppers = (letters ? upperRows(layout) : all).map(part)
    var cell = W / Math.max(o.half ? 5 : 10, Math.max.apply(null, rows.map(function (r) { return r.length })))
    var digits = part(DIGITS)
    if (o.numbers) row(digits, null, from, to, W / digits.length, sign)
    if (!letters) {
        var money = o.page === "signs" ? layout.money : layout.money === "€" ? "$" : "€", second = rows[1].map(function (t) { return t === "$" || t === "€" ? money : t })
        row(o.numbers ? part(PAGES.more[0]) : rows[0], null, from, to, cell, sign)
        row(second, null, from, to, cell, sign)
        if (left) put("page", from, SIDE, o.page === "signs" ? "#+=" : "123").to = o.page === "signs" ? "more" : "signs"
        var signs = part(LAST)
        row(signs, null, from + (left ? SIDE : 0), to - (right ? SIDE : 0), (W - (left + right) * SIDE) / signs.length, sign)
        y -= h
        if (right) put("back", to - SIDE, SIDE)
        y += h
    } else {
        for (var i = 0; i < rows.length - 1; ++i) row(rows[i], uppers[i], from, to, cell)
        var last = rows[rows.length - 1], free = W - last.length * cell, shift = layout.upper !== false && left, ends = shift + right
        var side = ends > 1 ? free / 2 : ends ? Math.min(free, 58) : 0
        if (ends && side < SLIM) {      // a full row: its letters are narrower
            side = SLIM
            cell = (W - ends * side) / last.length
        }
        if (shift) put("shift", from, side)
        row(last, uppers[rows.length - 1], from + (shift ? side : 0), to - (right ? side : 0), cell)
        y -= h
        if (right) put("back", to - side, side)
        y += h
    }
    var x = from
    function next(kind, w, text, more) {
        var one = put(kind, x, w, text, more)
        x += w
        return one
    }
    if (left) {
        next("page", BOTTOM.page[b], letters ? "123" : "ABC").to = letters ? "signs" : "letters"
        if (o.globe) next("globe", BOTTOM.small[b])
        if (o.emoji) next("emoji", BOTTOM.small[b])
    }
    // the comma, or what the field wants: before the space bar, in the right half after it
    var mark = !right ? "" : o.type === URL ? "/" : o.type === EMAIL ? "@" : o.comma ? layout.comma[0] : ""
    function marked() { next("char", BOTTOM.mark[b], mark, mark === layout.comma[0] ? [mark].concat(layout.comma.length > 1 ? layout.comma.slice(1) : [";", ":", "!", "?"]) : []) }
    if (mark && left) marked()
    next("space", to - x - (right ? (mark && !left ? BOTTOM.mark[b] : 0) + BOTTOM.mark[b] + BOTTOM.enter[b] : 0))
    if (mark && !left) marked()
    if (right) {
        next("char", BOTTOM.mark[b], layout.dot[0], layout.dot)
        next("enter", BOTTOM.enter[b])
    }
    return { keys: list, height: y + h }
}

// A phone on its side: two halves in the lower corners, each as wide as half of the upright keyboard, its keys as large.
// o.split: [where the left half's keys begin, where the right one's end, counted from the right]. The keys of both are in one list,
// at their places across the whole width; halves: where each begins, half: how wide each is.
function split(layout, o) {
    var n = Math.max(10, Math.max.apply(null, layout.rows.map(function (r) { return r.length }))), w = 387 / n * Math.ceil(n / 2)
    function one(half, at) {
        var p = {}
        for (var k in o) p[k] = o[k]
        p.split = null
        p.pad = 0
        p.w = w
        p.half = half
        var b = keys(layout, p)
        b.keys.forEach(function (k) { k.x += at; k.fx += at })
        return b
    }
    var at = [o.split[0], o.w - o.split[1] - w], a = one("left", at[0]), b = one("right", at[1])
    return { keys: a.keys.concat(b.keys), height: a.height, halves: at, half: w }
}

// The key at this place, -1: none
function at(list, x, y) {
    for (var n = 0; n < list.length; n++) {
        var k = list[n]
        if (x >= k.x && x < k.x + k.w && y >= k.y && y < k.y + k.h) return n
    }
    return -1
}
// For the words: which letters lie beside each other, [letter, column, row]
function places(list) {
    var out = []
    list.forEach(function (k) { if (k.kind === "char" && k.text.length === 1) out.push([k.text, (k.fx + k.fw / 2) / k.fw, k.y / k.h]) })
    return out
}

// Fingers: a letter is typed when its finger goes up, or before that when the next finger comes down. So fast hands lose and swap nothing.
var count = 0
function waiting(fingers) {
    var list = []
    for (var id in fingers) if (fingers[id].kind === "char" && !fingers[id].done) list.push(fingers[id])
    list.forEach(function (f) { f.done = true })
    return list.sort(function (a, b) { return a.n - b.n })
}
function down(fingers, id, one) {
    one.n = ++count
    one.done = false
    fingers[id] = one
    return one
}
function up(fingers, id) {
    var one = fingers[id]
    delete fingers[id]
    return one
}

// What is no part of a word: spaces, digits, signs, and the halves of an emoji
var APART = /[\s\d!-&(-\/:-@\[-`{-~¡-©«-´¶-¹»-¿×÷՚-՟։֊־׀׃׆،؛؟٠-٭۔۰-۹।-९๐-๙໐-໙។-៚០-៩ -‘‚-⁞₠-⃏℀-⯿　-〿\ud800-\udfff︐-﹯＀-／：-＠]/
var ENDS = ".!?…։؟۔।॥。។！？"

// The word that is being typed: what stands at the end of the text
function word(before) {
    for (var i = before.length; i > 0 && !APART.test(before[i - 1]); --i);
    return before.slice(i).replace(/^['’]+/, "")
}
// The words before it in the same part of the sentence, three at most
function said(before) {
    var text = before.slice(0, before.length - word(before).length), list = []
    while (list.length < 3) {
        text = text.replace(/[  ]+$/, "")
        var w = word(text)
        if (!w) break
        list.unshift(w)
        text = text.slice(0, text.length - w.length)
    }
    return list
}
// Does a sentence begin here? stop: the layout's own full stop
function capital(before, stop) {
    var text = before.replace(/[  ]+$/, ""), last = text.slice(-1)
    if (!text || last === "\n") return true
    return text.length < before.length && (ENDS.indexOf(last) >= 0 || last === stop) && !/\.\S*\.$/.test(text)       // not after "e.g."
}
// Where the text ends without its last word, and the spaces behind that
function wordLeft(text) { return text.replace(/(?:\s+|\S+[^\S\n]*)$/, "").length }
function isSign(text) { return text.length === 1 && ",.!?:;".indexOf(text) >= 0 }

// The layouts that are switched on: the codes we have, as the settings name them ("xx.qml", "xx_yy"); never none
function enabled(value, all, locale) {
    var have = Object.keys(all), list = [], raw = typeof value === "string" ? [value] : value || []
    for (var i = 0; i < raw.length; ++i) {              // a list from the settings is no Array
        var code = plain(raw[i]), found = have.filter(function (c) { return c.toLowerCase() === code })[0]
        if (found && list.indexOf(found) < 0) list.push(found)
    }
    if (!list.length) {
        var own = plain(locale || ""), short = own.split("-")[0]
        list.push(have.filter(function (c) { return c.toLowerCase() === own })[0] || have.filter(function (c) { return c === short })[0] || have[0])
    }
    return list
}
function plain(code) { return String(code).replace(/\.qml$/, "").replace(/_/g, "-").toLowerCase() }
