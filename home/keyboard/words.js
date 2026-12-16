// Runs in a thread of its own (WorkerScript). Completes the begun word, corrects one wrong, missing, extra or swapped letter, missing accents and a
// forgotten space, and says what often comes next. With several lists it asks all and follows the one that is being written.
// What is compared is the key of a word: small letters without accents and apostrophes. A list's data (made by data.py index):
//   keep    the letters with an accent that have a key of their own in the list's layout: they stay what they are
//   all     "\nword" + frequency, sorted by key: one character from U+E000 on says how common the word is, 0 to 255
//   first   "\nbeginning\tword\tword\t": the best completions of beginnings that fit more than 40 words
//   next    "\nword\tnext\tnext": what often comes after it, with how often
// and made here when a list is read, because it would be a third of the file:
//   by      for every length L two strings of keys of exactly L letters, sorted: as they are, and written backwards
var FOLD = null, COMPOSE = {}       // é: e, and e + its separate accent: é. From words/fold.json
var langs = {}, order = []          // the layout's own list is the first
var mine = Object.create(null), spot = {}

function read(name) {
    var r = new XMLHttpRequest()
    r.open("GET", name, false)
    r.send()
    return r.responseText
}
function tables() {
    if (FOLD) return
    var t = JSON.parse(read("words/fold.json"))
    FOLD = t.fold
    COMPOSE = t.compose
}
function load(names, own) {
    var had = langs
    tables()
    langs = {}
    names.forEach(function (l) { if (had[l]) langs[l] = had[l] })
    had = null
    names.forEach(function (l) {
        if (langs[l]) return
        var text = read("words/" + l + ".json")
        if (!text) return                               // without the package sharan-words: no words to offer
        var d = langs[l] = JSON.parse(text), by = {}
        d.all.split("\n").forEach(function (w) {
            var k = fold(w.slice(0, -1).toLowerCase(), d.keep)
            if (k) (by[k.length] = by[k.length] || []).push(k)
        })
        for (var L in by) {
            var keys = by[L].sort().filter(function (k, i, all) { return !i || k !== all[i - 1] })
            by[L] = [keys.join(""), keys.map(turned).sort().join("")]
        }
        d.by = by
        by = d = null
        if (typeof gc === "function") gc()              // megabytes of the file as it was, and of the last list
    })
    order = names.filter(function (l) { return langs[l] })
    mine = Object.create(null)
    own.forEach(function (w) { mine[w[0]] = w[1] })
}

function fold(text, keep) {
    for (var out = "", i = 0; i < text.length; ++i) {
        var c = FOLD[text[i]]
        out += c === undefined || keep && keep.indexOf(text[i]) >= 0 ? text[i] : c
    }
    return out
}
// Accents that came as characters of their own
function composed(text) {
    return text.replace(/[’ʼ]/g, "'").replace(/[^\u0300-\u036f][\u0300-\u036f]+/g, function (s) {
        for (var out = s[0], i = 1; i < s.length; ++i) {
            var one = COMPOSE[out.slice(-1) + s[i]]
            out = one ? out.slice(0, -1) + one : out + s[i]
        }
        return out
    })
}

// Where in all the first word is whose key is not before this one
function seek(d, key) {
    var all = d.all, lo = 0, hi = all.length
    while (lo < hi) {
        var at = all.lastIndexOf("\n", (lo + hi) >> 1)
        if (at < lo) at = lo
        var end = all.indexOf("\n", at + 1)
        if (end < 0) end = all.length
        if (fold(all.substring(at + 1, end - 1).toLowerCase(), d.keep) < key) lo = end
        else hi = at
    }
    return lo
}
// The words that begin with this key, or have exactly this one
function from(d, key, exactly) {
    var all = d.all, list = []
    for (var at = seek(d, key), end; at < all.length; at = end) {
        end = all.indexOf("\n", at + 1)
        if (end < 0) end = all.length
        var text = all.substring(at + 1, end - 1), k = fold(text.toLowerCase(), d.keep)
        if (exactly ? k !== key : k.substring(0, key.length) !== key) break
        if (exactly || k !== key) list.push({ text: text, f: all.charCodeAt(end - 1) - 0xE000 })
    }
    return list
}
function listed(text, line) {       // words with how common each is: of the line that begins with line
    var at = text.indexOf("\n" + line + "\t")
    if (at < 0) return null
    var end = text.indexOf("\n", at + 1)
    return text.substring(at + line.length + 2, end < 0 ? text.length : end).split("\t").map(function (w) { return { text: w.slice(0, -1), f: w.charCodeAt(w.length - 1) - 0xE000 } })
}
function completions(d, key) { return listed(d.first, key) || from(d, key, false) }
function known(d, low) { return from(d, fold(low, d.keep), true).filter(function (w) { return w.text.toLowerCase() === low })[0] }

