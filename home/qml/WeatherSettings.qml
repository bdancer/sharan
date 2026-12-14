import QtQuick 2.6
import org.nemomobile.lipstick 0.1
import "weather.js" as W

// The places and units of the weather, over the panel. Only the home screen makes it, see Forecast.qml. Taps on its rows never close it.
Rectangle {
    id: options

    readonly property real need: list.height + 2 * look.s8
    readonly property string typed: query.text.trim()
    property var asked: ({})            // the search on its way; "off" when nobody waits for it any more
    property var found: null
    property string said
    function search() {
        if (typed.length < 2) return
        if (weather.choice.list.length >= W.MOST) { said = "At Most " + W.MOST + " Cities"; return }
        var mine = { off: false }
        asked = mine
        said = "Searching"
        weather.get(W.find(typed), function (text) {
            if (mine.off) return
            var got = null
            try { got = text ? W.found(text) : null } catch (e) {}
            options.found = got
            options.said = !got ? "No Connection" : got.length ? "" : "No City Found"
        })
    }
    onTypedChanged: { asked.off = true; found = null; said = ""; wait.restart() }
    Timer { id: wait; interval: 400; onTriggered: options.search() }
    Component.onDestruction: asked.off = true

    radius: look.r24
    color: look.solid
    MouseArea { anchors.fill: parent }

    Flickable {
        anchors { fill: parent; topMargin: look.s8 }
        contentHeight: list.height + look.s8
        boundsBehavior: Flickable.StopAtBounds
        interactive: contentHeight > height
        clip: true

        Column {
            id: list
            x: look.gutter
            width: parent.width - 2 * x

            Item {
                width: parent.width; height: look.s48 + look.s8
                MouseArea {
                    x: -look.s12; width: look.s48; height: width
                    onClicked: { query.focus = false; if (weather.places.length) forecast.setting = false; else forecast.hide() }      // without a city there is nothing to go back to
                    Glyph { anchors.centerIn: parent; width: look.s24; file: "icons/icon-m-arrow-left-green.png"; color: look.c.sub }
                }
                Label { x: look.s32 + look.s4; y: (look.s48 - height) / 2; text: "Weather Settings"; color: look.c.on; font.pixelSize: look.title }
            }

            Rectangle {
                width: parent.width; height: cities.height; radius: look.r16; color: look.c.chip
                Column {
                    id: cities
                    width: parent.width
                    Item {
                        width: parent.width; height: look.s48
                        Glyph { x: look.gutter; anchors.verticalCenter: parent.verticalCenter; width: look.s24; file: "icons/icon-m-search.png"; color: look.c.sub }
                        TextInput {
                            id: query
                            anchors { fill: parent; leftMargin: look.gutter + look.s24 + look.s12 - (text ? 0 : look.s4); rightMargin: look.gutter }       // the cursor stands 4 before the words
                            verticalAlignment: Text.AlignVCenter
                            color: look.c.on
                            selectionColor: look.c.accent; selectedTextColor: look.c.onAccent
                            clip: true
                            maximumLength: 60
                            font { family: look.medium; pixelSize: look.body }
                            inputMethodHints: Qt.ImhNoPredictiveText
                            onAccepted: focus = false
                        }
                        Label { x: look.gutter + look.s24 + look.s12; anchors.verticalCenter: parent.verticalCenter; visible: !query.text; text: "Add a City"; color: look.c.sub; font { family: look.medium; pixelSize: look.body } }
                    }
                    Repeater {                  // what was found, or the cities
                        model: options.typed ? options.found || [] : weather.choice.list
                        MouseArea {
                            id: city
                            readonly property bool listed: W.has(weather.choice, modelData.at)
                            readonly property bool main: !options.typed && weather.main === modelData.at
                            width: cities.width; height: names.height + 2 * look.s12
                            onClicked: {
                                if (!options.typed) weather.put(W.choose(modelData.at))
                                else if (!listed) { weather.put(W.add(weather.choice, modelData)); query.focus = false; query.text = "" }       // last: this row goes with the words
                            }
                            Rectangle { x: look.gutter; width: parent.width - x; height: look.thin; color: look.c.line }
                            Rectangle {         // the round mark: this one is on the home and the lock screen
                                visible: !options.typed
                                x: look.gutter; anchors.verticalCenter: parent.verticalCenter
                                width: look.s24; height: width; radius: width / 2
                                color: city.main ? look.c.accent : "transparent"
                                border { width: look.line; color: city.main ? look.c.accent : look.c.sub }
                                Rectangle { anchors.centerIn: parent; visible: city.main; width: look.s8; height: width; radius: width / 2; color: look.c.onAccent }
                            }
                            Column {
                                id: names
                                x: look.gutter + look.s24 + look.s12; y: look.s12
                                width: parent.width - x - look.s48 - look.s4
                                spacing: look.s4
                                Label { width: parent.width; elide: Text.ElideRight; text: modelData.name; color: look.c.on; font.pixelSize: look.body }
                                Label { visible: !!text; width: parent.width; elide: Text.ElideRight; text: modelData.region; color: look.c.sub; font { family: look.medium; pixelSize: look.tiny } }
                            }
                            MouseArea {         // removes a city; beside something found it is only a sign, the whole row adds it
                                visible: !!options.typed || weather.choice.list.length > 1
                                enabled: !options.typed
                                anchors { right: parent.right; rightMargin: look.gutter - look.s12; verticalCenter: parent.verticalCenter }
                                width: look.s48; height: look.s48
                                onClicked: weather.put(W.drop(weather.choice, modelData.at))
                                Glyph { anchors.centerIn: parent; width: look.s24; file: "icons/icon-m-" + (!options.typed ? "clear" : city.listed ? "accept" : "add") + ".png"; color: options.typed ? look.c.accent : look.c.sub }
                            }
                        }
                    }
                    Item {
                        visible: !!options.said
                        width: parent.width; height: look.s48
                        Label { x: look.gutter + look.s24 + look.s12; anchors.verticalCenter: parent.verticalCenter; text: options.said; color: look.c.sub; font { family: look.medium; pixelSize: look.body } }
                    }
                    Toggle {
                        width: parent.width
                        icon: "location"; text: "Use My Location"; on: weather.choice.own
                        onClicked: weather.put({ own: !on })
                        Rectangle { x: look.gutter; width: parent.width - x; height: look.thin; color: look.c.line }
                    }
                    MouseArea {                 // why it doesn't work, and the way to the phone's switch
                        id: hint
                        readonly property bool off: !weather.allowed
                        visible: weather.choice.own && (off || weather.lost)
                        enabled: off
                        width: parent.width; height: look.s48
                        onClicked: Lipstick.compositor.shade.showSettings(["Location", "gps_and_location"])
                        Label {
                            x: look.gutter + look.s24 + look.s12; anchors.verticalCenter: parent.verticalCenter
                            text: hint.off ? "Location Is Off" : "Location Not Found"; color: look.c.sub; font { family: look.medium; pixelSize: look.body }
                        }
                        Label {
                            id: open
                            visible: hint.off; anchors { right: arrow.left; rightMargin: look.s12; verticalCenter: parent.verticalCenter }
                            text: "Settings"; color: look.c.on; font { family: look.medium; pixelSize: look.body }
                        }
                        Glyph { id: arrow; visible: hint.off; anchors { right: parent.right; rightMargin: look.gutter; verticalCenter: parent.verticalCenter } width: look.s24; file: "icons/icon-m-right.png"; color: look.c.sub }
                    }
                }
            }
            Label {
                x: look.gutter
                width: parent.width - 2 * x
                topPadding: look.s8; bottomPadding: look.s16
                wrapMode: Text.Wrap
                text: "The selected place is on your home and lock screens. Open‑Meteo gets only coordinates and what you search for."
                color: look.c.sub; font { family: look.medium; pixelSize: look.tiny }
            }

            Rectangle {
                width: parent.width; height: units.height; radius: look.r16; color: look.c.chip
                Column {
                    id: units
                    width: parent.width
                    Repeater {
                        model: [{ name: "Temperature", key: "f", values: [false, true], words: ["°C", "°F"] }, { name: "Wind", key: "wind", values: ["km/h", "m/s", "mph"], words: ["km/h", "m/s", "mph"] }]
                        Item {
                            id: unit
                            readonly property var kind: modelData
                            width: units.width; height: look.s48 + look.s8
                            Rectangle { visible: index > 0; x: look.gutter; width: parent.width - x; height: look.thin; color: look.c.line }
                            Label { x: look.gutter; anchors.verticalCenter: parent.verticalCenter; text: unit.kind.name; color: look.c.on; font { family: look.medium; pixelSize: look.body } }
                            Row {
                                anchors { right: parent.right; rightMargin: look.s8; verticalCenter: parent.verticalCenter }
                                spacing: look.s8
                                Repeater {
                                    model: unit.kind.words
                                    MouseArea {
                                        readonly property bool on: weather.choice[unit.kind.key] === unit.kind.values[index]
                                        width: Math.max(look.s48, word.width + 2 * look.s12); height: look.s48
                                        onClicked: { var c = {}; c[unit.kind.key] = unit.kind.values[index]; weather.put(c) }
                                        Rectangle { anchors { fill: parent; topMargin: look.s4; bottomMargin: look.s4 } radius: height / 2; color: parent.on ? look.c.accent : look.c.off }
                                        Label { id: word; anchors.centerIn: parent; text: modelData; color: parent.on ? look.c.onAccent : look.c.on }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Item { width: 1; height: look.s16 }
            Rectangle {
                width: parent.width; height: where.height; radius: look.r16; color: look.c.chip
                Column {
                    id: where
                    width: parent.width
                    Toggle { width: parent.width; text: "Show on Home Screen"; on: weather.choice.home; onClicked: weather.put({ home: !on }) }
                    Toggle {
                        width: parent.width
                        text: "Show on Lock Screen"; on: weather.choice.lock
                        onClicked: weather.put({ lock: !on })
                        Rectangle { x: look.gutter; width: parent.width - x; height: look.thin; color: look.c.line }
                    }
                }
            }
            Item { width: 1; height: look.s8 }
        }
    }
}
