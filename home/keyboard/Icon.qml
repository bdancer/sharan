import QtQuick 2.6

// One of the line drawings (icons/*.png, white on nothing) in any color
ShaderEffect {
    id: icon
    property string name
    property variant source: picture
    property color color: "white"
    width: 22
    height: width
    Image { id: picture; visible: false; source: icon.name ? "icons/" + icon.name + ".png" : ""; mipmap: true }
    fragmentShader: "                           // white lines on nothing become lines of one color
        uniform sampler2D source;               // the drawing: only how much of it is there counts
        varying highp vec2 qt_TexCoord0;        // where in it
        uniform lowp vec4 color;                // what it is drawn with
        uniform lowp float qt_Opacity;          // and how much of this item shows
        void main() {
            lowp float ink = texture2D(source, qt_TexCoord0).a * color.a * qt_Opacity;
            gl_FragColor = vec4(color.rgb * ink, ink);
        }"
}
