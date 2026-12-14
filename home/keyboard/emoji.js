.pragma library
.import "emojis.js" as Data
// Where one visible character begins and ends in a text, the colors of an emoji, and the name of its picture

function code(text, at) {       // of the character that begins at "at"
    var a = text.charCodeAt(at), b = text.charCodeAt(at + 1)
    return a >= 0xD800 && a < 0xDC00 && b >= 0xDC00 && b < 0xE000 ? (a - 0xD800) * 1024 + b - 0xDC00 + 0x10000 : a
}
function before(text, at) {     // the beginning of the character that ends at "at"
    return at > 1 && code(text, at - 2) >= 0x10000 ? at - 2 : Math.max(0, at - 1)
}
function flag(c) { return c >= 0x1F1E6 && c <= 0x1F1FF }
// Stands only together with what is before it: accents, the emoji form, the frame of a keycap, skin colors, the letters in a flag of a region
function follows(c) { return c >= 0x300 && c < 0x370 || c === 0xFE0E || c === 0xFE0F || c === 0x20E3 || c >= 0x1F3FB && c <= 0x1F3FF || c >= 0xE0020 && c <= 0xE007F || c === 0x200D }

// Where the visible character begins that ends at "at"
function start(text, at) {
    var i = before(text, at), c = code(text, i)
    if (flag(c)) {              // flags are pairs
        var n = 1
        for (var j = i; j > 0 && flag(code(text, before(text, j))); ++n) j = before(text, j)
        return n % 2 ? i : before(text, i)
    }
    while (i > 0 && (follows(c) || text.charCodeAt(i - 1) === 0x200D)) {
        i = before(text, i)
        c = code(text, i)
    }
    return i
}
// Is "at" in the middle of a visible character?
function inside(text, at) {
    var c = code(text, at), b = before(text, at)
    if (text.charCodeAt(at) >= 0xDC00 && text.charCodeAt(at) < 0xE000) return code(text, at - 1) >= 0x10000
    return follows(c) || text.charCodeAt(at - 1) === 0x200D || flag(c) && flag(code(text, b)) && start(text, at) === b
}

// An emoji in its six colors, nothing if it has none
function tones(text) {
    text = text.replace(/\ud83c[\udffb-\udfff]/g, "")
    var light = Data.skin.split(" ").filter(function (s) { return file(s.replace(/🏻/g, "")) === file(text) })[0]
    return light ? [text].concat(["\udffb", "\udffc", "\udffd", "\udffe", "\udfff"].map(function (c) { return light.replace(/🏻/g, "\ud83c" + c) })) : []
}

// The name of its picture
function file(text) {
    var parts = []
    for (var i = 0; i < text.length; ++i) {
        var c = code(text, i)
        if (c >= 0x10000) ++i
        if (c !== 0xFE0F) parts.push(c.toString(16))
    }
    return parts.join("-")
}
