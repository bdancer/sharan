.pragma library
// Which app a window belongs to. "chain" are the command lines of its process and of those that started it (Phone::process), the own one
// first; "apps" are { path, exec } of the desktop files. An app may run in a sandbox or have been started by a helper that was there before.

var HELPERS = /^(invoker|sailjail|firejail|env|sh|bash|busybox|single-instance|python3?(\.\d+)?|booster-.*|booster)$/

function base(path) { return String(path).split("/").pop() }
function words(line) { return (String(line).match(/"[^"]*"|'[^']*'|\S+/g) || []).map(function (w) { return w.replace(/^(["'])(.*)\1$/, "$2") }) }

// the program in a command line: the first word that is neither a helper nor one of its options
function program(list) {
    for (var i = 0; i < list.length; i++) {
        var w = list[i]
        if (!w || w[0] === "-" || w[0] === "%" || /^\w+=/.test(w)) { if (/^(-p|-a|-n|-d)$/.test(w)) i++; continue }
        if (!HELPERS.test(base(w))) return base(w)
    }
    return ""
}
// the name of the desktop file a sandbox or a booster was told: "-p name.desktop", "--profile=name", "--application=name"
function told(list) {
    var names = []
    list.forEach(function (w, i) {
        var m = /^--(?:profile|application|desktop|app)=(.+)$/.exec(w)
        if (m) names.push(m[1])
        else if ((w === "-p" || w === "-a") && list[i + 1]) names.push(list[i + 1])
        else if (/\.desktop$/.test(w)) names.push(w)
    })
    return names.map(function (n) { return base(n).replace(/\.(desktop|profile)$/, "") })
}
function appOf(chain, apps) {
    var i, found
    for (i = 0; i < chain.length; i++) {
        var names = told(chain[i])
        found = apps.filter(function (a) { return names.indexOf(base(a.path).replace(/\.desktop$/, "")) >= 0 })[0]
        if (found) return found.path
    }
    for (i = 0; i < chain.length; i++) {
        var run = program(chain[i])
        found = run ? apps.filter(function (a) { return program(words(a.exec)) === run }) : []
        if (found.length) return found[0].path
    }
    return ""
}
