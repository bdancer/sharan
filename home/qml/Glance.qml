import QtQuick 2.6
import "weather.js" as W
import "layout.js" as Layout

// The weather on the home screen, at the right under the battery. It never lies on an icon: with icons in the screen's top row it keeps
// only picture and temperature, or goes. A tap opens the panel, without a city its settings.
MouseArea {
    id: glance

    readonly property var view: weather.view
    readonly property var place: weather.places[0] || null
    readonly property string over: !place ? "Weather" : view ? view.say : place.name
    readonly property string under: !place ? "Choose a City" : view ? W.warning(view, weather.units) || W.next(view, weather.units) : weather.trouble(place)

    // of both pages which can be seen while one is turned
    readonly property real at: (pager.contentX - pager.originX) / Math.max(1, pager.width)
    readonly property int taken: Math.max(filled(Math.floor(at + .01)), filled(Math.ceil(at - .01)))
    function filled(n) { return n >= home.pageCount ? 4 : Layout.topRow((home.layout.pages[Math.max(0, n)] || []).length, home.low) }
    readonly property real room: pager.width - look.gutter - (taken ? home.cellX(taken - 1, 0) + look.cell : look.gutter)
    readonly property real least: picture.width + (view ? look.s8 + degrees.width : 0)
    readonly property real most: Math.max(first.implicitWidth, second.implicitWidth)
    readonly property bool worded: !taken || most + look.s12 + least <= room
    readonly property bool shown: weather.choice.home && taken < 4 && least <= room && !home.editing && !home.searching && !home.theming && !home.openFolder && !home.cardsOpen && !home.weatherOpen
            && !volumeControl.windowVisible         // its bar would cover one half

    z: 2            // a list puts its own pages at 1
    x: pager.contentX + pager.width - width - look.gutter
    y: home.firstRow
    width: (worded ? words.width + look.s12 : 0) + least
    height: look.s48
    visible: opacity > 0
    enabled: shown
    opacity: shown ? 1 : 0
    scale: pressed ? .97 : 1
    transformOrigin: Item.Right
    Behavior on opacity { NumberAnimation { duration: look.quick } }
    onClicked: home.showWeather(!place)

    Sky { id: picture; anchors { right: parent.right; verticalCenter: parent.verticalCenter } kind: glance.view ? glance.view.kind : "partly" }
    Label {
        id: degrees
        visible: !!glance.view
        anchors { right: picture.left; rightMargin: look.s8; verticalCenter: parent.verticalCenter }
        text: glance.view ? W.temp(glance.view.t, weather.units) : ""
        font { family: look.clockFace + "," + look.semibold; weight: Font.Normal; pixelSize: look.degrees }
        style: Text.Raised; styleColor: look.shadow
    }
    Column {
        id: words
        visible: glance.worded
        anchors { right: parent.right; rightMargin: glance.least + look.s12; verticalCenter: parent.verticalCenter }
        width: Math.min(glance.most, glance.room - glance.least - look.s12)
        Label { id: first; width: parent.width; horizontalAlignment: Text.AlignRight; elide: Text.ElideRight; text: glance.over; style: Text.Raised; styleColor: look.shadow }
        Label { id: second; width: parent.width; horizontalAlignment: Text.AlignRight; elide: Text.ElideRight; text: glance.under; font.family: look.medium; style: Text.Raised; styleColor: look.shadow }
    }
}
