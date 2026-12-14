// Where every app sits. Pure functions on {pages, dock, folders, known}; ids are .desktop paths or folder keys.
.pragma library

var PER_PAGE = 24, DOCK = 4

function without(list, id) { return list.filter(function (i) { return i !== id }) }

function pluck(s, id) {
    s.pages = s.pages.map(function (p) { return without(p, id) })
    s.dock = without(s.dock, id)
    for (var k in s.folders) s.folders[k].apps = without(s.folders[k].apps, id)
    return s
}

function swap(s, from, to) {
    function f(i) { return i === from ? to : i }
    s.pages = s.pages.map(function (p) { return p.map(f) })
    s.dock = s.dock.map(f)
}

// Drops empty folders and pages, pushes overfull pages onwards. keepEmpty while a drag is going on.
function tidy(s, keepEmpty) {
    for (var k in s.folders) {
        if (!s.folders[k].apps.length) { pluck(s, k); delete s.folders[k] }
    }
    for (var i = 0; i < s.pages.length; i++) {
        if (s.pages[i].length > PER_PAGE) {
            if (!s.pages[i + 1]) s.pages.push([])
            s.pages[i + 1] = s.pages[i].splice(PER_PAGE).concat(s.pages[i + 1])
        }
    }
    if (!keepEmpty) s.pages = s.pages.filter(function (p) { return p.length })
    if (!s.pages.length) s.pages = [[]]
    return s
}

function add(s, id) {
    for (var i = 0; i < s.pages.length; i++)
        if (s.pages[i].length < PER_PAGE) { s.pages[i].push(id); return s }
    s.pages.push([id])
    return s
}

// Where an app is, so that it can come back there: page (-1 is the dock) or folder, and its number in it. null: not on the home screen
function where(s, id) {
    for (var k in s.folders) { var i = s.folders[k].apps.indexOf(id); if (i >= 0) return { folder: k, name: s.folders[k].name, n: i, at: where(s, k) } }
    if (s.dock.indexOf(id) >= 0) return { page: -1, n: s.dock.indexOf(id) }
    for (i = 0; i < s.pages.length; i++) if (s.pages[i].indexOf(id) >= 0) return { page: i, n: s.pages[i].indexOf(id) }
    return null
}
function putBack(s, id, w) {
    if (!w) return
    if (w.folder) {
        if (!s.folders[w.folder]) { s.folders[w.folder] = { name: w.name, apps: [] }; putBack(s, w.folder, w.at) }
        s.folders[w.folder].apps.splice(w.n, 0, id)
    } else if (w.page < 0 ? s.dock.length < DOCK : s.pages[w.page]) (w.page < 0 ? s.dock : s.pages[w.page]).splice(w.n, 0, id)
    else add(s, id)
}

// An app whose .desktop file got another name stays where it stood. renamed: { the new id: the old one }, as the new files say it
// (X-Sharan-Renamed-From). For a saved layout, before fit() sees it: there the old id would be an app that went, and the new one a new app.
function rename(s, renamed) {
    if (!s || !s.pages) return s
    for (var id in renamed) {
        var old = renamed[id], place = where(s, old) || s.gone && s.gone[old]       // gone: the new name came while this layout was in use
        if (place) { pluck(s, id); pluck(s, old); putBack(s, id, place) }
        var named = function (list) { return (list || []).map(function (i) { return i === old ? id : i }).filter(function (i, n, all) { return all.indexOf(i) === n }) }
        s.known = named(s.known); s.took = named(s.took)
        if (s.gone) delete s.gone[old]
    }
    return s
}

function has(s, id) { return s.known.indexOf(id) >= 0 && JSON.stringify([s.pages, s.dock, s.folders]).indexOf(JSON.stringify(id)) >= 0 }

// Fits a saved layout to the apps that are installed now. New apps go on the home screen, uninstalled ones go away,
// and an app taken off the home screen stays off. The place of one that went away is kept until the next start: it may only be updated. The first time Phone, Messages, the default browser and Camera go in the dock.
// instead: {new app: the one it stands in for}. It takes that one's place, once; the other one stays in All Apps.
function fit(saved, ids, browser, start, instead) {
    var first = ["voicecall-ui", "jolla-messages", String(browser).replace(/^.*\/|\.desktop$/g, ""), "jolla-camera"]
    var s = saved && saved.pages ? saved : { pages: [[]], dock: [], folders: {}, known: [] }
    var fresh = !s.known.length
    var gone = !start && s.gone || {}, away = s.known.filter(function (id) { return ids.indexOf(id) < 0 })
    away.forEach(function (id) { gone[id] = where(s, id) })
    away.forEach(function (id) { pluck(s, id) })
    var back = ids.filter(function (id) { return gone[id] !== undefined })
    back.sort(function (a, b) { return (gone[a] ? gone[a].n : 0) - (gone[b] ? gone[b].n : 0) })
    back.forEach(function (id) { putBack(s, id, gone[id]); delete gone[id] })
    s.gone = gone
    ids.forEach(function (id) {
        if (s.known.indexOf(id) >= 0 || back.indexOf(id) >= 0) return
        var name = id.replace(/^.*\/|\.desktop$/g, "")
        if (fresh && first.indexOf(name) >= 0) s.dock.push(id)
        else add(s, id)
    })
    if (fresh) s.dock.sort(function (a, b) {
        function at(id) { return first.indexOf(id.replace(/^.*\/|\.desktop$/g, "")) }
        return at(a) - at(b)
    })
    s.known = ids.slice()
    s.took = s.took || []
    for (var id in instead || {}) {
        var place = s.took.indexOf(id) < 0 && where(s, instead[id])
        if (!place) continue
        pluck(s, id); pluck(s, instead[id]); putBack(s, id, place); s.took.push(id)
    }
    return tidy(s)
}

