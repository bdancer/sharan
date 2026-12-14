import QtQuick 2.6
import Sailfish.Silica 1.0 as Silica
import Sailfish.Ambience 1.0
import Sailfish.Silica.private 1.0 as Parts

// Where the theme, the icons and the wallpaper are chosen, on the home screen and in Settings. Uses u, look, semibold.
Column {
    id: looks
    property bool more          // there is room for everything: in Settings
    readonly property real room: look.wide - 2 * look.gutter
    spacing: look.s16
    Paper { id: paper }
    AmbienceInfo { id: ambience; url: Ambience.source }

    Label { x: look.gutter; height: implicitHeight - look.s8; text: "Theme"; color: look.c.sub; font.pixelSize: look.small }     // headings: 24 above, 8 below
    Grid {
        columns: 2; spacing: look.s8
        Repeater {
            model: look.all
            MouseArea {
                width: (looks.room - look.s8) / 2; height: look.s48
                onClicked: look.choose(modelData.id)
                Rectangle {
                    readonly property bool chosen: look.c.id === modelData.id
                    anchors.fill: parent
                    radius: look.r12
                    color: modelData.id === "glass" ? look.hue.grey : modelData.menu
                    border { width: chosen ? look.line : look.thin; color: chosen ? look.c.accent : look.c.line }
                    Label {
                        id: name
                        x: look.s12
                        anchors.verticalCenter: parent.verticalCenter
                        text: modelData.name; color: modelData.on; font.pixelSize: look.tiny
                    }
                    Row {
                        id: dots
                        anchors { right: parent.right; rightMargin: look.s12; verticalCenter: parent.verticalCenter }
                        spacing: look.s4
                        Repeater {
                            model: [modelData.accent, modelData.on, modelData.bad]
                            Rectangle { width: look.s8; height: width; radius: width / 2; color: modelData }
                        }
                    }
                }
            }
        }
    }
    Label { x: look.gutter; topPadding: look.s8; height: implicitHeight - look.s8; text: "Icons"; color: look.c.sub; font.pixelSize: look.small }
    Row {
        spacing: look.s8
        Repeater {
            model: Parts.Skin.sets
            MouseArea {
                readonly property string set: modelData[0]
                readonly property bool chosen: Parts.Skin.icons === set
                width: (looks.room - 3 * look.s8) / 4; height: some.height + look.s4 + called.height
                onClicked: Parts.Skin.chooseSet(set)
                Rectangle {
                    id: some
                    width: parent.width; height: look.s48; radius: look.r12
                    color: look.c.chip
                    border { width: chosen ? look.line : look.thin; color: chosen ? look.c.accent : look.c.line }
                    Row {
                        anchors.centerIn: parent
                        spacing: look.s4
                        Repeater {
                            model: ["phone", "gallery"]
                            Image { width: look.s32; height: width; mipmap: true; source: Parts.Skin.drawn(modelData, set) }
                        }
                    }
                }
                Label {
                    id: called
                    anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom }
                    text: modelData[1]; color: parent.chosen ? look.c.on : look.c.sub; font.pixelSize: look.tiny
                }
            }
        }
    }
    Item {
        visible: looks.more
        width: looks.room; height: look.s48 + look.s8
        Label { x: look.gutter; anchors.verticalCenter: strength.verticalCenter; text: "Shadows"; color: look.c.on; font.pixelSize: look.body }
        Row {
            id: strength
            anchors { right: parent.right; bottom: parent.bottom }
            spacing: look.s8
            Repeater {
                model: [["off", "Off"], ["slight", "Slight"], ["strong", "Strong"]]
                MouseArea {
                    readonly property bool chosen: look.shadows.value === modelData[0]
                    width: 1.5 * look.s48; height: look.s48
                    onClicked: look.shadows.value = modelData[0]
                    Rectangle { anchors.fill: parent; radius: height / 2; color: parent.chosen ? look.c.accent : look.c.chip }
                    Label { anchors.centerIn: parent; text: modelData[1]; color: parent.chosen ? look.c.onAccent : look.c.on }
                }
            }
        }
    }
    Label { x: look.gutter; topPadding: look.s8; height: implicitHeight - look.s8; text: "Wallpaper"; color: look.c.sub; font.pixelSize: look.small }
    Row {
        spacing: look.s8
        Repeater {
            model: paper.styles
            MouseArea {
                readonly property bool chosen: paper.style === modelData[0]
                width: (looks.room - 4 * look.s8) / 5; height: frame.height + look.s4 + word.height
                onClicked: paper.choose(modelData[0])
                Rectangle {                 // the frame of the chosen one
                    id: frame
                    width: parent.width; height: look.preview; radius: look.r12
                    color: parent.chosen ? look.c.accent : look.c.line
                    Image {
                        anchors { fill: parent; margins: look.line }
                        source: modelData[0] === "own" ? ambience.wallpaperUrl : paper.at(modelData[0])
                        sourceSize.width: Math.ceil(width)
                        fillMode: Image.PreserveAspectCrop
                        asynchronous: true
                        layer.enabled: true                 // round like its frame, which is as wide all round
                        layer.effect: ShaderEffect {
                            readonly property size area: Qt.size(width, height)
                            readonly property real r: look.r12 - look.line
                            fragmentShader: "varying highp vec2 qt_TexCoord0; uniform sampler2D source; uniform lowp float qt_Opacity; uniform highp vec2 area; uniform highp float r;
                                void main() { highp vec2 p = abs(qt_TexCoord0 * area - area * .5) - area * .5 + r;
                                    gl_FragColor = texture2D(source, qt_TexCoord0) * qt_Opacity * clamp(.5 + r - length(max(p, 0.)), 0., 1.); }"
                        }
                        Silica.HighlightImage {    // there is no picture yet
                            anchors.centerIn: parent
                            visible: modelData[0] === "own" && parent.status !== Image.Ready
                            width: look.s24; height: width
                            source: "icons/icon-m-image.png"
                            color: look.c.on
                        }
                    }
                }
                Label {
                    id: word
                    anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom }
                    text: modelData[1]; color: parent.chosen ? look.c.on : look.c.sub; font.pixelSize: look.tiny
                }
            }
        }
    }
}
