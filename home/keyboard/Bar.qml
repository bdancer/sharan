import QtQuick 2.6
import "emoji.js" as Emoji

// Above the keys: three words while one is typed or after one, and the key that pastes. Or what is looked for among the emoji, and what was found.
Item {
    id: bar
    readonly property real u: kb.u
    Row {
        visible: !kb.seeking
        height: parent.height
        MouseArea {
            id: paste
            width: 46 * u
            height: parent.height
            onClicked: { kb.tick(); kb.paste() }
            Icon { anchors.centerIn: parent; width: 22 * u; name: "clipboard"; color: paste.pressed ? kb.c.accent : kb.sub }
        }
        Repeater {
            model: 3
            MouseArea {
                id: offer
                readonly property var word: kb.offers[index] || null
                width: (bar.width - paste.width) / 3
                height: bar.height
                enabled: !!word
                onClicked: { kb.tick(); kb.take(index) }
                onPressAndHold: kb.asked = word.own ? index : -1         // a word that was learned here can be forgotten
                Rectangle { visible: offer.pressed; x: 4 * u; y: x; width: parent.width - 2 * x; height: parent.height - 2 * x; radius: 8 * u; color: kb.plain }
                Rectangle { y: (parent.height - height) / 2; width: kb.thin; height: 19 * u; color: kb.light ? kb.plain : kb.face }
                Text {
                    anchors { fill: parent; leftMargin: 8 * u; rightMargin: 8 * u }
                    textFormat: Text.PlainText
                    color: kb.asked === index ? kb.c.accent : kb.c.on
                    horizontalAlignment: Qt.AlignHCenter
                    minimumPixelSize: 9 * u
                    font { family: kb.family; pixelSize: 16 * u }
                    verticalAlignment: Qt.AlignVCenter
                    elide: Text.ElideRight
                    text: !offer.word ? "" : kb.asked === index ? "Remove" : offer.word.text
                    fontSizeMode: Text.HorizontalFit
                }
            }
        }
    }
    Loader {
        anchors.fill: parent
        active: kb.seeking
        sourceComponent: Item {
            Icon { id: glass; x: 11 * u; y: (parent.height - height) / 2; width: 19 * u; name: "search"; color: kb.sub }
            Text {
                id: query
                width: 130 * u
                x: glass.x + glass.width + 8 * u
                y: (parent.height - height) / 2
                font { family: kb.family; pixelSize: 16 * u }
                textFormat: Text.PlainText
                elide: Text.ElideLeft
                color: kb.query ? kb.c.on : kb.sub
                text: kb.query || "Search Emoji"
            }
            ListView {
                id: hits
                anchors { left: query.right; right: end.left; top: parent.top; bottom: parent.bottom }
                orientation: ListView.Horizontal
                clip: true
                model: kb.found
                onModelChanged: contentX = 0
                delegate: MouseArea {
                    width: 46 * u
                    height: hits.height
                    onClicked: { kb.tick(); kb.put(modelData) }
                    Rectangle { visible: parent.pressed; x: 4 * u; y: x; width: parent.width - 2 * x; height: parent.height - 2 * x; radius: 8 * u; color: kb.plain }
                    Image { anchors.centerIn: parent; width: 24 * u; height: width; asynchronous: true; source: "emoji/" + Emoji.file(modelData) + ".png" }
                }
            }
            MouseArea {
                id: end
                anchors.right: parent.right
                width: 52 * u
                height: parent.height
                onClicked: kb.seeking = false
                Icon { anchors.centerIn: parent; width: 20 * u; name: "x"; color: end.pressed ? kb.c.accent : kb.c.on }
            }
        }
    }
}
