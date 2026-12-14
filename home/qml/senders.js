.pragma library
// Which picture belongs to a notification. Pure functions, see test_senders.js.
// The names are those of the phone's own senders and of /usr/share/lipstick/notificationcategories.
var APPS = {
    sms: "messaging", mms: "messaging", chat: "messaging", invitation: "messaging", "invitation-pending": "messaging", "friend-request": "messaging", messaging: "messaging",
    "missed-call": "phone", voicemail: "phone", "end-call": "phone", "emergency-call": "phone",
    alarm: "clock", timer: "clock", calendar: "calendar", birthday: "calendar", date: "calendar", email: "email", mail: "email",
    "jolla-apps": "store", installed: "store", "application-update": "store"
}
// A white sign on a coloured tile, as in Settings
var SIGNS = {
    charging: ["battery", "green"], battery: ["battery", "green"], "battery-saver": ["battery-saver", "green"], usb: ["usb", "blue"], "sd-card": ["sd-card", "orange"],
    bluetooth: ["bluetooth", "blue"], "bluetooth-device": ["bluetooth-device", "blue"], "connection-wlan": ["wlan", "blue"], wlan: ["wlan", "blue"], "connection-mobile": ["data-traffic", "green"],
    locked: ["device-lock", "grey"], settings: ["setting", "grey"], resources: ["setting", "grey"], "system-update": ["sailfish", "teal"], backup: ["backup", "teal"], health: ["health", "red"],
    transfer: ["transfer", "indigo"], volume: ["speaker", "pink"], "volume-mute": ["speaker-mute", "pink"], ringtone: ["sounds", "pink"], "ringtone-mute": ["silent", "pink"],
    diskspace: ["storage", "orange"], warning: ["warning", "orange"], information: ["about", "grey"]
}
var KINDS = [[/^x-nemo\.messaging\.voicemail/, "voicemail"], [/^x-nemo\.messaging|^im\./, "sms"], [/^x-nemo\.call|^x-jolla\.cellular/, "missed-call"], [/^x-nemo\.battery/, "battery"],
             [/^x-nemo\.system-update/, "system-update"], [/^x-nemo\.software-update/, "application-update"], [/^x-nemo\.email/, "email"], [/diskspace/, "diskspace"], [/devicelock/, "locked"]]

// note: icon, category, owner (a .desktop file or program), name (of the app). apps: [{ file, title, icon }].
// Returns { tile: an app's icon } or { sign, hue } or { picture }.
function face(note, apps) {
    var icon = String(note.icon || ""), picture = /^(\/|image:|file:|data:)/.test(icon) && icon.indexOf("image://theme/") < 0
    var word = icon.replace("image://theme/", "").replace(/^icon-(lock|system|launcher|s-status|s|m|l)-/, "").replace(/\?.*/, "")
    var owner = String(note.owner || "").replace(/^.*\/|\.desktop$/g, "")
    var app = apps.filter(function (a) { return owner && a.file.replace(/^.*\/|\.desktop$/g, "") === owner })[0] || apps.filter(function (a) { return note.name && a.title === note.name })[0]
    if (app && app.icon !== "icon-launcher-settings") return { tile: app.icon }
    var plain = word === "" || word === "information" || word === "warning"     // says nothing about the sender
    if (plain || word === "charging") KINDS.some(function (k) { if (!k[0].test(note.category || "")) return false; word = k[1]; return true })
    if (picture) return { picture: icon[0] === "/" ? "file://" + icon : icon }
    if (APPS[word]) return { tile: "icon-launcher-" + APPS[word] }
    if (icon.indexOf("icon-launcher-") >= 0) return { tile: "icon-launcher-" + word }
    if (SIGNS[word] && word !== "information") return { sign: SIGNS[word][0], hue: SIGNS[word][1] }
    if (app) return { tile: app.icon }
    if (word && word !== "information") return { picture: "image://theme/" + icon.replace("image://theme/", "") }
    return { sign: SIGNS.information[0], hue: SIGNS.information[1] }
}