// With the icons near the thumb, a page that is not full leaves its empty rows at the top: how many.
var ROWS = 6
function emptyRows(count, low) { return low ? ROWS - Math.max(1, Math.min(ROWS, Math.ceil(count / 4))) : 0 }
// How many icons stand in the screen's top row, from the left; what lies beside them may use the rest.
function topRow(count, low) { return emptyRows(count, low) ? 0 : Math.min(4, count) }
// The place under the finger, from the column and the row on the screen.
function slotAt(col, row, count, low) {
    return Math.max(0, Math.min(3, col)) + 4 * Math.max(0, Math.min(ROWS - 1, row) - emptyRows(count, low))
}

function moveToPage(s, id, page, index) { pluck(s, id); s.pages[page].splice(index, 0, id); return s }

function moveToDock(s, id, index) {
    if (s.folders[id] || (s.dock.indexOf(id) < 0 && s.dock.length >= DOCK)) return s
    pluck(s, id); s.dock.splice(index, 0, id)
    return s
}

// What a folder is called: by the kinds of the apps in it, as their .desktop files give them (Categories). The phone's own apps give none.
var OWN = {
    "jolla-camera": ["Photos & Video"], "jolla-gallery": ["Photos & Video"], "jolla-mediaplayer": ["Music"], "jolla-messages": ["Social"], "jolla-contacts": ["Social"], "voicecall-ui": ["Social"],
    "jolla-email": ["Productivity", "Social"], "jolla-calendar": ["Productivity"], "jolla-notes": ["Productivity"], "sailfish-office": ["Productivity"], "jolla-calculator": ["Tools"],
    "jolla-clock": ["Tools"], "fingerterm": ["Tools"], "jolla-settings": ["System", "Tools"], "store-client": ["System", "Shopping"], "sailfish-browser": ["Tools", "News"]
}
var KINDS = [
    ["Games", /^(Game|.*Game)$/], ["Music", /^(Audio|Music|Player|Midi)$/], ["Photos & Video", /^(Video|Photography|Graphics|.*Graphics|Viewer|Scanning)$/],
    ["Social", /^(InstantMessaging|Chat|IRCClient|ContactManagement|Telephony|VideoConference|SocialNetworking)$/],
    ["Productivity", /^(Office|Email|Calendar|WordProcessor|Spreadsheet|Presentation|ProjectManagement|Finance|Dictionary|TextEditor|Education)$/],
    ["News", /^(News|Feed)$/], ["Travel", /^(Maps|Geography|Navigation|Travel)$/], ["Shopping", /^(X-)?Shopping$/], ["System", /^(System|Settings|PackageManager|Monitor)$/],
    ["Tools", /^(Utility|Calculator|Clock|FileManager|FileTools|Development|Accessories|TerminalEmulator|WebBrowser|.*Tool)$/]
]
function kinds(id, categories) {
    var name = id.replace(/^.*\/|\.desktop$/g, ""), found = []
    String(categories || "").split(";").forEach(function (c) { KINDS.forEach(function (k) { if (k[1].test(c.trim()) && found.indexOf(k[0]) < 0) found.push(k[0]) }) })
    return OWN[name] || found
}
// The kind both share, or that of the app which was dropped on, or of the other one; never a name that is taken.
function folderName(s, dropped, on) {
    var taken = Object.keys(s.folders).map(function (k) { return s.folders[k].name })
    var free = on.filter(function (k) { return dropped.indexOf(k) >= 0 }).concat(on, dropped).filter(function (k) { return taken.indexOf(k) < 0 })
    if (free.length) return free[0]
    for (var n = 1, name = "Folder"; taken.indexOf(name) >= 0; name = "Folder " + ++n) ;
    return name
}

// Drop id onto target: joins the folder, or makes a new one out of the two.
function stack(s, id, target, name) {
    if (s.folders[id] || id === target) return s
    pluck(s, id)
    if (s.folders[target]) { s.folders[target].apps.push(id); return s }
    var n = 1
    while (s.folders["f" + n]) n++
    swap(s, target, "f" + n)
    s.folders["f" + n] = { name: name, apps: [target, id] }
    return s
}
