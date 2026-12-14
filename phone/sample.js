// Test copy only: everything made up that its pictures show. bench.py runs it at every start, "uv run bench.py sample" again.
// Short, plausible, nothing twice, US English; times follow from the clock. Contacts, calls and messages stay empty.
(function () {
    var minute = 60000, now = Date.now(), seven = new Date(); seven.setHours(7, 0, 0, 0)
    function clock(t) { return Format.formatDate(new Date(t), Formatter.TimeValue) }
    remote.sent.forEach(function (n) { n.close() })
    remote.sent = [     // the oldest first; icon and category as the real senders give them, see home/senders.js
        ["Clock", "Missed Alarm", clock(seven) + ", Wake Up", seven.getTime(), "icon-lock-alarm", ""],
        ["Calendar", "Team Breakfast", "Tomorrow at " + clock(new Date(2026, 0, 1, 9, 30)) + ", River Café", now - 38 * minute, "icon-lock-calendar", ""],
        ["Phone", "Missed Call", "Leo, " + clock(now - 14 * minute), now - 14 * minute, "icon-lock-missed-call", "x-nemo.call.missed"],
        ["Messages", "Maya", "Dinner at 8? I booked the corner table", now - 2 * minute, "icon-lock-sms", "x-nemo.messaging.sms"]
    ].map(function (n) {
        var m = message.createObject(remote, { appName: n[0], summary: n[1], body: n[2], previewSummary: n[1], previewBody: n[2], timestamp: new Date(n[3]), appIcon: n[4], category: n[5] })
        m.publish()
        return m
    })
    function ids(names) { return names.split(" ").map(function (n) { return "/usr/share/applications/" + n + ".desktop" }) }
    shell.layout = { pages: [ids("jolla-contacts jolla-gallery jolla-settings store-client").concat("f1")], dock: ids("voicecall-ui jolla-messages sailfish-browser jolla-camera"),
                     folders: { f1: { name: "Tools", apps: ids("jolla-clock fingerterm jolla-calculator") } }, known: shell.layout.known }
    shell.place(); shell.save()
    return remote.sent.length + " notifications"
})()
