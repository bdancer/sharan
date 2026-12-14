import QtQuick 2.6
import Nemo.Configuration 1.0

// Gives the phone's own apps and pages the colours of our theme: they all read the system colours from these settings.
// The colours of the ambience are kept and come back with the Glass theme, or by try.sh, which reads "ambience" (the keys in the order below).
// Programs which are not written in QML read the whole theme from "colors": the fields of themes.js.
Item {
    id: dress
    readonly property var keys: [primary, secondary, highlight, highlight2, scheme]
    readonly property var want: look.c.page ? [full(look.c.on), full(look.c.sub), full(look.c.accent), full(look.c.accent), look.c.light ? 1 : 0] : null
    function full(c) { return "#ff" + c.slice(-6).toLowerCase() }
    function now() { return keys.map(function (k) { return k.value }) }
    function put(values) {
        keys.forEach(function (k, i) { if (k.value !== values[i]) k.value = values[i] })
    }
    readonly property string all: JSON.stringify(look.c)
    function apply() {
        if (colors.value !== all) colors.value = all
        // not set by the phone's settings: they are made from the highlight, a dark blue
        dimmer.value = want ? full(look.c.page) : undefined
        chosen.value = want ? full(look.c.accent) : undefined
        error.value = want ? full(look.c.bad) : undefined
        var kept = JSON.parse(saved.value || "{}"), have = JSON.stringify(now())
        if (have !== JSON.stringify(kept.ours)) kept.theirs = now()     // an ambience was picked since, or this is the first time
        if (want) {
            saved.value = JSON.stringify({ theirs: kept.theirs, ours: want })
            put(want)
        } else if (kept.ours) {
            put(kept.theirs)
            saved.value = ""
        }
    }
    onAllChanged: wait.restart()
    Timer { id: wait; interval: 300; running: true; onTriggered: dress.apply() }

    ConfigurationValue { id: saved; key: "/apps/phone-home/ambience"; defaultValue: "" }
    ConfigurationValue { id: colors; key: "/apps/phone-home/colors"; defaultValue: "" }
    ConfigurationValue { id: primary; key: "/desktop/jolla/theme/color/primary"; defaultValue: "#ffffffff"; onValueChanged: wait.restart() }
    ConfigurationValue { id: secondary; key: "/desktop/jolla/theme/color/secondary"; defaultValue: "#ffbababa" }
    ConfigurationValue { id: highlight; key: "/desktop/jolla/theme/color/highlight"; defaultValue: "#fffe9a80"; onValueChanged: wait.restart() }
    ConfigurationValue { id: highlight2; key: "/desktop/jolla/theme/color/secondaryHighlight"; defaultValue: "#ffc47662" }
    ConfigurationValue { id: dimmer; key: "/desktop/jolla/theme/color/highlightDimmer" }
    ConfigurationValue { id: chosen; key: "/desktop/jolla/theme/color/highlightBackground" }
    ConfigurationValue { id: error; key: "/desktop/jolla/theme/color/error" }
    ConfigurationValue { id: scheme; key: "/desktop/jolla/theme/color_scheme"; defaultValue: 0 }
}
