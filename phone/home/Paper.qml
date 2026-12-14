import QtQuick 2.6
import Nemo.Configuration 1.0

// The wallpaper in use: one of our styles in the colours of the theme, or "own", the picture set in Jolla's way
QtObject {
    readonly property var styles: [["dunes", "Dunes"], ["mist", "Mist"], ["horizon", "Horizon"], ["silk", "Silk"], ["own", "My Picture"]]
    readonly property string style: saved.value
    readonly property url url: at(style)
    property QtObject look: Look {}
    property QtObject saved: ConfigurationValue { key: "/apps/phone-home/wallpaper"; defaultValue: "dunes" }
    function at(name) { return name === "own" ? "" : Qt.resolvedUrl("wallpapers/" + name + "-" + look.c.id + ".jpg") }
    function choose(name) { saved.value = name }
}