function near(a, b) {
    var p = spot[a], q = spot[b]
    return p && q && Math.abs(p[0] - q[0]) <= 1.1 && Math.abs(p[1] - q[1]) <= 1
}
// How much less likely w was meant than its frequency says, -1: more than one letter away
function away(typed, w) {
    var n = typed.length, m = w.length, i = 0, j = 0
    while (i < n && i < m && typed[i] === w[i]) ++i
    while (j < n - i && j < m - i && typed[n - 1 - j] === w[m - 1 - j]) ++j
    var a = n - i - j, b = m - i - j
    if (a === 1 && b === 1) return near(typed[i], w[i]) ? 10 : 40
    if (a === 0 && b === 1) return w[i] === w[i - 1] || w[i] === w[i + 1] ? 0 : 20
    if (a === 1 && b === 0) return i === n - 1 ? 90 : 20         // one at the end: the word is not finished yet
    if (a === 2 && b === 2 && typed[i] === w[i + 1] && typed[i + 1] === w[i]) return 10
    return -1
}
function turned(s) { return s.split("").reverse().join("") }
// One mistake leaves the front or the back half of a word as it is: only words that share one of them are looked at
function corrections(d, typed) {
    var n = typed.length, list = [], seen = Object.create(null)
    function take(key, loss) {
        seen[key] = true
        from(d, key, true).forEach(function (w) { list.push({ text: w.text, f: w.f - loss, loss: loss }) })
    }
    for (var i = 0; i < n - 1; ++i) {           // swapped letters may lie in both halves
        var swap = typed.substring(0, i) + typed[i + 1] + typed[i] + typed.substring(i + 2)
        if (swap !== typed && !seen[swap]) take(swap, 10)
    }
    var halves = [typed.substring(0, Math.floor(n / 2)), turned(typed.substring(Math.floor(n / 2)))]
    for (var L = Math.max(2, n - 1); L <= n + 1; ++L)
        for (var back = 0; back < 2; ++back) {
            var words = d.by[L] && d.by[L][back], half = halves[back].substring(0, L)
            if (!words || !half) continue
            var lo = 0, hi = words.length / L
            while (lo < hi) {
                var mid = (lo + hi) >> 1
                if (words.substr(mid * L, half.length) < half) lo = mid + 1
                else hi = mid
            }
            for (var at = lo * L; at < words.length && words.substr(at, half.length) === half; at += L) {
                var w = words.substr(at, L)
                if (back) w = turned(w)
                var loss = seen[w] ? -1 : away(typed, w)
                if (loss >= 0) take(w, loss)
            }
        }
    return list
}
// Two words that ran together
function parted(d, low) {
    var list = []
    for (var i = 1; i < low.length; ++i) {
        var a = known(d, low.substring(0, i)), b = a && a.f >= 140 && known(d, low.substring(i))
        if (!b || b.f < 120) continue
        var often = (listed(d.next, a.text.toLowerCase()) || []).some(function (w) { return w.text === b.text })
        if (often || i > 1 && low.length - i > 2) list.push({ text: a.text + " " + b.text, f: Math.min(a.f, b.f) - (often ? 10 : 50), loss: often ? 10 : 50 })
    }
    return list
}

// Which lists the words before are from: what is taken from the words of each list
function losses(before) {
    var score = order.map(function (l, n) { return before.filter(function (w) { return known(langs[l], w.toLowerCase()) }).length + (n ? 0 : .5) })
    var best = Math.max.apply(null, score)
    return score.map(function (s) { return s === best ? 0 : 25 })
}

