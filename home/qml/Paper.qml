import QtQuick 2.6
import Nemo.Configuration 1.0

// The wallpaper in use: one of our styles in the colors of the theme, or "own", the picture chosen in the phone's settings
QtObject {
    readonly property var styles: [["dunes", "Dunes"], ["mist", "Mist"], ["horizon", "Horizon"], ["silk", "Silk"], ["own", "My Picture"]]
    readonly property string style: saved.value
    readonly property url url: at(style)
    // The setting names the description of the chosen ambience, a small file that says where its picture is: beside it
    readonly property string own: {
        var file = ambience.value || "", folder = file.replace(/[^\/]*$/, "")
        if (!/\.ambience$/.test(file)) return file ? "file://" + file : ""
        var r = new XMLHttpRequest
        r.open("GET", "file://" + file, false)
        try { r.send(); var picture = JSON.parse(r.responseText).wallpaper || ""; return !picture ? "" : "file://" + (picture[0] === "/" ? "" : folder) + picture } catch (e) { return "" }
    }
    property QtObject saved: ConfigurationValue { key: "/apps/phone-home/wallpaper"; defaultValue: "dunes" }
    property QtObject ambience: ConfigurationValue { key: "/desktop/jolla/theme/active_ambience"; defaultValue: "" }
    function at(name) { return name === "own" ? own : Qt.resolvedUrl("wallpapers/" + name + "-" + look.c.id + ".jpg") }
    function choose(name) { saved.value = name }
}
