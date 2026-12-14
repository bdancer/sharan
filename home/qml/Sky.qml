import QtQuick 2.6

// A picture of the weather, see sky() in iconset.py. "light": the darker one, for a light page; never on the wallpaper.
Image {
    property string kind
    property bool light
    width: look.sky
    height: width
    source: kind ? "icons/sky-" + kind + (light ? "-light" : "") + ".png" : ""
    mipmap: true
}
