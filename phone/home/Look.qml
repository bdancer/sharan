import QtQuick 2.6
import Nemo.Configuration 1.0
import "themes.js" as Themes

// The colours in use and the sizes everything is made of, see DESIGN.md. look.c has the parts listed in themes.js;
// look.choose() changes them everywhere at once. Distances are the phone's own (8 here is Theme.paddingMedium), so ours and those
// on Jolla's pages are the same.
QtObject {
    id: look
    readonly property var all: Themes.list
    readonly property var c: Themes.get(saved.value)
    property QtObject saved: ConfigurationValue { key: "/apps/phone-home/theme"; defaultValue: "tokyo-night" }
    function choose(id) { saved.value = id }
    property QtObject shadows: ConfigurationValue { key: "/apps/phone-home/shadows"; defaultValue: "slight" }
    // the theme's own colors for calendars, notes and playlists, see themes.js
    readonly property var inks: c.ink.filter(Boolean)
    function ink(number) { return c.ink[number] }       // 0 red, 2 yellow, 3 green, 5 blue: every theme has these
    function near(color) { return color && Qt.lighter(color, 1).a > 0 ? Themes.near(c, "#" + String(Qt.lighter(color, 1)).slice(-6)) : "transparent" }
    readonly property color onInk: c.light ? "#ffffff" : c.page || dark         // text on them

    // Made in a second step: our Silica uses this file too, if it imported Silica the two would wait for each other
    readonly property var phone: Qt.createQmlObject("import QtQuick 2.6; import Sailfish.Silica 1.0; QtObject { readonly property var t: Theme; readonly property var s: Screen }", look)
    readonly property real u: Math.min(phone.s.width, phone.s.height) / 387       // for drawings: the width of the sketches

    readonly property real wide: 387 * u
    readonly property real shoulder: phone.s.hasCutouts ? Math.round(wide * 38 / 1032) : 0      // the notch curves out this far at both sides of its rectangle (measured in a photo)

    readonly property real cutout: phone.s.hasCutouts ? phone.s.topCutout.y + phone.s.topCutout.height : 0
    readonly property real underNotch: cutout ? cutout + Math.ceil(16 * u) : 0        // what stands under the notch begins here at the earliest, only a page's background may touch it

    // distances: padding, margins and gaps are one of these
    readonly property real s4: phone.t.paddingSmall
    readonly property real s8: 2 * s4
    readonly property real s12: 3 * s4
    readonly property real s16: 4 * s4
    readonly property real s24: 6 * s4
    readonly property real s32: 8 * s4
    readonly property real s48: 12 * s4             // the least height of a row, a button and everything else that can be tapped
    readonly property real gutter: phone.t.horizontalPageMargin     // 18: screen's edge to card and title, card's edge to its text
    readonly property real text: 2 * gutter         // where the text in a card and its heading begin

    // round corners: fields and small parts, cards, dialogs and sheets
    readonly property real r12: s12
    readonly property real r16: s16
    readonly property real r24: s24

    // the parts of the home screen and their drawings
    readonly property real tile: 62 * u             // the picture of an app
    readonly property real cell: 86 * u             // its place in the grid: 12 at each side
    readonly property real cellHeight: 92 * u
    readonly property real cellGap: (cell - tile) / 2
    function curve(size) { return size * 17 / 62 }  // round corners of a picture of this size
    readonly property real mini: 14 * u             // the pictures on a folder, the one on a card
    readonly property real tileSmall: 26 * u
    readonly property real badge: 22 * u
    readonly property real glyph: 30 * u            // line drawings
    readonly property real glyphSmall: 21 * u       // in a tile of 32
    readonly property real thin: Math.round(1 * u)
    readonly property real line: 2.5 * u            // around what is chosen
    readonly property real groove: 5 * u            // sliders, the bar at the bottom
    readonly property real handle: 130 * u
    readonly property real menu: 220 * u
    readonly property real preview: 112 * u
    readonly property real tab: 130 * u
    readonly property real bigClock: 88 * u
    readonly property real barClock: 14.2 * u       // in the status bar
    readonly property real clock: 68 * u

    // the weather: its pictures, temperatures and the drawing of 24 hours; what is cold and warm, 4.5:1 on "solid"
    readonly property real sky: 42 * u
    readonly property real skySmall: 30 * u
    readonly property real skyLarge: 60 * u
    readonly property real degrees: 32 * u
    readonly property real degreesSmall: 21 * u
    readonly property real degreesLarge: 58 * u
    readonly property real chart: 132 * u
    readonly property color solid: "#" + c.sheet.slice(-6)                      // a sheet nothing shines through
    readonly property color rain: c.light ? "#1764be" : c.page ? ink(5) : "#79b8ff"
    readonly property color warnBack: c.light ? "#fff0cc" : "#3a2e17"
    readonly property color warnInk: c.light ? "#6b4600" : "#f5ce82"
    readonly property var warmth: c.light ? ["#1764be", "#5b6673", "#8a5600", "#b92f22"] : [rain, "#" + c.on.slice(-6), c.page ? ink(2) : "#ffd166", c.page ? c.bad : "#ff7a6b"]
    function warm(t) { return warmth[t <= 0 ? 0 : t < 18 ? 1 : t < 28 ? 2 : 3] }        // always of the temperature in °C

    // colours which are the same in every theme
    readonly property color light: "#ffffff"        // on the wallpaper and on coloured tiles
    readonly property color dark: "#15181d"         // on light
    readonly property color black: "#000000"
    readonly property color paper: "#eef0f3"        // the tile of a foreign icon, the remove badge
    readonly property color tileTop: "#4a5490"     // the same in a drawn set of icons, from top to bottom
    readonly property color tileLow: "#232842"
    readonly property color shadow: "#66000000"     // under white text on the wallpaper
    readonly property real drop: shadows.value === "off" ? 0 : shadows.value === "strong" ? .9 : .5      // how dark the shadow around the dock, the cards and the weather is
    readonly property real dropOut: Math.round(20 * u)     // how far it goes, see shadow.py
    readonly property color veil: "#99000000"       // over what is not ready or not in front
    readonly property color smoke: "#8024262c"      // round buttons on the wallpaper, and pressed
    readonly property color smokeDown: "#b0303238"
    readonly property color track: c.light ? "#33000000" : "#2bffffff"      // of switches and sliders
    readonly property color go: c.light || c.page ? c.accent : "#34c759"    // a switch that is on
    readonly property var hue: ({ blue: "#1677e0", green: "#1e9e53", orange: "#e07b10", pink: "#d6335c", purple: "#6b4ccf", magenta: "#b23a8e",
                                  teal: "#14807f", indigo: "#4a55c8", red: "#d13a31", grey: "#6b7480" })

    // how long something moves
    readonly property int quick: 150
    readonly property int calm: 220
    readonly property int slow: 300

    // text sizes, the same as Silica's in its own font
    readonly property real tiny: .92 * phone.t.fontSizeExtraSmall
    readonly property real small: .92 * phone.t.fontSizeSmall
    readonly property real body: .92 * phone.t.fontSizeMedium
    readonly property real title: .92 * phone.t.fontSizeLarge
    readonly property real heading: .92 * phone.t.fontSizeExtraLarge

    // the round corners of the glass, as the phone tells them
    readonly property real corner: Math.max(phone.s.topLeftCorner.radius, phone.s.topRightCorner.radius)
    readonly property real cornerBelow: Math.max(phone.s.bottomLeftCorner.radius, phone.s.bottomRightCorner.radius)
    // How far the centre of something round (radius b) is from the two edges of a corner, to be 8 away from them and from the curve
    function tuck(b, corner) { return Math.max(s8 + b, corner - (corner - b - s8) / Math.SQRT2) }
}
