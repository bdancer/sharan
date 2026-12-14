import QtQuick 2.6
import org.nemomobile.lipstick 0.1

// Clock and signs at the left of the camera hole, network and battery at the right, all in one line. A side with too much gets smaller.
Item {
    id: bar

    property color color: look.light
    property bool time: true
    readonly property real edge: Math.max(look.corner, look.gutter)
    readonly property var now: Lipstick.compositor.system

    width: parent ? parent.width : 0
    height: look.cutout || look.s32
    // on a wallpaper, which may be light: a soft shadow
    layer.enabled: Qt.colorEqual(color, look.light)
    layer.effect: ShaderEffect {
        readonly property vector2d one: Qt.vector2d(1 / Math.max(1, width), 1 / Math.max(1, height))
        fragmentShader: "
            varying highp vec2 qt_TexCoord0;
            uniform sampler2D source;
            uniform highp vec2 one;
            uniform lowp float qt_Opacity;
            void main() {
                highp float dark = 0.0;
                for (int x = -2; x <= 2; x++)
                    for (int y = -2; y <= 2; y++)
                        dark += texture2D(source, qt_TexCoord0 + (2.0 * vec2(float(x), float(y)) - vec2(1.0, 3.0)) * one).a;
                lowp vec4 c = texture2D(source, qt_TexCoord0);
                gl_FragColor = (c + (1.0 - c.a) * vec4(0.0, 0.0, 0.0, dark / 25.0 * 0.45)) * qt_Opacity;
            }"
    }

    Row {
        id: left
        x: bar.edge
        height: parent.height
        spacing: look.s8
        transformOrigin: Item.Left
        scale: Math.min(1, (look.earLeft - x - look.s4) / Math.max(1, width))
        Label {
            visible: bar.time
            anchors.verticalCenter: parent.verticalCenter
            text: look.time(Lipstick.compositor.clock.time)
            color: bar.color
            font { pixelSize: look.barClock; family: look.clockFace + "," + look.semibold; weight: Font.Normal }
        }
        Repeater {
            model: bar.now.before
            Sign { anchors.verticalCenter: parent.verticalCenter; sign: modelData; color: bar.color }
        }
    }
    Row {
        id: right
        anchors { right: parent.right; rightMargin: bar.edge + look.s4 }
        height: parent.height
        spacing: look.s4
        transformOrigin: Item.Right
        scale: Math.min(1, (look.earRight - bar.edge - look.s8) / Math.max(1, width))
        Repeater {
            model: bar.now.after
            Sign { anchors.verticalCenter: parent.verticalCenter; sign: modelData; color: bar.color }
        }
    }
}