function shaped(word, typed) {
    if (typed.length > 1 && typed === typed.toUpperCase() && typed !== typed.toLowerCase()) return word.toUpperCase()
    return typed[0] !== typed[0].toLowerCase() ? word[0].toUpperCase() + word.slice(1) : word
}
function best(list, out, size, typed) {
    list.sort(function (a, b) { return b.f - a.f || (a.text < b.text ? -1 : 1) })
    for (var i = 0; i < list.length && out.length < size; ++i) {
        var text = typed ? shaped(list[i].text, typed) : list[i].text
        if (!out.some(function (o) { return o.text === text })) out.push({ text: text, own: !!list[i].own })
    }
    return out
}
// What often comes after the last of these words: three
function next(before) {
    var list = [], loss = losses(before), last = composed(before[before.length - 1]).toLowerCase()
    order.forEach(function (l, n) {
        (listed(langs[l].next, last) || []).forEach(function (w) { list.push({ text: w.text, f: w.f - loss[n] }) })
    })
    return best(list, [], 3)
}
// The typed word itself, then the two best. fix: the one to put in its place, if that is to be done without a question
function answer(typed, before) {
    var low = composed(typed).toLowerCase(), keys = order.map(function (l) { return fold(low, langs[l].keep) }), list = [], fixes = [], loss = losses(before)
    var last = before.length ? composed(before[before.length - 1]).toLowerCase() : ""
    if (!keys[0]) return { words: [] }
    var owned = mine[typed] >= 3 || mine[low] >= 3, same = order.map(function (l, n) { return from(langs[l], keys[n], true) })
    var right = mine[typed] || mine[low] || same.some(function (l) { return l.some(function (w) { return w.text.toLowerCase() === low }) })
    order.forEach(function (l, n) {
        var d = langs[l], key = keys[n], here = [], after = last && listed(d.next, last) || []
        if (loss[n] && key.length < 3) return                   // two letters fit every list
        function add(w, f) { here.push({ text: w.text, f: f - loss[n], loss: w.loss }) }
        same[n].forEach(function (w) {
            // a word that is written with a capital or with an accent, typed without
            if (w.text.toLowerCase() !== low) {
                w.loss = 0
                add(w, w.f + (right ? 0 : 60))
            } else if (w.text !== low)
                add(w, 300)
        })
        completions(d, key).forEach(function (w) { add(w, w.f) })
        after.forEach(function (w) {
            if (fold(w.text.toLowerCase(), d.keep).substring(0, key.length) === key) add(w, 150 + w.f / 2)
        })
        if (key.length > 2 && !right) {
            corrections(d, key).concat(parted(d, low)).forEach(function (w) {
                add(w, w.f + (after.some(function (a) { return a.text === w.text }) ? 50 : 0))
            })
        }
        fixes = fixes.concat(here.filter(function (w) { return w.loss !== undefined }))
        list = list.concat(here)
    })
    for (var w in mine) {
        var k = fold(w.toLowerCase(), langs[order[0]].keep)
        if (mine[w] >= 3 && w.toLowerCase() !== low && (k.substring(0, keys[0].length) === keys[0] || keys[0].length > 2 && away(keys[0], k) >= 0)) list.push({ text: w, f: 150 + Math.min(50, mine[w]), own: true })
    }
    // a word of one letter that every list writes only with a capital
    var one = same[0][0], capital = typed.length === 1 && typed === low && one && one.text !== low && same.every(function (l) { return l.every(function (w) { return w.text === one.text }) })
    return { words: best(list, [{ text: typed, own: owned }], 3, typed), fix: capital ? one.text : right ? "" : sure(fixes, typed, !before.length) }
}
// A slip that leaves little doubt: one that is easily made, a common word, and no other that comes near. Not for a name in the middle of a sentence.
function sure(list, typed, begins) {
    if (typed !== typed.toLowerCase() && (!begins || typed.slice(1) !== typed.slice(1).toLowerCase())) return ""
    list.sort(function (a, b) { return b.f - a.f })
    var one = list[0], two = list.filter(function (w) { return w.text !== one.text })[0]
    return one && one.loss < 25 && one.f >= 90 && (!two || one.f - two.f >= 20) ? shaped(one.text, typed) : ""
}

// The emoji whose name or other words for it begin like this
var names = {}
function find(text, files) {
    tables()
    var words = fold(composed(text).toLowerCase()).split(" ").filter(function (w) { return w }), named = [], exact = [], rest = []
    if (words.length) files.forEach(function (file) {
        if (names[file] === undefined) names[file] = read("emoji/names-" + file + ".txt").split("\n").filter(function (l) { return l && l[0] !== "#" }).map(function (l) {
            var at = l.indexOf(" ")
            return l.substring(0, at) + fold(l.substring(at))
        })
        names[file].forEach(function (l) {
            if (!words.every(function (w) { return l.indexOf(" " + w) >= 0 })) return
            var at = l.indexOf(" "), all = words.every(function (w) { return (l + " ").indexOf(" " + w + " ") >= 0 })
            ;(!all ? rest : l.substr(at + 1, words[0].length) === words[0] ? named : exact).push(l.substring(0, at))
        })
    })
    return named.concat(exact, rest).filter(function (e, i, all) { return all.indexOf(e) === i }).slice(0, 60)
}

WorkerScript.onMessage = function (m) {
    if (m.keys) {
        spot = {}
        m.keys.forEach(function (k) { spot[k[0]] = [k[1], k[2]] })
    }
    if (m.load) load(m.load, m.own)
    if (m.find !== undefined) WorkerScript.sendMessage({ question: m.question, emoji: find(m.find, m.files) })
    if (!order.length) return
    if (m.typed) {
        var low = m.typed.toLowerCase()
        if (order.some(function (l) { return known(langs[l], low) })) return
        mine[m.typed] = (mine[m.typed] || 0) + 1
        return WorkerScript.sendMessage({ keep: m.typed, list: order[0] })
    }
    if (m.forget) {
        delete mine[m.forget]
        delete mine[m.forget.toLowerCase()]
    }
    if (m.word) {
        var a = answer(m.word, m.before || [])
        WorkerScript.sendMessage({ question: m.question, word: m.word, words: a.words, fix: a.fix })
    } else if (m.before)
        WorkerScript.sendMessage({ question: m.question, word: "", words: m.before.length ? next(m.before) : [] })
}
