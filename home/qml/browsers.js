.pragma library
// What a .desktop file and mimeapps.list say about browsers. Pure functions, see test_browsers.js.
var KINDS = ["x-scheme-handler/http", "x-scheme-handler/https", "text/html", "application/xhtml+xml"]

function isBrowser(file, mimeTypes) {
    return /^[\w.+-]+\.desktop$/.test(file) && String(mimeTypes).split(";").indexOf(KINDS[1]) >= 0
}

// The value of a key in a group of a file like these
function value(text, group, key) {
    var inside = false, lines = text.split("\n")
    for (var i = 0; i < lines.length; i++) {
        if (lines[i][0] === "[") inside = lines[i].trim() === "[" + group + "]"
        else if (inside && lines[i].split("=")[0].trim() === key) return lines[i].slice(lines[i].indexOf("=") + 1).trim()
    }
    return ""
}

// mimeapps.list with this program as the default for web pages, everything else in it as it was
function choose(text, file) {
    var head = "[Default Applications]", inside = false
    var kept = text.split("\n").filter(function (line) {
        if (line[0] === "[") inside = line.trim() === head
        return !(inside && KINDS.indexOf(line.split("=")[0].trim()) >= 0)
    }).join("\n").replace(/\n+$/, "")
    if (kept.split("\n").indexOf(head) < 0) kept += (kept ? "\n\n" : "") + head
    return kept.replace(head, function () { return head + KINDS.map(function (k) { return "\n" + k + "=" + file }).join("") }) + "\n"
}

// What the program's "settings" action adds to its normal command: the arguments to start it with. Null: it has no such action,
// or the action starts something else.
function settingsArguments(desktop) {
    if (value(desktop, "Desktop Entry", "Actions").split(";").indexOf("settings") < 0) return null
    var words = function (group) { return value(desktop, group, "Exec").split(/\s+/).filter(function (w) { return w && !/^%[a-zA-Z]$/.test(w) }) }
    var own = words("Desktop Entry"), action = words("Desktop Action settings")
    if (!own.length || action.length <= own.length || own.some(function (w, i) { return w !== action[i] })) return null
    return action.slice(own.length)
}
