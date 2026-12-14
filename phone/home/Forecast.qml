import QtQuick 2.6
import "weather.js" as W

// The weather's panel over the home or the lock screen. Any touch closes it and does nothing else; only the places at the top, the
// settings button and sliding over the 24 hours don't. Settings are made only where "mayChange" says so: the lock screen has none.
Item {
    id: forecast

    property bool mayChange             // where it is made there is also a "weather", see Weather.qml
    property bool open
    property bool setting
    property string chosen              // the place that is looked at: nothing is saved, the next time it begins with the main one
    property real fromX: .85            // where it grows from: a share of its width, and how far below its top
    property real fromY
    readonly property var place: weather.places.filter(function (p) { return p.id === chosen })[0] || weather.places[0] || null
    readonly property var view: place && weather.views[place.id] || null
    readonly property bool foreign: !!view && place.id !== weather.main
    property bool still
    property real shown: open ? 1 : 0
    Behavior on shown { enabled: !forecast.still; NumberAnimation { duration: forecast.open ? look.slow : look.quick; easing.type: Easing.OutCubic } }

    function show(settings) { back.stop(); sheet.lift = 0; pills.contentX = 0; chosen = ""; setting = mayChange && !!settings; open = true }
    function hide(now) { touch.mode = ""; still = !!now; open = false; still = false }       // now: without moving, when nobody sees it
    onVisibleChanged: if (!visible) setting = false

    visible: shown > 0
    enabled: open

    Rectangle { anchors.fill: parent; color: look.black; opacity: .47 * forecast.shown }
    MouseArea { anchors.fill: parent; preventStealing: true; onReleased: forecast.hide() }

    Shadow {
        id: around
        of: sheet
        opacity: look.drop * sheet.opacity
        transform: [
            Scale { origin.x: unfold.origin.x + around.out; origin.y: unfold.origin.y + around.out; xScale: unfold.xScale; yScale: unfold.yScale },
            Translate { y: sheet.lift }
        ]
    }
    Rectangle {
        id: sheet
        property real lift
        readonly property real room: forecast.height - y - look.s8
        readonly property bool calm: forecast.shown === 1
        x: look.s8
        y: Math.max(look.s32, look.underNotch)
        width: parent.width - 2 * x
        height: forecast.setting && settings.item ? Math.min(room, Math.max(page.height, settings.item.need)) : page.height
        radius: look.r24
        color: look.solid
        clip: true
        opacity: Math.min(1, forecast.shown * 2.5)
        transform: [
            Scale { id: unfold; origin.x: sheet.width * forecast.fromX; origin.y: forecast.fromY; xScale: .55 + .45 * forecast.shown; yScale: .1 + .9 * forecast.shown },
            Translate { y: sheet.lift }
        ]
        Behavior on height { enabled: sheet.calm; NumberAnimation { duration: look.calm; easing.type: Easing.OutCubic } }
        NumberAnimation { id: back; target: sheet; property: "lift"; to: 0; duration: look.calm; easing.type: Easing.OutCubic }

        Item {
            id: page
            readonly property real inner: width - 2 * look.gutter
            width: parent.width
            height: content.height + look.s8
            x: forecast.setting ? -width / 4 : 0
            opacity: forecast.setting ? 0 : 1
            visible: opacity > 0
            Behavior on x { enabled: sheet.calm; NumberAnimation { duration: look.calm; easing.type: Easing.OutCubic } }
            Behavior on opacity { enabled: sheet.calm; NumberAnimation { duration: look.calm } }

            MouseArea {                     // lies under everything here: sideways on the hours reads them, up takes the panel along, the rest closes
                id: touch
                property string mode
                property real x0
                property real y0
                anchors.fill: parent
                enabled: !forecast.setting
                preventStealing: true
                onPressed: { back.stop(); mode = ""; x0 = mouse.x; y0 = mouse.y }
                onPositionChanged: {
                    var x = mouse.x - x0, up = y0 - mouse.y, p = mapToItem(chart, x0, y0)
                    if (!mode && Math.abs(x) > 6 * u && Math.abs(x) > Math.abs(up) && chart.visible && p.y >= 0 && p.y <= chart.height) mode = "read"
                    else if (!mode && up > 10 * u) mode = "lift"
                    if (mode === "read") chart.reading = chart.at(mapToItem(chart, mouse.x, 0).x)
                    else if (mode === "lift") sheet.lift = Math.min(0, -up)
                }
                onReleased: {
                    if (mode === "lift" && sheet.lift > -60 * u) back.start()
                    else if (mode !== "read") forecast.hide()
                    mode = ""
                }
                onCanceled: { mode = ""; back.start() }
                onModeChanged: if (mode !== "read") chart.reading = -1
            }

            Item {
                id: head
                y: look.s8
                width: parent.width; height: look.s48
                Flickable {
                    id: pills
                    x: look.s8
                    width: (gear.active ? gear.x : parent.width) - 2 * x
                    height: parent.height
                    contentWidth: row.width
                    contentHeight: height
                    flickableDirection: Flickable.HorizontalFlick
                    boundsBehavior: Flickable.StopAtBounds
                    interactive: contentWidth > width
                    clip: true
                    Row {
                        id: row
                        spacing: look.s8
                        Repeater {
                            model: weather.places
                            MouseArea {
                                id: pill
                                readonly property bool on: !!forecast.place && forecast.place.id === modelData.id
                                readonly property var now: weather.views[modelData.id] || null
                                width: inside.width + 2 * inside.x; height: look.s48
                                onClicked: { forecast.chosen = modelData.id; pills.contentX = Math.max(0, Math.min(x - look.s48, pills.contentWidth - pills.width)) }
                                Rectangle { anchors { fill: parent; topMargin: look.s4; bottomMargin: look.s4 } radius: height / 2; visible: pill.on; color: look.c.chip }
                                Row {
                                    id: inside
                                    x: look.s12
                                    anchors.verticalCenter: parent.verticalCenter
                                    spacing: look.s4
                                    Glyph { visible: modelData.id === "own"; width: look.s16; anchors.verticalCenter: parent.verticalCenter; source: "icons/icon-m-location.png"; color: name.color }
                                    Label { id: name; width: Math.min(implicitWidth, page.inner / 2); elide: Text.ElideRight; text: modelData.name; color: pill.on ? look.c.on : look.c.sub }
                                    Label { visible: !!pill.now; text: pill.now ? W.temp(pill.now.t, weather.units) : ""; color: name.color }
                                }
                            }
                        }
                    }
                }
                Loader {
                    id: gear
                    active: forecast.mayChange
                    x: parent.width - look.gutter - look.s24 - look.s12
                    sourceComponent: MouseArea {
                        width: look.s48; height: look.s48
                        onClicked: forecast.setting = true
                        Glyph { anchors.centerIn: parent; width: look.s24; name: "set"; color: look.c.sub }
                    }
                }
            }

            Column {
                id: content
                x: look.gutter
                width: page.inner
                topPadding: head.y + head.height + look.s8

                Label {                     // nothing to show for this place
                    visible: !forecast.view
                    anchors.horizontalCenter: parent.horizontalCenter
                    topPadding: look.s48; bottomPadding: look.s48
                    text: forecast.place && !forecast.view ? weather.trouble(forecast.place) : ""
                    color: look.c.on; font.pixelSize: look.body
                }

                Item {
                    visible: !!forecast.view
                    width: parent.width; height: Math.max(picture.height, says.height)
                    Sky { id: picture; width: look.skyLarge; anchors.verticalCenter: parent.verticalCenter; kind: forecast.view ? forecast.view.kind : ""; light: !!look.c.light }
                    Label {
                        id: degrees
                        anchors { left: picture.right; leftMargin: look.s8; verticalCenter: parent.verticalCenter }
                        text: forecast.view ? W.temp(forecast.view.t, weather.units) : ""
                        color: look.c.on
                        font { family: clockFace.name + "," + semibold.name; weight: Font.Normal; pixelSize: look.degreesLarge }
                    }
                    Column {
                        id: says
                        anchors { left: degrees.right; leftMargin: look.s12; right: parent.right; verticalCenter: parent.verticalCenter }
                        Label { width: parent.width; bottomPadding: look.s4; text: forecast.view ? forecast.view.say : ""; wrapMode: Text.Wrap; color: look.c.on; font.pixelSize: look.body }
                        Repeater {
                            model: forecast.view ? ["Feels like " + W.temp(forecast.view.feels, weather.units), "High " + W.temp(forecast.view.days[0].hi, weather.units) + ", Low " + W.temp(forecast.view.days[0].lo, weather.units)] : []
                            Label { width: says.width; wrapMode: Text.Wrap; text: modelData; color: look.c.sub; font { family: medium.name; pixelSize: look.tiny } }
                        }
                    }
                }

                Item {                      // the strip for what is worth a warning
                    id: strip
                    readonly property string said: forecast.view ? W.warning(forecast.view, weather.units) : ""
                    visible: !!said
                    width: parent.width; height: look.s12 + look.s48
                    Rectangle {
                        anchors { fill: parent; topMargin: look.s12 }
                        radius: look.r12; color: look.warnBack
                        Glyph { id: sign; x: look.s12; width: look.s24; anchors.verticalCenter: parent.verticalCenter; source: "icons/icon-m-warning.png"; color: look.warnInk }
                        Label { anchors { left: sign.right; leftMargin: look.s12; right: parent.right; rightMargin: look.s12; verticalCenter: parent.verticalCenter } elide: Text.ElideRight; text: strip.said; color: look.warnInk }
                    }
                }

                Item {                      // wind, humidity, rain, sun
                    visible: !!forecast.view
                    width: parent.width; height: facts.height + 3 * look.s12
                    Rectangle { anchors { fill: parent; topMargin: look.s12 } radius: look.r16; color: look.c.chip }
                    Row {
                        id: facts
                        x: look.s4; y: 2 * look.s12
                        Repeater {
                            model: {
                                var v = forecast.view, d = v && v.days[0]
                                return v ? [["Wind", W.speed(v.wind, weather.units), "from " + W.compass(v.from)], ["Humidity", Math.round(v.wet) + "%", ""],
                                            [d.kind === "snow" ? "Snow Today" : "Rain Today", d.rain + "%", d.mm > 0 ? (d.mm < 1 ? d.mm.toFixed(1) : Math.round(d.mm)) + " mm" : ""], ["UV", Math.round(d.uv) + "", W.uv(d.uv)]] : []
                            }
                            Column {
                                width: (page.inner - 2 * look.s4) / 4
                                Label { anchors.horizontalCenter: parent.horizontalCenter; text: modelData[0]; color: look.c.sub; font { family: medium.name; pixelSize: look.tiny } }
                                Label { anchors.horizontalCenter: parent.horizontalCenter; text: modelData[1]; color: look.c.on }
                                Label { anchors.horizontalCenter: parent.horizontalCenter; text: modelData[2]; color: look.c.sub; font { family: medium.name; pixelSize: look.tiny } }
                            }
                        }
                    }
                }

                Item {
                    visible: !!forecast.view
                    width: parent.width; height: look.s16 + heading.height + look.s8
                    Label { id: heading; y: look.s16; text: "Next 24 Hours"; color: look.c.sub }
                    Label {
                        readonly property var hour: chart.reading < 0 ? null : chart.hours[chart.reading] || null
                        anchors { right: parent.right; baseline: heading.baseline }
                        text: hour ? (hour.rain ? hour.rain + "% " + (hour.kind === "snow" ? "Snow" : "Rain") : "Dry") : forecast.foreign ? "Local Time " + W.clock(weather.last, forecast.place.at, weather.time, weather.units) : ""
                        color: look.c.on
                    }
                }
                Hours { id: chart; visible: !!forecast.view; width: parent.width; units: weather.units; hours: forecast.view ? forecast.view.hours : [] }

                Label { visible: !!forecast.view; topPadding: look.s16; text: "7 Days"; color: look.c.sub }
                Repeater {
                    model: forecast.view ? forecast.view.days : []
                    Item {
                        id: day
                        readonly property var all: forecast.view ? forecast.view.days : []
                        readonly property real low: all.reduce(function (m, d) { return Math.min(m, d.lo) }, 99)
                        readonly property real span: Math.max(1, all.reduce(function (m, d) { return Math.max(m, d.hi) }, -99) - low)
                        width: page.inner; height: look.s32 + look.s4
                        Label { anchors.verticalCenter: parent.verticalCenter; text: modelData.name; color: look.c.on }
                        Sky { id: its; x: look.s48 + look.s12; width: look.s24; anchors.verticalCenter: parent.verticalCenter; kind: modelData.kind; light: !!look.c.light }
                        Label { anchors { left: its.right; leftMargin: look.s8; verticalCenter: parent.verticalCenter } visible: modelData.rain > 0; text: modelData.rain + "%"; color: look.rain; font.pixelSize: look.tiny }
                        Label { anchors { right: range.left; rightMargin: look.s8; verticalCenter: parent.verticalCenter } text: W.temp(modelData.lo, weather.units); color: look.c.sub }
                        Rectangle {         // between the week's lowest and highest
                            id: range
                            readonly property real part: Math.max(height, (modelData.hi - modelData.lo) / day.span * width)
                            anchors { right: parent.right; rightMargin: look.s32 + look.s12; verticalCenter: parent.verticalCenter }
                            width: 2 * look.s48; height: look.groove; radius: height / 2
                            color: look.track
                            Rectangle {     // gradients only run downwards, so it lies on its side
                                anchors.verticalCenter: parent.verticalCenter
                                x: Math.min((modelData.lo - day.low) / day.span * range.width, range.width - range.part) + (range.part - width) / 2
                                width: range.height; height: range.part; radius: width / 2
                                rotation: -90
                                gradient: Gradient {
                                    GradientStop { position: 0; color: look.warm(modelData.lo) }
                                    GradientStop { position: 1; color: look.warm(modelData.hi) }
                                }
                            }
                        }
                        Label { anchors { right: parent.right; verticalCenter: parent.verticalCenter } text: W.temp(modelData.hi, weather.units); color: look.c.on }
                    }
                }
                Label {
                    anchors.horizontalCenter: parent.horizontalCenter
                    topPadding: look.s8; bottomPadding: look.s8
                    text: "Open-Meteo" + (forecast.view ? ", updated " + W.ago(weather.time - weather.last.time) : "")
                    color: look.c.sub; font { family: medium.name; pixelSize: look.tiny }
                }
            }
        }

        Loader {
            id: settings
            width: parent.width; height: parent.height
            x: forecast.setting ? 0 : width
            active: forecast.mayChange && (forecast.setting || x < width)
            sourceComponent: WeatherSettings {}
            Behavior on x { enabled: sheet.calm; NumberAnimation { duration: look.calm; easing.type: Easing.OutCubic } }
        }
    }
}
